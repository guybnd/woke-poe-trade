// Chancing bases from today's prices (WOKEPOET-1045, Guy 2026-12-17), PoE 1:
// real uniques on real bases (the game data and the wiki's drop data and
// drop tiers), NeverSink's real file. A base shows when the uniques a Chance
// Orb can make on it average 2 div or more, chase uniques counted; boss and
// league uniques never count; NeverSink's fixed chancing tiers go.
import fs from 'fs'
import path from 'path'
import { beforeAll, describe, expect, it } from 'vitest'
import { composeFilter } from '@/web/woke/loot-filter/compose'
import type { ComposeInput } from '@/web/woke/loot-filter/compose'
import { DEFAULT_BUILD_RULES } from '@/web/woke/loot-filter/build-rules'
import { defaultPresets, normalizePresets, presetsOn } from '@/web/woke/loot-filter/presets'
import { ECONOMY_GROUPS, dropLookup } from '@/web/woke/loot-filter/economy'
import { CHANCING_TYPE, chanceBase, chanceBases, chanceableBase, chancingBlocks } from '@/web/woke/loot-filter/chancing'
import type { PriceLookup } from '@/web/woke/loot-filter/economy'
import { bossDrop, randomDropsOnBase } from '@/web/woke/loot-filter/random-drops'
import { basesOfUnique, uniqueBases, uniquesOnBase } from '@/web/woke/shared/uniques-on-base'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { matchItem } from '@/web/woke/loot-filter/match'
import { serializeFilter } from '@/web/woke/loot-filter/parse'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import { auditBases } from '@/web/woke/loot-filter/safety'
import type { PriceItem } from '@/web/woke/market/types'
import type { TipPack } from '@/web/woke/ui/tooltip/tip-content'
import { neverSink } from '../helpers/neversink'
import { loadGameData } from '../helpers/game-data'

const TIPS = path.join(__dirname, '../../public/data/tips')
const drops = JSON.parse(fs.readFileSync(path.join(TIPS, 'drops.json'), 'utf8')) as NonNullable<TipPack['drops']>
const tiers = JSON.parse(fs.readFileSync(path.join(TIPS, 'unique-drop-tiers.json'), 'utf8')) as Record<string, number>

const DIVINE = 200
const line = (name: string, chaos: number, type = 'UniqueAccessory'): PriceItem => ({ type, name, variant: '', chaos, gaps: 0 } as PriceItem)
const UNIQUES = ECONOMY_GROUPS.find(g => g.unique)!

beforeAll(async () => {
  await loadGameData()
}, 600_000)

// Every unique on the real base at 1c, then the given prices.
function pricesFor (bases: string[], set: Record<string, number>): PriceItem[] {
  const names = new Set(bases.flatMap(b => uniquesOnBase(b)))
  return [...names].map(n => line(n, set[n] ?? 1))
}
function lookupOf (items: PriceItem[]) {
  return dropLookup(items, randomDropsOnBase(drops), tiers, new Set(), uniquesOnBase, bossDrop(drops))
}

