// Rare weights (weights.ts): off writes nothing; on, the compiled rules give
// every unidentified endgame rare the step its weight says, on NeverSink's
// real filter, and leave other items to NeverSink.
import { describe, it, expect, beforeAll } from 'vitest'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { matchItem, settleDoc } from '@/web/woke/loot-filter/match'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import { WEIGHT_ROWS, WEIGHT_TYPE, applyWeights, baseRanks, defaultWeights, filterBases, normalizeWeights, stepFor, weightOf, countedTerms, weightLook, weightLabel, gearRung, withLine, LOOK_KEYS, RANK_KEYS } from '@/web/woke/loot-filter/weights'
import type { WeightItem, WeightSettings, BaseRow, LookChannel, LookKey, RankKey } from '@/web/woke/loot-filter/weights'
import { WEIGHTS_V } from '@/web/woke/loot-filter/weight-settings'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { BASE_FACTS } from '@/web/woke/loot-filter/base-facts'
import { neverSink } from '../helpers/neversink'
import { loadGameData } from '../helpers/game-data'

// Multipliers to draw from.
const MULT_STEPS = [0, 0.05, 0.1, 0.15, 0.25, 0.35, 0.5, 0.7, 0.85, 1, 1.2, 1.4, 1.5, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64, 128]

beforeAll(loadGameData, 60000)

const SEMI = neverSink('2-SEMI-STRICT')

function rng (seed: number) {
  let s = seed
  return () => { s = (s * 16807) % 2147483647; return s / 2147483647 }
}

// A random rare and the facts a filter would see on it.
function randomRare (r: () => number, bases: BaseRow[]): { it: WeightItem, facts: ItemFacts } {
  const row = bases[Math.floor(r() * bases.length)]
  const corruption = (['no', 'plain', 'implicit', 'double'] as const)[Math.floor(r() * 4)]
  const pick = (p: number) => r() < p
  const links = [0, 3, 4, 5, 6][Math.floor(r() * 5)]
  const rarity = (['Rare', 'Rare', 'Magic', 'Normal'] as const)[Math.floor(r() * 4)]
  const it: WeightItem = {
    rarity,
    rank: row.rank,
    tier: rarity === 'Normal' ? 0 : Math.floor(r() * 6),
    itemLevel: [68, 74, 75, 82, 83, 85, 86][Math.floor(r() * 7)],
    influenced: pick(0.15),
    eldritch: pick(0.15),
    quality: pick(0.15) ? [24, 25, 27, 29, 30][Math.floor(r() * 5)] : 5,
    fractured: pick(0.15),
    synthesised: pick(0.1),
    fated: pick(0.1),
    mirrored: pick(0.1),
    abyssal: pick(0.1),
    strands: pick(0.1) ? 80 : 0,
    enchanted: pick(0.1),
    crucible: pick(0.1),
    links,
    rgb: links >= 3 && pick(0.3),
    corruption,
    width: row.width,
    height: row.height,
    old: row.old
  }
  const groups = links ? [(it.rgb ? 'RGB' : 'RRR') + 'R'.repeat(Math.max(0, links - 3))] : []
  if (it.abyssal) groups.push('A')
  const facts = {
    name: row.name,
    baseType: row.name,
    itemClass: row.cls ?? 'Gloves',
    rarity,
    itemLevel: it.itemLevel,
    dropLevel: BASE_FACTS[row.name]?.[0],
    areaLevel: 83,
    quality: it.quality,
    width: row.width,
    height: row.height,
    memoryStrands: it.strands,
    socketGroups: groups,
    identified: false,
    corrupted: corruption !== 'no',
    corruptedMods: corruption === 'double' ? 2 : corruption === 'implicit' ? 1 : 0,
    mirrored: it.mirrored,
    fractured: it.fractured,
    synthesised: it.synthesised,
    fated: it.fated,
    anyEnchantment: it.enchanted,
    crucibleTree: it.crucible,
    exarchTier: it.eldritch ? 2 : 0,
    eaterTier: it.eldritch && r() < 0.5 ? 2 : 0,
    unidentifiedItemTier: it.tier || undefined,
    influences: it.influenced ? ['Shaper'] : [],
    explicitModNames: []
  } as ItemFacts
  return { it, facts }
}

