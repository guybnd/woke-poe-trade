// Ctrl+Space's keyword search (lookups/keyword-search.ts) on each game's real
// data: a tooltip keyword gives the game's definition and what mentions it.
import fs from 'fs'
import path from 'path'
import { describe, expect, it, vi } from 'vitest'
import { keywordsFrom } from '@/web/woke/ui/tooltip/keywords'
import { buildModIndex } from '@/web/woke/search/mod-index'
import { KEYWORD_GROUP, MENTION_LIMIT, indexTick, keywordLookup, keywordThings, keywordsFor, modThings } from '@/web/woke/search/lookups/keyword-search'
import { commonSources, passiveThings, uniqueThings } from '@/web/woke/search/lookups/keyword-sources'
import { poe2KeywordThings } from '@/web/woke/search/poe2/keywords'
import { chipOf, groupMode } from '@/web/woke/search/groups'
import type { LookupCard, LookupContext } from '@/web/woke/search/lookups/types'

const DATA = path.join(__dirname, '../../public/data')
const read = (f: string) => JSON.parse(fs.readFileSync(path.join(DATA, f), 'utf8'))
const ctx: LookupContext = { price: () => null, items: [], tools: new Set(), divine: 100, now: 0, league: null }

const p1kw = keywordsFrom(read('tips/keywords.json'))
const p2kw = keywordsFrom(read('poe2/keywords.json'))
const p1uniques = uniqueThings(buildModIndex({ ...read('tips/unique-extras.json'), ...read('tips/uniques.json') }, read('tips/vestigial.json')))
const p1mods = { game: 'poe1' as const, mods: read('craft-mods.json') }
const p2mods = { game: 'poe2' as const, mods: read('poe2/mod-tiers.json') }
const p2things = poe2KeywordThings(read('poe2/uniques.json'), read('poe2/item-text.json'))

const p1look = keywordLookup(p1kw, () => [{ label: 'Uniques', things: () => p1uniques }, ...commonSources(p1kw, () => p1mods, () => null)])
const p2look = keywordLookup(p2kw, () => [
  { label: 'Uniques', things: () => p2things.uniques },
  { label: 'Gems', things: () => p2things.gems },
  { label: 'Currency and runes', things: () => p2things.items },
  ...commonSources(p2kw, () => p2mods, () => null)
])
const part = (card: LookupCard, label: string) => card.sections.find(s => s.label?.startsWith(`${label} ·`))
const names = (card: LookupCard, label: string) => part(card, label)?.rows?.map(r => r.label) ?? []

describe('keyword search: PoE 1', () => {
  it('"onslaught" shows the definition, and the uniques that grant it', () => {
    const [card] = p1look('onslaught', ctx)
    expect(card.group).toBe(KEYWORD_GROUP)
    expect(card.name).toBe('Onslaught')
    expect(card.notItem).toBeTruthy()
    expect(card.sections[0].text![0]).toMatch(/increased Attack, Cast, and Movement Speed/)
    const uniques = part(card, 'Uniques')!
    expect(uniques.rows!.length).toBeGreaterThan(3)
    for (const r of uniques.rows!) {
      expect(r.item?.name).toBe(r.label)
      expect(r.value).toMatch(/Onslaught/)
    }
  })

  it('a phrase that links to the keyword finds it too: "blinded" is Blind', () => {
    expect(keywordsFor(p1kw, 'blinded').map(k => k.id)).toEqual(['Blind'])
    expect(keywordsFor(p1kw, 'what is blind?').map(k => k.id)).toEqual(['Blind'])
    const [card] = p1look('blind', ctx)
    expect(names(card, 'Uniques').length).toBeGreaterThan(0)
  })

  it('a search that is not a keyword gives nothing', () => {
    expect(p1look('onslaught boots', ctx)).toEqual([])
    expect(p1look('life', ctx)).toEqual([])
    expect(p1look('on', ctx)).toEqual([])
  })
})

