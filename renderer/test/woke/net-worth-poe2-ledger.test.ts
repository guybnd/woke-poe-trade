// PoE 2 Net worth as PoE 1's window (poe2-ledger.ts, pick A 2026-12-17):
// real PoE 2 items from a public-tab sync (icons as the trade site sends
// them) grouped into item table lines, Where it is kinds, the per-sync
// history's chart points, Since last sync and Per hour's read points.
import { describe, it, expect } from 'vitest'
import { categoryOfKind, iconPath, kindOf, lineKey, poe2Ledger, pointOf, readPointsOf, seriesOf, sinceLastSync } from '@/web/woke/net-worth/poe2-ledger'
import type { Poe2HistoryPoint } from '@/web/woke/net-worth/poe2-ledger'
import type { Poe2StashItem } from '@/web/woke/net-worth/poe2-stash'
import { playRate } from '@/web/woke/net-worth/play-time'

const CDN = 'https://web.poecdn.com/gen/image/'
const ICONS = {
  divine: CDN + 'WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvQ3VycmVuY3lNb2RWYWx1ZXMiLCJ3IjoxLCJoIjoxLCJzY2FsZSI6MSwicmVhbG0iOiJwb2UyIn1d/af4036c345/CurrencyModValues.png',
  chaos: CDN + 'WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvQ3VycmVuY3lSZXJvbGxSYXJlIiwidyI6MSwiaCI6MSwic2NhbGUiOjEsInJlYWxtIjoicG9lMiJ9XQ/20cd0159b7/CurrencyRerollRare.png',
  rune: CDN + 'WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvUnVuZXMvRW5oYW5jZVJ1bmVUaWVyMiIsInciOjEsImgiOjEsInNjYWxlIjoxLCJyZWFsbSI6InBvZTIifV0/6b729ab5a0/EnhanceRuneTier2.png',
  essence: CDN + 'WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvRXNzZW5jZS9HcmVhdGVyUmFyaXR5UmVzaXN0YW5jZUVzc2VuY2UiLCJ3IjoxLCJoIjoxLCJzY2FsZSI6MSwicmVhbG0iOiJwb2UyIn1d/a4d4af6be6/GreaterRarityResistanceEssence.png',
  tablet: CDN + 'WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvUHJlY3Vyc29yVGFibGV0cy9QcmVjdXJzb3JUYWJsZXRBYnlzc1VuaXF1ZTEiLCJ3IjoxLCJoIjoxLCJzY2FsZSI6MSwicmVhbG0iOiJwb2UyIn1d/a5c2d8a638/PrecursorTabletAbyssUnique1.png',
  ultimatum: CDN + 'WzI1LDE0LHsiZiI6IjJESXRlbXMvTWFwcy9VbHRpbWF0dW1UcmlhbEl0ZW0iLCJ3IjoxLCJoIjoxLCJzY2FsZSI6MSwicmVhbG0iOiJwb2UyIn1d/ca16daf7d4/UltimatumTrialItem.png',
  rib: CDN + 'WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvQWJ5c3MvUHJlc2VydmVkUmlicyIsInciOjEsImgiOjEsInNjYWxlIjoxLCJyZWFsbSI6InBvZTIifV0/eaf67c0a87/PreservedRibs.png',
  flux: CDN + 'WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvRXhwZWRpdGlvbjIvQXJjYW5lRmx1eEZpcmUiLCJ3IjoxLCJoIjoxLCJzY2FsZSI6MSwicmVhbG0iOiJwb2UyIn1d/5b5fe6a034/ArcaneFluxFire.png',
  splinter: CDN + 'WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvQnJlYWNoL0JyZWFjaHN0b25lU3BsaW50ZXIiLCJ3IjoxLCJoIjoxLCJzY2FsZSI6MSwicmVhbG0iOiJwb2UyIn1d/00c84e43a8/BreachstoneSplinter.png'
}