// Look rows dealt at random into the channels (some left out).
function randomLook (r: () => number): Record<LookChannel, LookKey[]> {
  const keys = [...LOOK_KEYS].sort(() => r() - 0.5)
  const out = { border: [], bg: [], text: [] } as Record<LookChannel, LookKey[]>
  const chs = ['border', 'bg', 'text', null] as const
  for (const k of keys) { const ch = chs[Math.floor(r() * 4)]; if (ch) out[ch].push(k) }
  return out
}

// Your own ranks for a few bases.
function randomRanks (r: () => number, bases: BaseRow[]): Record<string, RankKey> {
  const out: Record<string, RankKey> = {}
  for (let n = 0; n < 40; n++) out[bases[Math.floor(r() * bases.length)].name] = RANK_KEYS[Math.floor(r() * RANK_KEYS.length)]
  return out
}

function on (change: (w: WeightSettings) => void = () => {}): WeightSettings {
  const w = defaultWeights()
  // The pre-ladder Strict line and steps (+20/+40/+60/+80): these tests are
  // about scores, not where Strictness puts the steps.
  w.need = 4
  w.loud = [16, 64, 256]
  w.on = true
  change(w)
  return w
}

describe('rare weights', () => {
  it('off writes nothing', () => {
    const doc = parseFilter(SEMI)
    expect(applyWeights(doc, defaultWeights())).toBeNull()
    expect(serializeFilter(doc)).toBe(serializeFilter(parseFilter(SEMI)))
  })

  it('reads NeverSink\'s base lists', () => {
    const ranks = baseRanks()
    expect(ranks.x1).toContain('Simplex Amulet')
    expect(ranks.r1).toContain("Lich's Circlet")
    expect(ranks.r1.length).toBeGreaterThan(10)
    const all = [...ranks.x1, ...ranks.x2, ...ranks.r1, ...ranks.r2, ...ranks.r3]
    expect(new Set(all).size).toBe(all.length)
  })

  it('tints the text by base rank per rarity, Big on dark purple, hexagon in the step colour (Guy 2026-11-29)', () => {
    const doc = parseFilter(SEMI)
    const bases = filterBases(doc).filter(b => b.cls && BASE_FACTS[b.name])
    const { it } = randomRare(rng(5), bases)
    const w = on(() => {})
    const text = (rarity: 'Rare' | 'Magic' | 'Normal', rank: RankKey) => weightLook({ ...it, rarity, rank, itemLevel: 84 }, w.look, 2).find(a => a.key === 'SetTextColor')?.args.join(' ')
    expect(text('Rare', 'r1')).toBe('255 165 0 255')
    expect(text('Rare', 'r3')).toBe('255 255 119 255')
    expect(text('Rare', 'r0')).toBe('190 180 60 255')
    expect(text('Magic', 'r1')).toBe('60 100 255 255')
    expect(text('Normal', 'rj')).toBe('110 110 110 255')
    expect(text('Rare', 'x2')).toBe('255 120 180 255')
    const big = weightLook({ ...it, rarity: 'Rare', rank: 'r2', corruption: 'no' } as WeightItem, w.look, 4)
    expect(big.find(a => a.key === 'SetBackgroundColor')?.args.join(' ')).toBe('47 0 74 255')
    expect(big.find(a => a.key === 'MinimapIcon')?.args).toEqual(['0', 'Purple', 'Hexagon'])
    expect(big.find(a => a.key === 'PlayEffect')?.args).toEqual(['Purple'])
    // A valuable exotic (Tink level): Tink's red icon (hexagon) and beam.
    const top = weightLook({ ...it, rarity: 'Rare', rank: 'x1', itemLevel: 84 }, w.look, 2)
    expect(top.find(a => a.key === 'MinimapIcon')?.args).toEqual(['0', 'Red', 'Hexagon'])
    expect(top.find(a => a.key === 'PlayEffect')?.args).toEqual(['Red'])
    // Drop tier: a gold edge from tier 2; fractured white; corrupted a red edge on the step ground.
    const plain = { ...it, itemLevel: 84, rarity: 'Rare' as const, rank: 'r2' as const, corruption: 'no' as const, quality: 0, fractured: false, synthesised: false, influenced: false, eldritch: false, abyssal: false, enchanted: false, links: 0, crucible: false, strands: 0, fated: false, mirrored: false }
    const at = (x: Partial<WeightItem>, k: string) => weightLook({ ...plain, ...x }, w.look, 2).find(a => a.key === k)?.args.join(' ')
    expect(at({ tier: 1 }, 'SetBorderColor')).toBeUndefined()
    expect(at({ tier: 5 }, 'SetBorderColor')).toBe('255 215 0 255')

    expect(at({ tier: 5, fractured: true }, 'SetBorderColor')).toBe('255 255 255 255')
    expect(at({ tier: 1, corruption: 'plain' }, 'SetBorderColor')).toBe('210 40 40 255')
    expect(at({ tier: 1, corruption: 'plain' }, 'SetBackgroundColor')).toBe('20 20 0 255')
    // Saved looks move once: Corrupted off the background onto the edges, Drop tier added
    // (and v10's Extra socket first, PoE 2's: PoE 1 never paints it).
    const old = normalizeWeights({ look: { border: ['qual', 'fract'], bg: ['corr', 'score'], text: ['exotic', 'rarity'] }, v: 3 } as never).look
    expect(old).toEqual({ border: ['xsock', 'qual', 'fract', 'corr', 'tier'], bg: ['score'], text: ['i86', 'exotic', 'rarity'] })
    expect(normalizeWeights({ look: { border: [], bg: ['corr', 'score'], text: [] }, v: 4 } as never).look.bg).toEqual(['corr', 'score'])
  })

  it('item level 86 rares get lime text first, Decent is deep teal (Guy 2026-11-29)', () => {
    const doc = parseFilter(SEMI)
    const bases = filterBases(doc).filter(b => b.cls && BASE_FACTS[b.name])
    const { it } = randomRare(rng(5), bases)
    const w = on(() => {})
    const plain = { ...it, rarity: 'Rare' as const, rank: 'r2' as const, corruption: 'no' as const, quality: 0, fractured: false, synthesised: false, influenced: false, eldritch: false, abyssal: false, enchanted: false, links: 0, crucible: false, strands: 0, fated: false, mirrored: false, tier: 1 }
    const at = (x: Partial<WeightItem>, k: string, step: 1 | 2 | 3 | 4 = 2) => weightLook({ ...plain, ...x }, w.look, step).find(a => a.key === k)?.args.join(' ')
    expect(at({ itemLevel: 86 }, 'SetTextColor')).toBe('190 255 0 255')
    expect(at({ itemLevel: 85 }, 'SetTextColor')).toBe('255 210 40 255')
    // Over the exotic pink; the valuable exotic's Tink look still wins.
    expect(at({ itemLevel: 86, rank: 'x2' }, 'SetTextColor')).toBe('190 255 0 255')
    expect(at({ itemLevel: 86, rank: 'x1' }, 'SetTextColor')).not.toBe('190 255 0 255')
    // Rares only, and the border stays the marks'.
    expect(at({ itemLevel: 86, rarity: 'Magic' }, 'SetTextColor')).not.toBe('190 255 0 255')
    expect(at({ itemLevel: 86, fractured: true }, 'SetBorderColor')).toBe('255 255 255 255')
    expect(at({ itemLevel: 86 }, 'SetBackgroundColor', 3)).toBe('0 58 72 255')
    // Saved v4 looks get the row once, first; a v5 look without it stays so.
    expect(normalizeWeights({ look: { border: ['qual'], bg: ['score'], text: ['rarity'] }, v: 4 } as never).look.text).toEqual(['i86', 'rarity'])
    expect(normalizeWeights({ look: { border: ['i86'], bg: ['score'], text: ['rarity'] }, v: 4 } as never).look).toEqual({ border: ['xsock', 'i86'], bg: ['score'], text: ['rarity'] })
    expect(normalizeWeights({ look: { border: [], bg: ['score'], text: ['rarity'] }, v: 5 } as never).look.text).toEqual(['rarity'])
    // In the written filter: an 86 rare's last text colour is lime.
    applyWeights(doc, w)
    const deco = doc.blocks.filter(b => b.kind === 'block' && b.comment?.includes('text for item level 86'))
    expect(deco.length).toBeGreaterThan(0)
    expect(deco.length).toBeLessThanOrEqual(2)
  })
  for (const need of [0.25, 2, 4, 16, 64]) {
    it(`every rare lands on its weight's step (line ${need})`, () => {
      const doc = parseFilter(SEMI)
      const w = on(x => { x.need = need })
      const bases = filterBases(doc).filter(b => b.cls && BASE_FACTS[b.name])
      expect(bases.length).toBeGreaterThan(500)
      applyWeights(doc, w)
      settleDoc(doc)
      const r = rng(17 + need * 100)
      for (let n = 0; n < 1500; n++) {
        const { it, facts } = randomRare(r, bases)
        const res = matchItem(doc, facts)
        const want = stepFor(it, w)
        expect(res.final?.block.type, JSON.stringify(it)).toBe(WEIGHT_TYPE)
        expect(res.final?.block.tier, `${facts.name} ${JSON.stringify(it)}`).toBe(`s${want}`)
        expect(res.visibility === 'Hide').toBe(want === 0)
        // Border, background and text colour as the look channels say, as the tab shows them.
        if (want > 0) {
          for (const key of ['SetBorderColor', 'SetBackgroundColor', 'SetTextColor', 'MinimapIcon', 'PlayEffect', 'SetFontSize']) {
            const col = (acts: Array<{ key: string, args: string[] }>) => JSON.stringify(acts.filter(x => x.key === key).pop()?.args ?? null)
            expect(col(res.actions), `${key} ${JSON.stringify(it)}`).toBe(col(weightLook(it, w.look, want)))
          }
        }
      }
    })
  }

  it('quality per % (Guy 2026-11-30): an old Quality 24%+ row and pin carry over, and 26% counts its own row', () => {
    const w = normalizeWeights({ mult: { qual: 16 }, always: ['qual'], v: 5 } as never)
    expect(w.mult.q24).toBe(16)
    expect(w.mult.q30).toBe(24)
    expect(w.mult.q23).toBe(defaultWeights().mult.q23)
    // v10 pins Extra socket once (PoE 2's row; it pins nothing in PoE 1), v13 the exotic bases.
    expect(w.always).toEqual(['q24', 'q25', 'q26', 'q27', 'q28', 'q29', 'q30', 'xsock', 'x1', 'x2'])
    const doc = parseFilter(SEMI)
    const bases = filterBases(doc).filter(b => BASE_FACTS[b.name])
    const it = { ...randomRare(rng(5), bases).it, quality: 26, corruption: 'no' as const, mirrored: false, fractured: false, synthesised: false, fated: false, influenced: false, eldritch: false, links: 0, rgb: false, abyssal: false, strands: 0, enchanted: false, crucible: false }
    const on = normalizeWeights({ ...defaultWeights(), on: true })
    expect(stepFor(it, on)).toBe(stepFor(it, { ...on, mult: { ...on.mult, q26: on.mult.q26 } }))
    expect(stepFor({ ...it, quality: 21 }, on)).toBeLessThanOrEqual(stepFor(it, on))
  })

  it('a row turned off counts as nothing, and a mark that is off writes no rules', () => {
    const doc = parseFilter(SEMI)
    const w = normalizeWeights({ ...defaultWeights(), on: true, off: ['l6', 'i86'] })
    expect(w.off).toEqual(['l6', 'i86'])
    const bases = filterBases(doc).filter(b => BASE_FACTS[b.name])
    const r = rng(8)
    for (let n = 0; n < 200; n++) {
      const { it } = randomRare(r, bases)
      expect(stepFor(it, w)).toBe(stepFor(it, { ...w, off: [], mult: { ...w.mult, l6: 1, i86: 1 } }))
    }
    const compiled = applyWeights(doc, w)!
    expect(compiled.blocks.filter(b => b.type === WEIGHT_TYPE && /^s\d/.test(b.tier ?? '')).some(b => b.conditions.some(c => c.key === 'LinkedSockets' && c.op === '>=' && c.values[0] === '6'))).toBe(false)
  })

  it('any saved multipliers: every rare still lands on its step, in a sane number of rules', () => {
    const r = rng(99)
    for (let round = 0; round < 6; round++) {
      const doc = parseFilter(SEMI)
      const raw = defaultWeights()
      for (const row of WEIGHT_ROWS) raw.mult[row.key] = MULT_STEPS[Math.floor(r() * MULT_STEPS.length)]
      const pins = ['x1', 'dc', 'fract', 'synth', 'l6', 'infl'] as const
      const w = normalizeWeights({ ...raw, on: true, need: [0.5, 4, 32][round % 3], always: pins.filter(() => r() < 0.4) as never, loud: [[8, 32, 128], [16, 64, 256], [4, 90, 500]][round % 3], look: randomLook(r), ranks: randomRanks(r, filterBases(doc)) })
      const bases = filterBases(doc, w.ranks).filter(b => BASE_FACTS[b.name])
      const compiled = applyWeights(doc, w)!
      settleDoc(doc)
      // Rows ranked above the score step split the step rules (×2 or more
      // each): the tab shows the rule count.
      const over = (['bg', 'text'] as const).some(ch => w.look[ch].indexOf('score') > 0)
      expect(compiled.blocks.length).toBeLessThan(over ? 40000 : 9000)
      for (let n = 0; n < 500; n++) {
        const { it, facts } = randomRare(r, bases)
        const want = stepFor(it, w)
        const res = matchItem(doc, facts)
        expect(res.final?.block.tier, `${facts.name} ${JSON.stringify(it)} ${JSON.stringify(w.mult)}`).toBe(`s${want}`)
        if (want > 0) {
          for (const key of ['SetBorderColor', 'SetBackgroundColor', 'SetTextColor']) {
            const col = (acts: Array<{ key: string, args: string[] }>) => JSON.stringify(acts.filter(x => x.key === key).pop()?.args ?? null)
            expect(col(res.actions), `${key} ${JSON.stringify(it)} ${JSON.stringify(w.look)}`).toBe(col(weightLook(it, w.look, want)))
          }
        }
      }
    }
  })

  it("your own rank: a base you don't care about hides even at tier 5, a strong mark still shows it", () => {
    const doc = parseFilter(SEMI)
    const base = filterBases(doc).find(b => b.rank === 'r0' && b.cls === 'Gloves' && BASE_FACTS[b.name])!
    const w = on(x => { x.ranks = { [base.name]: 'rj' } })
    applyWeights(doc, w)
    const rows = filterBases(doc, w.ranks)
    const row = rows.find(b => b.name === base.name)!
    expect(row.rank).toBe('rj')
    expect(row.was).toBe('r0')
    const r = rng(3)
    const it: WeightItem = { ...randomRare(r, [row]).it, rarity: 'Rare', tier: 5, itemLevel: 86, corruption: 'no', mirrored: false, links: 0, rgb: false, influenced: false, eldritch: false, quality: 0, fractured: false, synthesised: false, fated: false, abyssal: false, strands: 0, enchanted: false, crucible: false }
    expect(stepFor(it, w)).toBe(0)
    expect(stepFor({ ...it, fractured: true }, w)).toBeGreaterThan(0)
    // A few dozen bases moved down cost few rules.
    const many = Object.fromEntries(filterBases(parseFilter(SEMI)).filter(b => b.rank === 'r0').slice(0, 40).map(b => [b.name, 'rj' as const]))
    const plain = applyWeights(parseFilter(SEMI), on(x => { x.always = [] }))!.blocks.length
    const junked = applyWeights(parseFilter(SEMI), on(x => { x.ranks = many; x.always = [] }))!.blocks.length
    expect(junked).toBeLessThan(plain * 1.3)
  })

  it("a base's own Show it (Guy's R1 card): Always show lifts its weak rares to Small, Always hide hides even strong ones", () => {
    const doc = parseFilter(SEMI)
    const rows = filterBases(doc).filter(b => b.cls === 'Gloves' && BASE_FACTS[b.name])
    const weak = rows.find(b => b.rank === 'r0')!
    const strong = rows.find(b => b.rank === 'r1') ?? rows.find(b => b.name !== weak.name)!
    const w = on(x => { x.bases = { [weak.name]: 'always', [strong.name]: 'off' }; x.always = [] })
    applyWeights(doc, w)
    const r = rng(5)
    const plain = (f: ItemFacts, extra: Partial<ItemFacts>): ItemFacts => ({ ...f, rarity: 'Rare', corrupted: false, corruptedMods: 0, mirrored: false, fractured: false, synthesised: false, fated: false, anyEnchantment: false, crucibleTree: false, exarchTier: 0, eaterTier: 0, influences: [], socketGroups: [], quality: 0, memoryStrands: 0, ...extra })
    const lo = matchItem(doc, plain(randomRare(r, [weak]).facts, { itemLevel: 68, unidentifiedItemTier: undefined }))
    expect(lo.final?.block.tier).toBe('s1')
    const hi = matchItem(doc, plain(randomRare(r, [strong]).facts, { itemLevel: 86, unidentifiedItemTier: 5, fractured: true }))
    expect(hi.visibility).toBe('Hide')
    expect(normalizeWeights({ bases: { a: 'always', b: 'off', c: 'x' as never } }).bases).toEqual({ a: 'always', b: 'off' })
  })

  it('keeps marks at ×1 or more and drop tiers and item levels in order', () => {
    const w = normalizeWeights({ on: true, need: 4, mult: { ...defaultWeights().mult, fract: 0.25, t5: 2, i68: 3 } })
    expect(w.mult.fract).toBe(1)
    expect(w.mult.t5).toBeGreaterThanOrEqual(w.mult.t4)
    expect(w.mult.i75).toBeGreaterThanOrEqual(w.mult.i68)
  })

  it('leaves non-gear bases on NeverSink\'s exotic list alone', () => {
    const doc = parseFilter(SEMI)
    const names = filterBases(doc).map(b => b.name)
    expect(names).not.toContain('Prismatic Jewel')
    applyWeights(doc, on())
    const jewel = { name: 'Prismatic Jewel', baseType: 'Prismatic Jewel', itemClass: 'Jewels', rarity: 'Rare', identified: false, itemLevel: 86, width: 1, height: 1, influences: [], explicitModNames: [] } as unknown as ItemFacts
    expect(matchItem(doc, jewel).final?.block.type).not.toBe(WEIGHT_TYPE)
  })

  it('leaves identified rares, uniques and other items to NeverSink', () => {
    const doc = parseFilter(SEMI)
    applyWeights(doc, on())
    const { facts } = randomRare(rng(5), filterBases(doc))
    expect(matchItem(doc, { ...facts, identified: true }).final?.block.type).not.toBe(WEIGHT_TYPE)
    expect(matchItem(doc, { ...facts, rarity: 'Unique' }).final?.block.type).not.toBe(WEIGHT_TYPE)
    expect(matchItem(doc, { ...facts, itemLevel: 60 }).final?.block.type).not.toBe(WEIGHT_TYPE)
  })

  it('writes a filter the game takes, in a sensible number of rules', () => {
    for (const need of [0.25, 4, 48]) {
      const doc = parseFilter(SEMI)
      const compiled = applyWeights(doc, on(x => { x.need = need }))!
      expect(compiled.blocks.length).toBeLessThan(6000)
      const text = serializeFilter(doc)
      // 6.5 MB since plain magic got its own rules.
      expect(text.length - SEMI.length).toBeLessThan(6_500_000)
      const problems = validateFilter(parseFilter(text)).map(p => p.message)
      expect(problems).toEqual([])
    }
  })

  it('v9 (Guy 2026-12-15): a saved config with Rare weights off turns it on once; switched off since, it stays off', () => {
    const old = { ...defaultWeights(), on: false, v: 8 }
    const moved = normalizeWeights(old)
    expect(moved.on).toBe(true)
    expect(moved.v).toBe(WEIGHTS_V)
    expect(normalizeWeights({ ...moved, on: false }).on).toBe(false)
    expect(normalizeWeights({ ...old, on: true }).on).toBe(true)
  })

  it('normalizes saved settings', () => {
    expect(normalizeWeights(undefined)).toEqual(defaultWeights())
    const w = normalizeWeights({ on: true, need: 99999, mult: { r1: -3, t5: 12 } as never })
    expect(w.on).toBe(true)
    expect(w.need).toBe(defaultWeights().need)
    expect(w.mult.r1).toBe(defaultWeights().mult.r1)
    expect(w.mult.t5).toBe(12)
  })
})

