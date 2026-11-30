// matchItem indexes a settled doc (by base, class and rarity): it must
// decide exactly what a walk of every block decides, and notice when a
// doc's blocks or lists change.
import { describe, expect, it } from 'vitest'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { matchItem, settleDoc } from '@/web/woke/loot-filter/match'
import type { MatchResult } from '@/web/woke/loot-filter/match'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { neverSink } from '../helpers/neversink'

const facts = (baseType: string | undefined, over: Partial<ItemFacts> = {}): ItemFacts => ({
  name: baseType ?? 'Thing',
  baseType,
  rarity: 'Normal',
  itemLevel: 83,
  areaLevel: 83,
  quality: 0,
  stackSize: 1,
  socketGroups: [],
  identified: true,
  corrupted: false,
  influences: [],
  explicitModNames: [],
  ...over
} as ItemFacts)

const outcome = (m: MatchResult) => ({
  final: m.final?.block.index ?? null,
  finalConds: m.final?.conditions.map(c => c.result) ?? null,
  layers: m.layers.map(l => [l.block.index, l.conditions.map(c => c.result)]),
  uncertain: m.uncertain.map(u => [u.block.index, u.conditions.map(c => c.result)]),
  visibility: m.visibility,
  actions: m.actions
})

// A new object every time is walked whole: the reference answer.
const whole = (doc: FilterDoc, item: ItemFacts, brief = false) => matchItem({ ...doc }, item, { brief })

describe('matchItem index', () => {
  for (const level of ['1-REGULAR', '5-UBER-STRICT'] as const) {
    it(`matches like a walk of every block (${level})`, () => {
      const doc = settleDoc(parseFilter(neverSink(level)))
      const classOf = new Map<string, string>()
      for (const b of doc.blocks) {
        const cls = b.conditions.find(c => c.key === 'Class')?.values[0]
        for (const c of b.conditions) if (c.key === 'BaseType' && cls) for (const v of c.values) classOf.set(v, cls)
      }
      const bases = [...classOf.keys()].filter((_, i) => i % 3 === 0)
      expect(bases.length).toBeGreaterThan(100)
      let n = 0
      for (const base of bases) {
        for (const rarity of ['Normal', 'Rare', 'Unique'] as const) {
          for (const itemClass of [classOf.get(base), undefined]) {
            const item = facts(base, { rarity, itemClass, stackSize: 3 })
            expect(outcome(matchItem(doc, item))).toEqual(outcome(whole(doc, item)))
            expect(outcome(matchItem(doc, item, { brief: true }))).toEqual(outcome(whole(doc, item, true)))
            n++
          }
        }
      }
      expect(n).toBeGreaterThan(600)
      // No base: every block.
      expect(outcome(matchItem(doc, facts(undefined)))).toEqual(outcome(whole(doc, facts(undefined))))
    })
  }

  const SMALL = `Show # first
  BaseType == "Chaos Orb"
  SetFontSize 45

Show # second
  Class "Currency"
  SetFontSize 30

Show # rings
  Class "Rings"
  Rarity Rare
  SetFontSize 35
`

  it('sees a replaced base list, a disabled block and a new block', async () => {
    const doc = settleDoc(parseFilter(SMALL))
    const chaos = facts('Chaos Orb', { itemClass: 'Stackable Currency' })
    const font = (m: MatchResult) => m.actions.find(a => a.key === 'SetFontSize')?.args[0]
    matchItem(doc, chaos)
    expect(font(matchItem(doc, chaos))).toBe('45')
    await Promise.resolve()
    doc.blocks[0].conditions[0].values = ['Exalted Orb']
    await Promise.resolve()
    expect(font(matchItem(doc, chaos))).toBe('30')
    doc.blocks[0].conditions[0].values = ['Chaos Orb']
    await Promise.resolve()
    expect(font(matchItem(doc, chaos))).toBe('45')
    doc.blocks[0].disabled = true
    await Promise.resolve()
    expect(font(matchItem(doc, chaos))).toBe('30')
    const added = parseFilter('Show\n  BaseType == "Chaos Orb"\n  SetFontSize 40\n').blocks[0]
    doc.blocks.unshift(added)
    await Promise.resolve()
    expect(font(matchItem(doc, chaos))).toBe('40')
    const ring = facts('Iron Ring', { itemClass: 'Rings', rarity: 'Rare' })
    expect(font(matchItem(doc, ring))).toBe('35')
    expect(font(matchItem(doc, { ...ring, rarity: 'Magic' }))).toBeUndefined()
    expect(font(matchItem(doc, ring))).toBe('35')
  })

  it('keeps an empty class apart from an unknown one', () => {
    const doc = settleDoc(parseFilter(SMALL))
    const ring = (itemClass: string | undefined) => facts('Iron Ring', { itemClass, rarity: 'Rare' })
    for (const cls of ['', undefined, '', undefined]) {
      expect(outcome(matchItem(doc, ring(cls)))).toEqual(outcome(whole(doc, ring(cls))))
    }
  })
})