describe('a base\'s chancing worth (PoE 1, real data)', () => {
  it('Heavy Belt: Mageblood counts, by how often it drops', () => {
    expect(uniquesOnBase('Heavy Belt')).toContain('Mageblood')
    const look = lookupOf(pricesFor(['Heavy Belt'], { Mageblood: 150 * DIVINE }))
    const c = chanceBase(look, 'Heavy Belt')!
    // The Loot tab's own average leaves the chase out; chancing counts it.
    expect(c.avg).toBeGreaterThan(look(UNIQUES, 'Heavy Belt')!.chaos * 10)
    expect(c.uniques[0]).toMatchObject({ name: 'Mageblood', chaos: 150 * DIVINE })
    // Mageblood is the rarest drop tier: well under 1% of chanced belts, so
    // a 150 div Mageblood makes Heavy Belt worth about half a divine.
    expect(c.uniques[0].share).toBeLessThan(0.01)
    expect(c.avg).toBeGreaterThan(0.25 * DIVINE)
    expect(c.avg).toBeLessThan(2 * DIVINE)
    expect(c.uniques.reduce((n, u) => n + u.share, 0)).toBeCloseTo(1)
  })

  it('a base with one unique is worth that unique', () => {
    expect(uniquesOnBase('Siege Axe')).toEqual(['Soul Taker'])
    const look = lookupOf(pricesFor(['Siege Axe'], { 'Soul Taker': 10 * DIVINE }))
    expect(chanceBase(look, 'Siege Axe')).toMatchObject({ avg: 10 * DIVINE, uniques: [{ name: 'Soul Taker', share: 1 }] })
  })

  it('a boss or league unique never counts: a Chance Orb can\'t make it', () => {
    // Eternal Damnation only drops from Lycia (the wiki's drop data).
    const base = basesOfUnique('Eternal Damnation')[0]
    expect(base).toBeTruthy()
    expect(drops['Eternal Damnation']?.b).toBe(1)
    const look = lookupOf(pricesFor([base], { 'Eternal Damnation': 500 * DIVINE }))
    const c = chanceBase(look, base)
    expect(c?.uniques.map(u => u.name) ?? []).not.toContain('Eternal Damnation')
    expect((c?.avg ?? 0)).toBeLessThan(2 * DIVINE)
  })

  it('every real unique base gets a worth, dearest first', () => {
    const look = lookupOf(pricesFor([...uniqueBases().keys()], { 'Mageblood': 150 * DIVINE, 'Headhunter': 150 * DIVINE, 'Soul Taker': 10 * DIVINE }))
    const list = chanceBases(look, uniqueBases().keys())
    expect(list.length).toBeGreaterThan(100)
    expect(list[0].base).toBe('Siege Axe')
    expect(list.slice(1, 3).map(c => c.base).sort()).toEqual(['Heavy Belt', 'Leather Belt'])
    for (let i = 1; i < list.length; i++) expect(list[i - 1].avg).toBeGreaterThanOrEqual(list[i].avg)
  })
})

function input (over: Partial<ComposeInput['prices']> = {}, tweak?: (p: ReturnType<typeof defaultPresets>) => void): ComposeInput {
  const p = defaultPresets()
  tweak?.(p)
  const look = lookupOf(pricesFor(['Heavy Belt', 'Leather Belt', 'Siege Axe'], { 'Mageblood': 150 * DIVINE, 'Soul Taker': 10 * DIVINE }))
  return {
    presets: normalizePresets(p),
    rules: [],
    edits: [],
    buildRules: { ...DEFAULT_BUILD_RULES },
    build: null,
    moves: [],
    safetyNet: { on: false, minChaos: 20 },
    prices: { lookup: null, safety: null, breakdown: null, chance: chanceBases(look, uniqueBases().keys()), divine: DIVINE, ...over },
    dustList: null,
    heldBack: () => false,
    stackHeld: () => false
  }
}
const normal = (base: string, cls = base === 'Siege Axe' ? 'Two Hand Axes' : 'Belts') => ({ ...itemFacts([`Item Class: ${cls}`, 'Rarity: Normal', base, '--------', 'Item Level: 84'].join('\n'), null), areaLevel: 83 })
const neverSinkChancing = (doc: ReturnType<typeof composeFilter>['doc']) => doc.blocks.filter(b => b.type === 'chancing')