describe('rare weights: No rank and Large penalties (Guy, 2026-11-28)', () => {
  it('are the defaults', () => {
    const d = defaultWeights()
    expect(d.mult.r0).toBe(0.5)
    expect(d.mult.big).toBe(0.7)
  })
  it('move saved settings at 0 points once, and leave tuned ones', () => {
    const old = { ...defaultWeights(), v: 0 }
    old.mult = { ...old.mult, r0: 1, big: 1 }
    const moved = normalizeWeights(old)
    expect(moved.mult.r0).toBe(0.5)
    expect(moved.mult.big).toBe(0.7)
    expect(moved.v).toBe(WEIGHTS_V)
    const tuned = normalizeWeights({ ...old, mult: { ...old.mult, r0: 2, big: 1.2 } })
    expect(tuned.mult.r0).toBe(2)
    expect(tuned.mult.big).toBe(1.2)
    // Already moved: back at 0 by hand stays 0.
    expect(normalizeWeights({ ...moved, mult: { ...moved.mult, r0: 1 } }).mult.r0).toBe(1)
  })

  it('white and magic at the old ×0.1 move to ×1 once (NeverSink retirement M8), tuned ones stay', () => {
    const old = { ...defaultWeights(), v: 1 }
    old.mult = { ...old.mult, wm: 0.1, wn: 0.1, idm: 1 }
    const moved = normalizeWeights(old)
    expect([moved.mult.wm, moved.mult.wn, moved.mult.idm]).toEqual([1, 1, 1.5])
    expect(normalizeWeights({ ...old, mult: { ...old.mult, wm: 0.25 } }).mult.wm).toBe(0.25)
    expect(normalizeWeights({ ...moved, mult: { ...moved.mult, wn: 0.1 } }).mult.wn).toBe(0.1)
  })

  it('plain magic is weighted by its drop tier, with no plain crafting base cut (Guy 2026-12-01)', () => {
    const w = on()
    const rows = filterBases(parseFilter(SEMI))
    const r1 = rows.find(b => b.rank === 'r1' && b.width * b.height <= 4 && !b.old)!
    const item = (rarity: 'Normal' | 'Magic', tier: number): WeightItem => ({ rank: r1.rank, cls: r1.cls, width: r1.width, height: r1.height, old: r1.old, rarity, tier, itemLevel: 84, corruption: 'no', mirrored: false, links: 0, rgb: false, influenced: false, eldritch: false, quality: 0, fractured: false, synthesised: false, fated: false, abyssal: false, strands: 0, enchanted: false, crucible: false } as WeightItem)
    // A tier 5 magic rank 1 base counts its tier in full; a white one takes the cut.
    expect(countedTerms(item('Magic', 5), w.mult)).not.toContain('wc')
    expect(countedTerms(item('Normal', 1), w.mult)).toContain('wc')
    expect(weightOf(item('Magic', 5), w.mult) / weightOf(item('Magic', 2), w.mult)).toBeCloseTo(w.mult.mt5 / w.mult.mt2)
    expect(stepFor(item('Magic', 5), w)).toBeGreaterThan(0)
    expect(stepFor(item('Normal', 1), w)).toBe(0)
  })

  it("PoE 2's defaults (Guy 2026-12-15): white at -10, magic's drop tiers the same as rare's; PoE 1 keeps its own", () => {
    const rows = filterBases(parseFilter(SEMI))
    const r1 = rows.find(b => b.rank === 'r1' && b.width * b.height <= 4 && !b.old)!
    const item = (rarity: 'Rare' | 'Normal' | 'Magic', tier: number): WeightItem => ({ rank: r1.rank, cls: r1.cls, width: r1.width, height: r1.height, old: r1.old, rarity, tier, itemLevel: 84, corruption: 'no', mirrored: false, links: 0, rgb: false, influenced: false, eldritch: false, quality: 0, fractured: false, synthesised: false, fated: false, abyssal: false, strands: 0, enchanted: false, crucible: false } as WeightItem)
    const tiers = (m: Record<string, number>, p: string) => [1, 2, 3, 4, 5].map(t => m[`${p}${t}`])
    // PoE 1: unchanged.
    const one = defaultWeights().mult
    expect(one.wn).toBe(1)
    expect(tiers(one, 'mt')).toEqual([1, 1.25, 1.5, 2, 3])
    expect(weightLabel('i68')).toBe('68 to 74')
    const ladder1 = [0, 1, 2, 3, 4, 5, 6].map(l => gearRung(l))
    lootGame.value = 'poe2'
    try {
      const w = defaultWeights()
      expect(w.mult.wn).toBe(0.5)
      // Guy's own numbers, in points as the Gear page shows them.
      const pt = (x: number) => Math.round(10 * Math.log2(x))
      expect((['x1', 'x2', 'r1', 'r2', 'r3', 'r0', 'rj'] as const).map(k => pt(w.mult[k]))).toEqual([60, 58, 24, 15, 3, -10, -33])
      expect((['i68', 'i75', 'i83', 'i86'] as const).map(k => pt(w.mult[k]))).toEqual([-8, -5, 0, 10])
      const vs = withLine(w, 4)
      expect([vs.need, ...vs.loud].map(pt)).toEqual([25, 45, 58, 75])
      expect(normalizeWeights(w).mult).toEqual(w.mult)
      // Its own ladder (rare-stages.test.ts checks Guy's rule against it), lower than PoE 1's.
      for (let l = 0; l <= 6; l++) {
        const [s1, n1] = ladder1[l]
        const [s2, n2] = gearRung(l)
        expect(n2).toBeLessThan(n1)
        if (s1 != null && s2 != null) expect(s2).toBeLessThanOrEqual(s1)
      }
      expect(tiers(w.mult, 'mt')).toEqual(tiers(w.mult, 't'))
      // A magic drop scores as a rare of the same tier does.
      for (const t of [2, 5]) expect(weightOf(item('Magic', t), w.mult)).toBeCloseTo(weightOf(item('Rare', t), w.mult))
      // A fresh PoE 2 config gets them; a saved one keeps its own numbers.
      expect(normalizeWeights(undefined).mult.mt3).toBe(3)
      const saved = normalizeWeights({ ...w, mult: { ...w.mult, wn: 1, mt2: 1.25 } })
      expect([saved.mult.wn, saved.mult.mt2]).toEqual([1, 1.25])
      // The Alt+F card names PoE 2's item level bands.
      expect(['i68', 'i75', 'i83', 'i86'].map(k => weightLabel(k as keyof typeof w.mult))).toEqual(['65 to 74', '75 to 80', '81', '82'])
    } finally {
      lootGame.value = 'poe1'
    }
  })

  it('white and magic are worth their base and marks; plain crafting bases take a cut', () => {
    const w = on()
    const rows = filterBases(parseFilter(SEMI))
    const row = (rank: string) => rows.find(b => b.rank === rank && b.width * b.height <= 4 && !b.old)!
    const white = (b: BaseRow, more: Partial<WeightItem> = {}): WeightItem => ({ rank: b.rank, cls: b.cls, width: b.width, height: b.height, old: b.old, rarity: 'Normal', tier: 1, itemLevel: 84, corruption: 'no', mirrored: false, links: 0, rgb: false, influenced: false, eldritch: false, quality: 0, fractured: false, synthesised: false, fated: false, abyssal: false, strands: 0, enchanted: false, crucible: false, ...more } as WeightItem)
    // An exotic base or a mark shows, as NeverSink showed it.
    expect(stepFor(white(row('x2')), w)).toBeGreaterThan(0)
    // An old exotic base (Basemetal Treads, Gale Crown) isn't old: its implicit is the point.
    const oldExotic = rows.find(b => b.rank === 'x2' && b.old)!
    expect(stepFor(white(oldExotic), w)).toBeGreaterThan(0)
    // Nor is a large one Large, even at area 70 (Psychotic Axe, Foundry Bow).
    const bigExotic = rows.find(b => b.rank === 'x2' && b.width >= 2 && b.height >= 3)!
    expect(stepFor(white(bigExotic, { itemLevel: 70 }), w)).toBeGreaterThan(0)
    expect(stepFor(white(row('r0'), { fractured: true }), w)).toBeGreaterThan(0)
    expect(stepFor(white(row('r0'), { links: 6 }), w)).toBeGreaterThan(0)
    // The best crafting base at item level 86, not lower; plain bases never.
    expect(stepFor(white(row('r1'), { itemLevel: 86 }), w)).toBeGreaterThan(0)
    expect(stepFor(white(row('r1')), w)).toBe(0)
    expect(stepFor(white(row('r0'), { itemLevel: 86, tier: 5 }), w)).toBe(0)
  })
})
