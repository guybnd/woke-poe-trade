// Every PoE 2 stackable Ctrl+Space lists has its tooltip text (Wombgifts showed only
// their name). A Wombgift has no CurrencyItems row: its text is its
// BrequelFruitRewardTypes row (scripts/game-data/poe2-item-text.mjs). Also the card's
// poe.ninja row for an item poe.ninja doesn't list.
import { describe, expect, it } from 'vitest'
import fs from 'node:fs'
import path from 'node:path'
import { poe2StackableTip } from '@/web/woke/ui/tooltip/poe2/tip'
import { Poe2ItemText } from '@/assets/data/poe2/wiki'
import type { Poe2Stackable } from '@/assets/data/poe2/wiki'
import { poe2Card, buildPoe2Index } from '@/web/woke/search/poe2/cards'
import type { Poe2Deps, Poe2Item } from '@/web/woke/search/poe2/cards'

const P2 = path.join(__dirname, '../../../public/data/poe2')
const file = JSON.parse(fs.readFileSync(path.join(P2, 'item-text.json'), 'utf8'))
const stackables = file.stackables as Record<string, Poe2Stackable>
const text = new Poe2ItemText(file)
const items: Poe2Item[] = fs.readFileSync(path.join(P2, 'en/items.ndjson'), 'utf8').split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l))
const index = buildPoe2Index(items)

// The game has no text for these (no CurrencyItems row, 1.0.0.5.3).
const NO_GAME_TEXT = new Set(['Omen of Recombination', "Zarokh's Reliquary Key: Blessed Bonds", "Prospero's Coin"])
// Rows the game's tables leave bare by design: traps with no granted skill.
const bare = (s: Poe2Stackable) => !s.text && !s.help && !s.stats?.length && !s.augment

describe('PoE 2 stackable tooltip text', () => {
  it('every listed stackable has text, bar the few the game has none for', () => {
    const missing = index.entries
      .filter(e => e.item.namespace === 'ITEM' && stackables[e.name] && stackables[e.name].class !== 'TrapTool')
      .filter(e => bare(stackables[e.name]) && !NO_GAME_TEXT.has(e.name))
      .map(e => e.name)
    expect(missing).toEqual([])
  })

  it('Wombgifts say what they grow into and how to use them', () => {
    const womb = Object.keys(stackables).filter(n => / Wombgift$/.test(n))
    expect(womb.sort()).toEqual(['Banded Wombgift', 'Lavish Wombgift', 'Ornate Wombgift', 'Revelatory Wombgift', 'Signet Wombgift'])
    for (const n of womb) {
      expect(stackables[n].text).toMatch(/^Can grow into an? .+ on the Genesis Tree$/)
      expect(stackables[n].help).toMatch(/^Place this item into the .+ womb on the Genesis Tree/)
    }
    const tip = poe2StackableTip('Lavish Wombgift', text.stackable('Lavish Wombgift')!)
    const lines = tip.sections.flat().map(l => l.map(p => p.text).join(''))
    expect(lines).toContain('Can grow into a Currency item on the Genesis Tree')
  })
})

describe('Ctrl+Space card for an item poe.ninja does not list', () => {
  const deps = {
    tradeUrl: () => null,
    price: () => null,
    prices: 'loaded',
    canPrice: () => true,
    divine: 100,
    wiki: { unique: () => undefined, gem: () => undefined, stackable: (n: string) => text.stackable(n) }
  } as unknown as Poe2Deps
  const card = poe2Card(index.byName.get('Lavish Wombgift')!, index, deps)

  it('says poe.ninja does not list it, and Enter price checks it', () => {
    expect(card.sections[0].rows![0]).toMatchObject({ label: 'poe.ninja', value: 'Not listed', dim: true })
    expect(card.actions?.[0]).toMatchObject({ label: 'Price check' })
  })
  it('shows the game text on the card', () => {
    expect(card.sections.flatMap(s => s.text ?? [])).toContain('Can grow into a Currency item on the Genesis Tree')
  })
})

describe('Ctrl+Space card lines, as the game words them', () => {
  const deps = {
    tradeUrl: () => null,
    price: () => null,
    prices: 'loaded',
    canPrice: () => true,
    divine: 100,
    implicits: (n: string) => (JSON.parse(fs.readFileSync(path.join(P2, 'base-drops.json'), 'utf8')).implicits as Record<string, string[]>)[n],
    wiki: { unique: () => undefined, gem: () => undefined, stackable: (n: string) => text.stackable(n) }
  } as unknown as Poe2Deps
  const sections = (n: string) => poe2Card(index.byName.get(n)!, index, deps).sections
  const texts = (n: string) => sections(n).flatMap(s => s.text ?? [])

  it('says what a rune or idol is limited to, on the card and the tooltip', () => {
    expect(texts('Bat Idol')).toContain('Limited to: 1')
    expect(texts('Bat Idol')).not.toContain('1')
    const tip = poe2StackableTip('Bat Idol', text.stackable('Bat Idol')!)
    expect(tip.sections.flat().map(l => l.map(p => p.text).join(''))).toContain('Limited to: 1')
    // One with no limit says nothing.
    expect(texts('Snake Idol').some(t => t.startsWith('Limited to'))).toBe(false)
  })
  it('gives each gear group of an essence its own line', () => {
    expect(texts('Bloodbound Essence')).toEqual([
      'Removes a random modifier and augments a Rare Martial Weapon with a new guaranteed modifier',
      expect.stringMatching(/^Martial Weapon: Critical Hits with this weapon/)
    ])
    expect(texts('Perfect Essence of Flames').filter(t => /^(One|Two) Handed/.test(t))).toHaveLength(2)
  })
  it("shows a base's implicit", () => {
    expect(sections('Enriched Crimson Amulet').find(s => s.label === 'Implicit')?.text).toEqual(['Regenerate (1.5-3)% of maximum Life per second'])
  })
})
