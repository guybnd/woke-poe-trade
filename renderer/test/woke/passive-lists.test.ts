// Ctrl+Space's passive lists (lookups/passive-lists.ts) on each game's real tree.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { passiveList, poe2Passives } from '@/web/woke/search/lookups/tree'
import { passiveListLookup, POE1_CLASSES } from '@/web/woke/search/lookups/passive-lists'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const ctx: LookupContext = { price: () => null, items: [], tools: new Set(), divine: 100, now: 0, league: null }
const p2tree = JSON.parse(readFileSync(join(__dirname, '../../public/data/poe2/passive-tree.json'), 'utf8'))
const p2classes = p2tree.classes.map((c: { name: string, ascendancies: Array<{ name: string | null }> }) => ({ name: c.name, ascendancies: c.ascendancies.map(a => a.name).filter(Boolean) }))
const p2 = passiveListLookup(poe2Passives(p2tree), p2classes)
const p1rows = JSON.parse(readFileSync(join(__dirname, '../../public/data/tree/passive-tree.json'), 'utf8')).nodes as unknown[][]
const p1nodes = p1rows.map(r => ({ kind: r[3] as string, name: r[4] as string, stats: r[5] as string[], ...(r[11] ? { asc: r[11] as string } : {}) }))
const p1 = passiveListLookup(passiveList(p1nodes, null), POE1_CLASSES)

describe('PoE 1 passive lists', () => {
  it('"necromancer" lists its notables', () => {
    const [card] = p1('necromancer', ctx)
    expect(card.sub).toMatch(/^Witch ascendancy · \d+ notables$/)
    expect(card.sections.map(s => s.label)).toContain('Mistress of Sacrifice')
  })
  it('"witch ascendancies" names the ones on the tree, each a search', () => {
    const [card] = p1('witch ascendancies', ctx)
    expect(card.sections[0].rows!.map(r => r.label)).toContain('Necromancer')
    expect(card.sections[0].rows![0].action).toEqual({ label: 'Open', search: card.sections[0].rows![0].label })
  })
  it('"keystones" lists every keystone once, A to Z', () => {
    const rows = p1('keystones', ctx)[0].sections[0].rows!.map(r => r.label)
    expect(rows).toContain('Chaos Inoculation')
    expect(rows).toEqual([...rows].sort((a, b) => a.localeCompare(b)))
    expect(new Set(rows).size).toBe(rows.length)
  })
})

describe('PoE 2 passive lists', () => {
  const named = p2classes.flatMap((c: { ascendancies: string[] }) => c.ascendancies)
  it('an ascendancy by name lists its notables', () => {
    const [card] = p2(named[0].toLowerCase(), ctx)
    expect(card.name).toBe(named[0])
    expect(card.sections.length).toBeGreaterThan(0)
  })
  it('"keystones" lists PoE 2\'s keystones', () => {
    expect(p2('keystones', ctx)[0].sections[0].rows!.map(r => r.label)).toContain('Chaos Inoculation')
  })
  it('nothing for other words', () => {
    expect(p2('zorpmancer', ctx)).toEqual([])
  })
})

describe('PoE 1 Wardens', () => {
  it('"warden" is the Ranger\'s ascendancy, not the wildwood\'s', () => {
    const [card] = p1('warden', ctx)
    expect(card.sub).toMatch(/^Ranger ascendancy · /)
    expect(card.sections.map(s => s.label)).toContain('Oath of Spring')
    expect(card.sections.map(s => s.label)).not.toContain('Oath of the Maji')
  })
  it('"raider", its old name, still lands on it', () => {
    expect(p1('raider', ctx).map(c => c.name)).toEqual(['Warden'])
  })
  it('"ranger ascendancies" names it, and never Raider', () => {
    expect(p1('ranger ascendancies', ctx)[0].sub).toBe('Deadeye · Warden · Pathfinder')
  })
  it('the wildwood one keeps its notables under its own name', () => {
    expect(p1('warden of the maji', ctx)[0].sections.map(s => s.label)).toContain('Oath of the Maji')
  })
})
