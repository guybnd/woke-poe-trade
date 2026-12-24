// The loot filter's own base ranks (base-ranks.json, NeverSink retirement
// M2): exotic x1/x2 and rare crafting ranks r1-r3, ours, seeded from
// NeverSink 8.21.1; Rare gear and Base ranks read them.
import fs from 'fs'
import path from 'path'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { baseRanks } from '@/web/woke/loot-filter/weights'
import { defaultGear, exoticBases, rankLists } from '@/web/woke/loot-filter/gear'
import table from '@/web/woke/loot-filter/base-ranks.json'
import { composeFilter } from '@/web/woke/loot-filter/compose'
import { matchItem } from '@/web/woke/loot-filter/match'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { baseInfo } from '@/web/woke/loot-filter/gear-bases'
import { serializeFilter } from '@/web/woke/loot-filter/parse'
import { normalizePresets } from '@/web/woke/loot-filter/presets'
import { moveOnRanks, movedBases, resetRanks } from '@/web/woke/loot-filter/weight-rank'
import { LANE_BY_KEY, laneTip } from '@/web/woke/loot-filter/base-ranks-view'
import { LEVEL_TEXT, rowsCase, setupRows, teardownRows } from '../helpers/loot-rows'

describe('own base ranks', () => {
  it('lists each base once, in every list', () => {
    const r = baseRanks()
    const all = [...r.x1, ...r.x2, ...r.r1, ...r.r2, ...r.r3]
    expect(new Set(all).size).toBe(all.length)
    for (const k of ['x1', 'x2', 'r1', 'r2', 'r3'] as const) expect(r[k].length).toBeGreaterThan(20)
    expect(r.x1).toContain('Simplex Amulet')
  })

  it('fills Base ranks (Guy 2026-11-28)', () => {
    const lists = rankLists(defaultGear())
    expect(lists.r1).toEqual(table.r1)
    expect(lists.r2.length).toBeGreaterThan(20)
    const ex = exoticBases()
    expect(ex.get('Simplex Amulet')).toEqual(['exotic_valuable'])
    expect(ex.size).toBe(new Set([...table.x1, ...table.x2]).size)
  })

  it('ranks every talisman exotic, never trash (Guy 2026-11-28)', () => {
    const exotic = new Set([...table.x1, ...table.x2])
    const talismans = fs.readFileSync(path.resolve(__dirname, '../../public/data/en/items.ndjson'), 'utf8').split('\n')
      .filter(l => l.includes('"namespace":"ITEM"')).map(l => (JSON.parse(l) as { name: string }).name).filter(n => / Talisman$/.test(n))
    expect(talismans.length).toBeGreaterThan(60)
    expect(talismans.filter(n => !exotic.has(n))).toEqual([])
  })
})

describe.each(['poe1', 'poe2'] as const)('moves on Base ranks, %s', base => {
  beforeAll(() => setupRows(base))
  afterAll(() => teardownRows(base))

  const compose = (input: ReturnType<typeof rowsCase>['input'], level: number) => composeFilter(`#TYPE: ${LEVEL_TEXT[level]}`, input).doc
  const text = (c: ReturnType<typeof rowsCase>) => serializeFilter(compose({ ...c.input, presets: c.config.presets }, 1), [])
  const drops = (b: string): ItemFacts[] => ['Normal', 'Magic', 'Rare'].map(rarity => ({ name: b, itemClass: baseInfo(b).cls!, baseType: b, rarity, itemLevel: 86, identified: false, areaLevel: 83, influences: [], explicitModNames: [] }) as unknown as ItemFacts)

  it('Never hides the base at every Strictness, and moving it back undoes it', () => {
    const b = baseRanks().r1.find(n => baseInfo(n).cls)!
    const c = rowsCase(base, { level: 1 })
    const before = text(c)
    const shown = (level: number) => { const doc = compose({ ...c.input, presets: c.config.presets }, level); return drops(b).filter(f => matchItem(doc, f).visibility !== 'Hide').map(f => f.rarity) }
    expect(shown(1)).toContain('Rare')
    moveOnRanks(c.store, c.config, [b], 'never')
    expect(movedBases(c.config)).toEqual([b])
    for (const level of [0, 1, 3, 6]) expect(shown(level), LEVEL_TEXT[level]).toEqual([])
    moveOnRanks(c.store, c.config, [b], 'r1')
    expect(movedBases(c.config)).toEqual([])
    expect(text(c)).toBe(before)
  })

  it('Never says what it does: in maps, and not to white influenced ones (PoE 1)', () => {
    const b = baseRanks().r1.find(n => baseInfo(n).cls === 'Body Armours')!
    const c = rowsCase(base, { level: 1 })
    moveOnRanks(c.store, c.config, [b], 'never')
    const doc = compose({ ...c.input, presets: c.config.presets }, 1)
    const shows = (more: Partial<ItemFacts>) => drops(b).filter(f => matchItem(doc, { ...f, ...more }).visibility !== 'Hide').map(f => f.rarity)
    expect(shows({})).toEqual([])
    expect(shows({ itemLevel: 60, areaLevel: 60 })).toContain('Rare')
    expect(shows({ influences: ['Shaper'] } as Partial<ItemFacts>)).toEqual(base === 'poe1' ? ['Normal', 'Magic'] : [])
    const tip = laneTip(LANE_BY_KEY.never)
    expect(tip).toContain('Hides the base in maps')
    expect(tip.includes('influenced')).toBe(base === 'poe1')
    expect(laneTip(LANE_BY_KEY.r1)).toBe('Rank 1')
  })

  it('Reset ranks puts the whole filter back', () => {
    const [a, b, d] = baseRanks().r1.filter(n => baseInfo(n).cls)
    const c = rowsCase(base, { level: 1 })
    const before = text(c)
    moveOnRanks(c.store, c.config, [a], 'none')
    moveOnRanks(c.store, c.config, [b, d], 'r3')
    moveOnRanks(c.store, c.config, [d], 'never')
    expect(text(c)).not.toBe(before)
    resetRanks(c.config)
    expect(movedBases(c.config)).toEqual([])
    expect(text(c)).toBe(before)
  })

  it('Reset ranks keeps a rank set on Rare gear for a base that was only in Never', () => {
    const [a, b] = baseRanks().r1.filter(n => baseInfo(n).cls)
    const c = rowsCase(base, { level: 1 })
    c.config.presets.weights.ranks = { [a]: 'r3' }
    const before = text(c)
    moveOnRanks(c.store, c.config, [a], 'never')
    moveOnRanks(c.store, c.config, [b], 'r3')
    resetRanks(c.config)
    expect(c.config.presets.weights.ranks).toEqual({ [a]: 'r3' })
    expect(text(c)).toBe(before)
  })

  it('a base put in Never by an older version hides too', () => {
    const b = baseRanks().r1.find(n => baseInfo(n).cls)!
    const p = normalizePresets({ ...rowsCase(base).input.presets, gear: { ...defaultGear(), moves: { [b]: 'never' as never } } })
    expect(p.gear.moves).toEqual({})
    expect(p.weights.bases).toEqual({ [b]: 'never' })
    expect(normalizePresets(p)).toEqual(p)
  })
})