let n = 0
function item (typeLine: string, icon: string, o: Partial<Poe2StashItem> = {}): Poe2StashItem {
  return { id: `i${++n}`, name: '', typeLine, baseType: typeLine, frameType: 5, icon, stack: 1, ilvl: 0, tab: '$CUR', x: 0, y: 0, ask: null, indexed: 0, readAt: 1, category: 'currency', ...o } as Poe2StashItem
}

// Chaos each, as poe.ninja's PoE 2 prices had them (divine 210.8 ex, 30.87 chaos... here in chaos).
const PRICE: Record<string, number> = { 'Divine Orb': 300, 'Chaos Orb': 9.7, 'Greater Iron Rune': 8.9, 'Greater Essence of Opulence': 54, 'Preserved Rib': 18, 'Blazing Flux': 28, 'Breach Splinter': 0.35 }
const priced = (i: Poe2StashItem) => PRICE[i.typeLine] != null ? { chaos: PRICE[i.typeLine], graph: [0, 0, 0, 0, 0, 0, i.typeLine === 'Chaos Orb' ? 4.4 : 0] } : null

const STASH = (): Poe2StashItem[] => [
  item('Divine Orb', ICONS.divine, { stack: 4 }),
  item('Chaos Orb', ICONS.chaos, { stack: 79 }),
  item('Greater Iron Rune', ICONS.rune, { stack: 3, tab: 'Sock' }),
  item('Greater Essence of Opulence', ICONS.essence, { stack: 2, tab: 'ESS' }),
  item('Abyss Tablet', ICONS.tablet, { name: 'Unforeseen Consequences', frameType: 3, category: 'map', tab: '2', ask: { amount: 120, currency: 'exalted' } }),
  item('Inscribed Ultimatum', ICONS.ultimatum, { category: 'map', tab: '1' }),
  item('Inscribed Ultimatum', ICONS.ultimatum, { category: 'map', tab: '1' }),
  item('Preserved Rib', ICONS.rib, { stack: 2, tab: 'abyss' }),
  item('Blazing Flux', ICONS.flux, { tab: 'Exped\\Breach' }),
  item('Breach Splinter', ICONS.splinter, { stack: 20, tab: 'Fragments' })
]

describe('kind of a PoE 2 item (Where it is)', () => {
  it('reads the art path out of a poecdn icon', () => {
    expect(iconPath(ICONS.rune)).toBe('2DItems/Currency/Runes/EnhanceRuneTier2')
    expect(iconPath('https://example.com/x.png')).toBe('')
    expect(iconPath(undefined)).toBe('')
  })
  it('tells runes, essences, tablets, trials, abyss, expedition and breach apart from currency', () => {
    const kinds = STASH().map(i => [i.typeLine, kindOf(i)])
    expect(Object.fromEntries(kinds)).toEqual({
      'Divine Orb': 'Currency',
      'Chaos Orb': 'Currency',
      'Greater Iron Rune': 'Runes',
      'Greater Essence of Opulence': 'Essences',
      'Abyss Tablet': 'Tablets',
      'Inscribed Ultimatum': 'Trials',
      'Preserved Rib': 'Abyss',
      'Blazing Flux': 'Expedition',
      'Breach Splinter': 'Breach'
    })
  })
  it('falls back on the trade category for gear and gems', () => {
    expect(kindOf({ icon: '', category: 'weapon', frameType: 2 })).toBe('Gear')
    expect(kindOf({ icon: '', category: 'gem', frameType: 4 })).toBe('Gems')
    expect(categoryOfKind('Runes')).toBe('other')
    expect(categoryOfKind('Currency')).toBe('currency')
  })
})