describe('keyword search: PoE 2', () => {
  it('"onslaught" reads the definition without the game markup', () => {
    const [card] = p2look('onslaught', ctx)
    expect(card.name).toBe('Onslaught')
    expect(card.sections[0].text!.join(' ')).toMatch(/20% increased Skill Speed/)
    expect(card.sections[0].text!.join(' ')).not.toMatch(/\[/)
  })

  it('a common keyword lists its mentions by kind, capped', () => {
    const [card] = p2look('freeze', ctx)
    expect(card.name).toBe('Freeze')
    for (const label of ['Uniques', 'Gems', 'Mods', 'Keywords']) expect(names(card, label).length, label).toBeGreaterThan(0)
    for (const s of card.sections) expect((s.rows ?? []).length).toBeLessThanOrEqual(MENTION_LIMIT)
    // Gem and unique rows carry their item tooltip; mod rows name the gear.
    expect(part(card, 'Gems')!.rows!.every(r => r.item?.name === r.label)).toBe(true)
    expect(part(card, 'Mods')!.rows!.every(r => !r.item)).toBe(true)
    // A keyword's row searches that keyword.
    expect(part(card, 'Keywords')!.rows!.every(r => r.action && 'search' in r.action)).toBe(true)
  })

  it('a source still loading says so instead of looking empty', () => {
    const look = keywordLookup(p2kw, () => [{ label: 'Uniques', things: () => null }])
    const [card] = look('onslaught', ctx)
    expect(card.sections.at(-1)!.text![0]).toBe('Still loading: uniques.')
  })
})

describe('keyword search: in the palette', () => {
  it('builds the index between key presses, then the card fills in', () => {
    vi.useFakeTimers()
    try {
      const things = [...p2things.gems]
      const look = keywordLookup(p2kw, () => [{ label: 'Gems', things: () => things }], true)
      expect(look('freeze', ctx)[0].sections.at(-1)!.text).toEqual(['Still loading: gems.'])
      const tick = indexTick.value
      vi.runAllTimers()
      expect(indexTick.value).toBe(tick + 1)
      expect(names(look('freeze', ctx)[0], 'Gems').length).toBeGreaterThan(0)
    } finally {
      vi.useRealTimers()
    }
  })

  it('PoE 1: a pool unique (can roll the line) is not listed as having it', () => {
    const things = uniqueThings([{ unique: "Watcher's Eye", line: 'You gain Onslaught', pool: true }, { unique: 'Kaom\'s Roots', line: 'You gain Onslaught' }])
    expect(things.map(t => t.name)).toEqual(["Kaom's Roots"])
  })
})

describe('keyword search: parts', () => {
  it('PoE 2: a passive named like an item says why it has no tooltip (Gelid Fangs); a keyword named like one shows it', () => {
    const named = (n: string) => n === 'Gelid Fangs' || n === 'Onslaught'
    const [p] = passiveThings([{ name: 'Gelid Fangs', kind: 'Notable', stats: ['20% increased Freeze Buildup'] }])
    expect(p.notItem).toBeTruthy()
    const kwRow = keywordThings(keywordsFrom(read('poe2/keywords.json')), named).find(t => t.name === 'Onslaught')!
    expect(kwRow.item).toBe(true)
    expect(keywordThings(keywordsFrom(read('poe2/keywords.json')), () => false).find(t => t.name === 'Onslaught')!.notItem).toBeTruthy()
  })

  it('one mod wording once, with the gear that rolls it', () => {
    const things = modThings([
      { kind: 'Gloves', texts: ['+(30-39) to maximum Life', 'Onslaught on Kill'] },
      { kind: 'Boots', texts: ['+(40-49) to maximum Life'] }
    ])
    expect(things.map(t => t.name)).toEqual(['Boots, Gloves', 'Gloves'])
  })

  it('sits under Facts, folded', () => {
    expect(chipOf(KEYWORD_GROUP)).toBe('facts')
    expect(groupMode(KEYWORD_GROUP, undefined)).toBe('folded')
  })
})
