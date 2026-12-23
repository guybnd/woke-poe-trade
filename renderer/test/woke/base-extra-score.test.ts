// A base's own extra score (Guy 2026-12-23: "obliterator bow to be +10"), on
// top of its rank's points: in both games every drop lands where its score
// says, in the written filter as on the cards.
import { afterAll, afterEach, beforeAll, describe, expect, it } from 'vitest'
import { matchItem, settleDoc } from '@/web/woke/loot-filter/match'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { WEIGHT_TYPE, applyWeights, defaultWeights, filterBases, gearClasses, idRareParts, normalizeWeights, stepFor, stepOf, weightOf, withLine } from '@/web/woke/loot-filter/weights'
import type { BaseRow, WeightItem, WeightSettings } from '@/web/woke/loot-filter/weights'
import { factsOf, itemOf, points, samplePile } from '@/web/woke/loot-filter/weight-samples'
import { setExtra, setWeightRank, stepExtra } from '@/web/woke/loot-filter/weight-rank'
import { tryDrop } from '@/web/woke/loot-filter/rare-try'
import type { LootFilterWidget } from '@/web/woke/loot-filter/widget'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { neverSink } from '../helpers/neversink'
import { loadGameData } from '../helpers/game-data'

const SEMI = neverSink('2-SEMI-STRICT')

// Every rule-made step equals the score's step, for a pile of random drops
// on the bases with an extra score and on the rest.
function check (w: WeightSettings, level: number, only?: (b: BaseRow) => boolean) {
  const doc = parseFilter(SEMI)
  const ws = { ...withLine(w, level), level }
  const bases = filterBases(doc, w.ranks, w.extra)
  const compiled = applyWeights(doc, ws, bases)!
  settleDoc(doc)
  const rows = only ? bases.filter(only) : bases
  for (const { row, it: drop } of samplePile(rows, 700, 23)) {
    // PoE 2 gear has no links, abyssal sockets, influence or corrupted implicits.
    const it: WeightItem = lootGame.value === 'poe2' ? { ...drop, links: 0, rgb: false, abyssal: false, influenced: false, eldritch: false, corruption: drop.corruption === 'implicit' ? 'plain' : drop.corruption } : drop
    const res = matchItem(doc, { ...factsOf(row, it), identified: false, twiceCorrupted: it.corruption === 'double' })
    expect(res.final?.block.type).toBe(WEIGHT_TYPE)
    expect(res.final?.block.tier, `${row.name} ${JSON.stringify(it)}`).toBe(`s${stepFor(it, ws)}`)
  }
  return compiled
}

const BASES = {
  poe1: { strong: 'Spine Bow', plain: 'Crude Bow', many: ['Vaal Regalia', 'Two-Toned Boots', 'Opal Ring', 'Titanium Spirit Shield', 'Hubris Circlet'] },
  poe2: { strong: 'Obliterator Bow', plain: 'Crude Bow', many: ['Fanatic Bow', 'Gemini Bow', 'Warmonger Bow', 'Guardian Bow', 'Heavy Bow'] }
}