describe('the item table lines', () => {
  it('stacks currency by name and keeps each other item apart, valued at poe.ninja', () => {
    const l = poe2Ledger(STASH(), priced)
    const chaos = l.lines.find(x => x.name === 'Chaos Orb')!
    expect(chaos).toMatchObject({ count: 79, unitChaos: 9.7, tabs: ['$CUR'], frame: 5 })
    expect(chaos.chaos).toBeCloseTo(766.3)
    // Two Inscribed Ultimatums (frame 5) stack into one unpriced line.
    const ult = l.lines.find(x => x.name === 'Inscribed Ultimatum')!
    expect(ult).toMatchObject({ count: 2, state: 'unpriced' })
    // A unique is its own line, by its name.
    expect(l.lines.find(x => x.name === 'Unforeseen Consequences')).toMatchObject({ key: expect.stringMatching(/^id\|/), state: 'unpriced' })
    expect(l.unpriced).toBe(2)
    expect(l.chaos).toBeCloseTo(4 * 300 + 79 * 9.7 + 3 * 8.9 + 2 * 54 + 2 * 18 + 28 + 20 * 0.35)
    expect(l.kinds[0]).toMatchObject({ kind: 'Currency', icon: ICONS.divine })
    expect(l.tabs[0]).toMatchObject({ name: '$CUR', count: 2 })
    expect(l.tabs.map(t => t.name)).toContain('1')
  })
  it('takes your own price and leaves out what you left out', () => {
    const items = STASH()
    const ult = lineKey(items[5])
    const chaosKey = lineKey(items[1])
    const l = poe2Ledger(items, priced, { mine: { [ult]: 5 }, ignored: [chaosKey] })
    expect(l.lines.find(x => x.key === ult)).toMatchObject({ mine: true, unitChaos: 5, chaos: 10 })
    expect(l.lines.find(x => x.key === chaosKey)).toMatchObject({ state: 'ignored' })
    expect(l.ignored).toBe(1)
    expect(l.unpriced).toBe(1)
  })
})

describe('the per-sync history', () => {
  const DIV = 300
  const pts = (): Poe2HistoryPoint[] => {
    const a = STASH()
    const before = poe2Ledger(a.map(i => i.typeLine === 'Chaos Orb' ? { ...i, stack: 65 } : i).filter(i => i.typeLine !== 'Blazing Flux'), priced)
    const now = poe2Ledger(a, priced)
    return [
      { at: 1000, chaos: 2000, byKind: { Currency: 2000 }, divine: 250 },
      pointOf(2000, before, DIV),
      pointOf(3000, now, DIV)
    ]
  }
  it('a point keeps the total, the kinds, the divine rate and the item counts', () => {
    const p = pts()[2]
    expect(p.divine).toBe(300)
    expect(p.byKind.Runes).toBeCloseTo(26.7)
    expect(p.counts![lineKey(STASH()[1])]).toBe(79)
  })
  it('the chart keeps each point at its own divine rate', () => {
    const s = seriesOf(pts(), 999)
    expect(s.map(x => x.at)).toEqual([1000, 2000, 3000])
    expect(s[0].div).toBe(8)
    expect(s[0].netDiv).toBeNull()
    expect(s[2].netDiv).toBeCloseTo((14 * 9.7 + 28) / DIV)
    expect(s[0].byCategory.currency).toBe(8)
  })
  it('Since last sync lists what came in, at today\'s prices', () => {
    const l = poe2Ledger(STASH(), priced)
    const since = sinceLastSync(pts(), l, 3000)!
    expect(since.chaos).toBeCloseTo(14 * 9.7 + 28)
    expect(since.changes.map(c => [c.name, c.delta])).toEqual([['Chaos Orb', 14], ['Blazing Flux', 1]])
    // No sync before, or a sync not in the history: nothing to compare.
    expect(sinceLastSync(pts().slice(2), l, 3000)).toBeNull()
    expect(sinceLastSync(pts(), l, 4000)).toBeNull()
  })
  it('Per hour reads the syncs as PoE 1 reads its stash reads', () => {
    const H = 3_600_000
    const held = { was: 3000, now: 3000 }
    const points = readPointsOf([
      { at: 0, chaos: 3000, byKind: {} },
      { at: H, chaos: 3300, byKind: {}, gain: 300, held },
      { at: 2 * H, chaos: 3450, byKind: {}, gain: 150, held }
    ])
    expect(points.map(p => p.netChaos)).toEqual([null, 300, 150])
    // Mapping the whole two hours (Client.txt marks).
    const r = playRate(points, [{ at: 0, s: 'map' }], 0, 2 * H)
    expect(r.chaos).toBe(450)
    expect(r.perHour).toBeCloseTo(225)
  })
})