describe('the chancing rule on NeverSink\'s file (PoE 1)', () => {
  it('replaces NeverSink\'s chancing tiers with the bases at 2 div', () => {
    const { doc } = composeFilter(neverSink('1-REGULAR'), input())
    expect(neverSinkChancing(doc).length).toBeGreaterThan(0)
    expect(neverSinkChancing(doc).every(b => b.disabled)).toBe(true)
    const ours = doc.blocks.filter(b => b.type === CHANCING_TYPE)
    expect(ours.map(b => [b.tier, b.conditions.find(c => c.key === 'BaseType')?.values])).toEqual([['chase', ['Heavy Belt']], ['bases', ['Siege Axe']]])
    const m = matchItem(doc, normal('Siege Axe'))
    expect(m.final?.block.type).toBe(CHANCING_TYPE)
    expect(m.visibility).toBe('Show')
    // A magic or corrupted one isn't for chancing.
    expect(matchItem(doc, { ...normal('Siege Axe'), rarity: 'Magic' }).final?.block.type).not.toBe(CHANCING_TYPE)
    expect(matchItem(doc, { ...normal('Siege Axe'), corrupted: true }).final?.block.type).not.toBe(CHANCING_TYPE)
    expect(validateFilter(doc).filter(e => e.block.type === CHANCING_TYPE).map(e => e.message)).toEqual([])
    expect(serializeFilter(doc)).toContain('CustomAlertSoundOptional "7chancing.mp3" 300')
  })

  it('without prices, or switched off, NeverSink\'s chancing tiers stay', () => {
    for (const cfg of [input({ chance: null }), input({ divine: null }), input({}, p => { p.chancing.on = false })]) {
      const { doc } = composeFilter(neverSink('1-REGULAR'), cfg)
      expect(doc.blocks.some(b => b.type === CHANCING_TYPE)).toBe(false)
      expect(neverSinkChancing(doc).some(b => !b.disabled)).toBe(true)
    }
  })

  it('one unique at 100 div shows the base, average or not, with its own gold look (WOKEPOET-1049)', () => {
    const { doc } = composeFilter(neverSink('1-REGULAR'), input())
    const belt = matchItem(doc, normal('Heavy Belt'))
    expect(belt.final?.block).toMatchObject({ type: CHANCING_TYPE, tier: 'chase' })
    expect(belt.final?.block.actions.find(a => a.key === 'SetBorderColor')?.args).toEqual(['255', '200', '40', '255'])
    expect(matchItem(doc, normal('Siege Axe')).final?.block.actions.find(a => a.key === 'SetBorderColor')?.args).toEqual(['0', '200', '80', '255'])
    // Mageblood here is 150 div: a 151 div chase line leaves the belt out.
    const above = composeFilter(neverSink('1-REGULAR'), input({}, p => { p.chancing.chase = 151 })).doc
    expect(matchItem(above, normal('Heavy Belt')).final?.block.type).not.toBe(CHANCING_TYPE)
    // Unticked, it leaves the rule too.
    const off = composeFilter(neverSink('1-REGULAR'), input({}, p => { p.chancing.off = ['Heavy Belt'] })).doc
    expect(matchItem(off, normal('Heavy Belt')).final?.block.type).not.toBe(CHANCING_TYPE)
  })

  it('the line follows the setting', () => {
    const { doc } = composeFilter(neverSink('1-REGULAR'), input({}, p => { p.chancing.div = 0.25; p.chancing.chase = 1000 }))
    const bases = doc.blocks.find(b => b.type === CHANCING_TYPE)!.conditions.find(c => c.key === 'BaseType')!.values
    expect(bases).toEqual(['Heavy Belt', 'Siege Axe'])
    expect(matchItem(doc, normal('Heavy Belt')).final?.block.type).toBe(CHANCING_TYPE)
  })

  it('a base switched off at the line leaves the rule; one ticked under the line joins it (Guy 2026-12-18)', () => {
    const bases = (doc: ReturnType<typeof composeFilter>['doc']) => doc.blocks.find(b => b.type === CHANCING_TYPE)?.conditions.find(c => c.key === 'BaseType')?.values
    // 0.25 div: Heavy Belt and Siege Axe at the line; Siege Axe switched off.
    const off = composeFilter(neverSink('1-REGULAR'), input({}, p => { p.chancing.div = 0.25; p.chancing.chase = 1000; p.chancing.off = ['Siege Axe'] })).doc
    expect(bases(off)).toEqual(['Heavy Belt'])
    expect(matchItem(off, normal('Siege Axe')).final?.block.type).not.toBe(CHANCING_TYPE)
    // 2 div: Heavy Belt is under the line; ticked, it shows with Siege Axe.
    const extra = composeFilter(neverSink('1-REGULAR'), input({}, p => { p.chancing.chase = 1000; p.chancing.extra = ['Heavy Belt'] })).doc
    expect(bases(extra)).toEqual(['Heavy Belt', 'Siege Axe'])
    // Every base at the line switched off: no chancing rule at all.
    const both = composeFilter(neverSink('1-REGULAR'), input({}, p => { p.chancing.chase = 1000; p.chancing.off = ['Siege Axe'] })).doc
    expect(both.blocks.some(b => b.type === CHANCING_TYPE)).toBe(false)
  })

  it('on our own skeleton too', () => {
    const { doc } = composeFilter('#TYPE: 3-STRICT', { ...input(), ownBase: true })
    expect(matchItem(doc, normal('Siege Axe')).final?.block.type).toBe(CHANCING_TYPE)
  })

  it('on by default at 2 div, also for settings saved before it', () => {
    expect(defaultPresets().chancing).toEqual({ on: true, div: 2, chase: 100, off: [], extra: [] })
    const old = defaultPresets() as Partial<ReturnType<typeof defaultPresets>>
    delete old.chancing
    expect(normalizePresets(old).chancing).toEqual({ on: true, div: 2, chase: 100, off: [], extra: [] })
    // Saved before the per-base switches: none switched.
    expect(normalizePresets({ ...defaultPresets(), chancing: { on: false, div: 5 } as never }).chancing).toEqual({ on: false, div: 5, chase: 100, off: [], extra: [] })
    expect(normalizePresets({ ...defaultPresets(), chancing: { on: true, div: 2, off: ['Heavy Belt', 'Heavy Belt', 7], extra: 'x' } as never }).chancing).toEqual({ on: true, div: 2, chase: 100, off: ['Heavy Belt'], extra: [] })
    // On by default doesn't count as a preset you switched on.
    expect(presetsOn(defaultPresets())).toBe(false)
    expect(presetsOn({ ...defaultPresets(), chancing: { on: false, div: 2, chase: 100, off: [], extra: [] } })).toBe(true)
  })

  it('the safety net doesn\'t read the chancing bases as unique bases', () => {
    const { doc } = composeFilter('#TYPE: 3-STRICT\nShow\n', input())
    const priced = lookupOf(pricesFor(['Siege Axe'], { 'Soul Taker': 10 * DIVINE }))
    expect(doc.blocks.some(b => b.type === CHANCING_TYPE)).toBe(true)
    expect(auditBases(doc, priced, 1).map(v => v.base)).not.toContain('Siege Axe')
  })

  it('no bases, no rule', () => {
    expect(chancingBlocks([], '2 div', { line: 100 * DIVINE, text: '100 div' })).toEqual([])
  })
})

// Runemastered and Runeforged bases only come as uniques: never a chancing
// base, whatever the uniques on them are worth (Guy 2026-12-18).
describe('Runemastered and Runeforged bases', () => {
  const dear = (() => ({ drop: { uniques: [{ name: 'Prism Guardian', chaos: 5000, tier: 1 }] } })) as unknown as PriceLookup
  it('are left out of the list', () => {
    expect(chanceableBase('Runemastered Intricate Crest Shield')).toBe(false)
    expect(chanceableBase('Runeforged Morning Star')).toBe(false)
    expect(chanceableBase('Intricate Crest Shield')).toBe(true)
    expect(chanceBases(dear, ['Runemastered Intricate Crest Shield', 'Runeforged Morning Star', 'Intricate Crest Shield']).map(c => c.base)).toEqual(['Intricate Crest Shield'])
  })
})