for (const game of ['poe1', 'poe2'] as const) {
  describe(`a base's extra score, ${game}`, () => {
    const B = BASES[game]
    beforeAll(async () => { if (game === 'poe2') await (await import('../helpers/poe2/poe2-filter')).setupPoe2Filter(); else await loadGameData() }, 60_000)
    afterAll(async () => { if (game === 'poe2') (await import('../helpers/poe2/poe2-filter')).teardownPoe2Filter(); lootGame.value = 'poe1' })
    const on = (extra: Record<string, number>) => normalizeWeights({ ...defaultWeights(), on: true, extra })
    const rowOf = (extra: Record<string, number>, name: string) => filterBases(parseFilter(SEMI), {}, extra).find(b => b.name === name)!

    it('adds its points to the score, and only on that base', () => {
      const w = on({ [B.strong]: 10 })
      const pts = (extra: Record<string, number>, name: string) => points(weightOf(itemOf(rowOf(extra, name), {}), w.mult))
      expect(pts(w.extra!, B.strong) - pts({}, B.strong)).toBeCloseTo(10)
      expect(pts(w.extra!, B.plain)).toBeCloseTo(pts({}, B.plain))
    })

    it('every drop lands on its score\'s step in the written filter, at each Strictness, plus and minus', () => {
      const w = on({ [B.strong]: 10, [B.plain]: -13, ...Object.fromEntries(B.many.map((n, i) => [n, [10, 10, 25, -7, 3][i]])) })
      for (const level of [0, 1, 2, 3, 4, 5, 6]) {
        check(w, level, b => !!b.extra)
        check(w, level)
      }
    })

    it('stays a filter the game takes; size', () => {
      const plain = check(on({}), 3)
      const one = check(on({ [B.strong]: 10 }), 3)
      const all = filterBases(parseFilter(SEMI))
      const same = check(on(Object.fromEntries(all.slice(0, 60).map(b => [b.name, 10]))), 3)
      const ranked = all.filter(b => ['r1', 'r2', 'r3'].includes(b.rank))
      const ten = check(on(Object.fromEntries(Array.from({ length: 10 }, (_, i) => [ranked[i * 7 % ranked.length].name, [10, 5, 20, -10, 15, 10, 5, -5, 10, 20][i]]))), 3)
      // One base's score, or one score on many, stays cheap; ten mixed ones stay well under double.
      expect(one.blocks.length).toBeLessThan(plain.blocks.length * 1.15)
      expect(same.blocks.length).toBeLessThan(plain.blocks.length * 1.8)
      expect(ten.blocks.length).toBeLessThan(plain.blocks.length * 1.85)
      expect(ten.chars).toBeLessThan(plain.chars * 1.25)
      const doc = parseFilter(SEMI)
      applyWeights(doc, on({ [B.strong]: 10 }))
      expect(validateFilter(parseFilter(serializeFilter(doc))).filter(p => /woke/.test(p.message))).toEqual([])
    })

    it('a score exactly on a line reaches it, on the card and in the filter', () => {
      const base = itemOf(rowOf({}, B.strong), { itemLevel: 83, tier: 1 })
      for (const level of [2, 3, 4, 5]) {
        const ws = { ...withLine(on({}), level), level }
        const now = Math.round(points(weightOf(base, ws.mult)))
        const lines = [ws.need, ...ws.loud].map(points)
        for (const line of lines) {
          const add = Math.round(line) - now
          if (!add || Math.abs(add) > 99) continue
          const mine = on({ [B.strong]: add })
          const it = itemOf(rowOf(mine.extra!, B.strong), { itemLevel: 83, tier: 1 })
          // Only when the parts are whole points is the score exactly on it.
          if (Math.abs(points(weightOf(it, mine.mult)) - line) > 0.03) continue
          expect(stepFor(it, ws), `level ${level} line ${line}`).toBeGreaterThan(stepFor({ ...it, extra: add - 1 }, ws))
          check(mine, level, b => b.name === B.strong)
        }
      }
    })

    // Guy's Fix, 2026-12-24: rows and lines are kept to 4 digits, so an exact hit
    // read a hair under. Defaults, no extra scores; mostly PoE 2.
    it('a default drop that adds up to exactly a line reaches it, on the card and in the filter', () => {
      const w = on({})
      const rows = filterBases(parseFilter(SEMI))
      let under = 0
      for (const level of [0, 1, 2, 3, 4, 5, 6]) {
        const ws = { ...withLine(w, level), level }
        const lines = [ws.need, ...ws.loud]
        for (const { it } of samplePile(rows, 700, 23)) {
          const score = weightOf(it, ws.mult)
          lines.forEach((line, i) => {
            const off = points(score) - points(line)
            if (Math.abs(off) > 0.04) return
            if (off < 0) under++
            expect(stepOf(score, ws.need, ws.loud), `level ${level} ${JSON.stringify(it)}`).toBeGreaterThanOrEqual(i + 1)
          })
        }
        check(w, level)
      }
      if (game === 'poe2') expect(under).toBeGreaterThan(0)
    })

    it('a whole class: every base in it, on top of a base\'s own', () => {
      const cls = 'One Hand Maces'
      const names = filterBases(parseFilter(SEMI)).filter(b => b.cls === cls).map(b => b.name)
      expect(names.length).toBeGreaterThan(5)
      const w = on({ [cls]: 5, [names[0]]: 10, [names[1]]: -5 })
      const rows = new Map(filterBases(parseFilter(SEMI), {}, w.extra).map(b => [b.name, b]))
      expect(rows.get(names[0])).toMatchObject({ extra: 15, extraCls: 5 })
      expect(rows.get(names[1])).toMatchObject({ extra: 0, extraCls: 5 })
      expect(names.slice(2).every(n => rows.get(n)!.extra === 5)).toBe(true)
      expect(rows.get(B.strong)!.extra).toBeUndefined()
      const plain = check(on({}), 3)
      for (const level of [0, 3, 6]) {
        const got = check(w, level, b => b.cls === cls)
        check(w, level)
        if (level === 3) expect(got.blocks.length).toBeLessThan(plain.blocks.length * 1.85)
      }
      // One record holds both, so no class may be called what a base is.
      expect(gearClasses().filter(c => rows.has(c))).toEqual([])
    })

    it('goes with the rank: a new rank keeps it, and the cards count it', () => {
      const w = on({})
      const config = { presets: { weights: w } } as unknown as LootFilterWidget
      setExtra(config, [B.strong, B.plain], 10)
      expect(w.extra).toEqual({ [B.strong]: 10, [B.plain]: 10 })
      setWeightRank(config, rowOf(w.extra!, B.strong), 'r3')
      expect(w.extra![B.strong]).toBe(10)
      const it0 = itemOf(rowOf(w.extra!, B.strong), {})
      const bare: WeightItem = { ...it0, extra: undefined }
      expect(tryDrop(w, 3, it0).pts - tryDrop(w, 3, bare).pts).toBeCloseTo(10)
      expect(points(idRareParts(it0, 2, w.mult).weight) - points(idRareParts(bare, 2, w.mult).weight)).toBeCloseTo(10)
      setExtra(config, [B.plain], 0)
      expect(w.extra).toEqual({ [B.strong]: 10 })
      setExtra(config, [B.strong], 500)
      expect(w.extra).toEqual({ [B.strong]: 99 })
    })
  })
}

describe('saved extra scores', () => {
  afterEach(() => { lootGame.value = 'poe1' })
  it('drops what isn\'t a score, and a config from before has none', () => {
    expect(normalizeWeights({ extra: { a: 10, b: 0, c: 1000, d: 'x' as never, e: -4.4 } }).extra).toEqual({ a: 10, e: -4 })
    // No key at all: a saved filter's stamp is made from these settings, so an
    // empty one would read as unsaved after the update.
    expect(normalizeWeights({ ranks: {} })).not.toHaveProperty('extra')
    expect(defaultWeights()).not.toHaveProperty('extra')
    const w = normalizeWeights({})
    const before = JSON.stringify(w)
    const config = { presets: { weights: w } } as unknown as LootFilterWidget
    setExtra(config, ['Bows'], 5)
    stepExtra(config, ['Bows'], -5)
    expect(JSON.stringify(w)).toBe(before)
  })
})
