// Listed at Faustus bar (Guy, 2026-12-02): a Watcher's Eye listed at 15 div
// got "Set 14c / Set 15c" from a bait ask the verdict had set aside, and the
// bar showed a chip for every Watcher's Eye listed.
import { describe, expect, it } from 'vitest'
import { asksAtMost, sameCopies, sameMods, suggestions } from '@/web/woke/net-worth/listed-target'
import { asksOf } from '@/web/woke/price-insight/last-asks'
import { buildInsight, type InsightListing } from '@/web/woke/price-insight/insight'
import type { Sale } from '@/web/woke/net-worth/sales'

const T0 = 1_000_000_000_000
const DIV = 172

// PoE 1: Guy's Watcher's Eye as Ctrl+Alt+C copies it.
const WATCHERS_EYE = `Item Class: Jewels
Rarity: Unique
Watcher's Eye
Prismatic Jewel
--------
Limited to: 1
--------
Item Level: 85
--------
{ Unique Modifier — Life }
6(4-6)% increased maximum Life
{ Unique Modifier — Defences, Energy Shield }
5(4-6)% increased maximum Energy Shield
{ Unique Modifier — Mana }
5(4-6)% increased maximum Mana
{ Unique Modifier — Block }
6(5-8)% chance to Block Spell Damage while affected by Discipline
{ Unique Modifier — Damage, Elemental, Cold }
Damage Penetrates 12(10-15)% Cold Resistance while affected by Hatred
{ Unique Modifier — Damage, Elemental, Fire }
42(40-60)% increased Fire Damage while affected by Anger
--------
One by one, they stood their ground against a creature
they had no hope of understanding.`

// PoE 2: a unique from the fixtures (The Eternal Spark).
const ETERNAL_SPARK = `Item Class: Foci
Rarity: Unique
The Eternal Spark
Crystal Focus
--------
Item Level: 81
--------
{ Unique Modifier — Defences }
56(50-70)% increased Energy Shield
{ Unique Modifier — Mana }
40% increased Mana Regeneration Rate while stationary
{ Unique Modifier — Elemental, Lightning, Resistance }
+26(20-30)% to Lightning Resistance
{ Unique Modifier — Elemental, Lightning, Resistance }
+5% to Maximum Lightning Resistance
{ Unique Modifier — Mana }
40% increased Mana Regeneration Rate`

const mods = (...d: string[]) => ({ explicitMods: d.map(description => ({ description })) })
const we = (id: string, amount: number, tip?: Record<string, unknown>): Sale =>
  ({ id, at: T0, name: "Watcher's Eye", typeLine: 'Prismatic Jewel', baseType: 'Prismatic Jewel', frameType: 3, icon: '', stack: 1, price: { amount, currency: 'divine' }, tab: { name: '9' }, ...(tip ? { tip } : {}) })
const THIS_ONE = mods('6% increased maximum Life', '5% increased maximum Energy Shield', '5% increased maximum Mana',
  '6% chance to Block Spell Damage while affected by Discipline', 'Damage Penetrates 12% Cold Resistance while affected by Hatred',
  '42% increased Fire Damage while affected by Anger')
const OTHER = mods('4% increased maximum Life', '6% increased maximum Energy Shield', '6% increased maximum Mana',
  '11% of Cold and Lightning Damage taken as Fire Damage while affected by Purity of Fire')

describe('Listed bar: this very copy', () => {
  it('tells a listing of this copy by its mods (PoE 1)', () => {
    expect(sameMods(WATCHERS_EYE, THIS_ONE)).toBe(true)
    expect(sameMods(WATCHERS_EYE, OTHER)).toBe(false)
    expect(sameMods(WATCHERS_EYE, undefined)).toBeNull()
    expect(sameMods(WATCHERS_EYE.replace('Anger\n', 'Anger — Unscalable Value\n'), THIS_ONE)).toBe(true)
  })

  it('tells a listing of this copy by its mods (PoE 2)', () => {
    expect(sameMods(ETERNAL_SPARK, mods('56% increased Energy Shield', '+26% to Lightning Resistance', '+5% to Maximum Lightning Resistance'))).toBe(true)
    expect(sameMods(ETERNAL_SPARK, mods('60% increased Energy Shield', '+26% to Lightning Resistance'))).toBe(false)
  })

  it('narrows many same-name listings to the copy checked, else keeps them all', () => {
    const many = [we('a', 40, OTHER), we('b', 15, THIS_ONE), ...Array.from({ length: 70 }, (_, i) => we(`x${i}`, 23, OTHER))]
    expect(sameCopies(WATCHERS_EYE, many).map(l => l.id)).toEqual(['b'])
    const noTips = [we('a', 40), we('b', 15)]
    expect(sameCopies(WATCHERS_EYE, noTips)).toHaveLength(2)
  })
})

describe('Listed bar: suggestions skip asks the verdict set aside', () => {
  const row = (id: string, amount: number, currency: string, extra: Partial<InsightListing> = {}): InsightListing => ({
    id, priceAmount: amount, priceCurrency: currency, indexedAt: new Date(T0 - 3600_000).toISOString(), hasNote: true, hasFee: true,
    isMine: false, accountName: id, accountStatus: 'online', listedTimes: 1, ...extra
  })
  // Your 15 div, a 15c whisper bait, then real asks from 15 div up.
  const rows = [
    row('mine', 15, 'divine', { isMine: true }),
    row('bait', 15, 'chaos', { hasFee: false }),
    row('b1', 15, 'divine'), row('b2', 16, 'divine'), row('b3', 18, 'divine'), row('b4', 20, 'divine'), row('b5', 24, 'divine')
  ]

  it('drops the bait and suggests in divines', () => {
    const insight = buildInsight(rows, { divine: DIV, now: T0 })
    expect(insight.dropped.get('bait')).toBeTruthy()
    const before = asksOf(rows, DIV, null)
    expect(suggestions(before.chaos[0], DIV, before.cheapest)?.match).toEqual({ amount: 15, currency: 'chaos' })
    const a = asksOf(rows, DIV, null, null, false, rows.length, insight.dropped)
    const s = suggestions(a.chaos[0], DIV, a.cheapest)!
    expect(s.match).toEqual({ amount: 15, currency: 'divine' })
    expect(s.under).toEqual({ amount: 14, currency: 'divine' })
  })

  it('hides a button your listing already meets', () => {
    const mine = { price: { amount: 15, currency: 'divine' } }
    expect(asksAtMost(mine, { amount: 15, currency: 'divine' }, DIV)).toBe(true)
    expect(asksAtMost(mine, { amount: 14, currency: 'divine' }, DIV)).toBe(false)
    expect(asksAtMost({ price: { amount: 120, currency: 'chaos' } }, { amount: 1, currency: 'divine' }, DIV)).toBe(true)
    expect(asksAtMost({ price: { amount: 120, currency: 'chaos' } }, { amount: 1, currency: 'divine' }, null)).toBe(false)
  })
})
