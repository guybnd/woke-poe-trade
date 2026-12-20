// League mechanics price lists (mechanics/price-rows.ts): the top live row is
// tagged "best", the next "next", and the value bar is the row's fill. PoE 1
// and PoE 2 lists share it (MechanicPrices.vue).
import { describe, expect, it } from 'vitest'
import { barWidth, rankTag } from '@/web/woke/mechanics/price-rows'

describe('best and next tags', () => {
  const a = { name: 'Faceted Fossil' }
  const b = { name: 'Hollow Fossil' }
  const c = { name: 'Fractured Fossil' }

  it('tags the top row best and the second next, nothing else', () => {
    const g = { best: a, next: b }
    expect([a, b, c].map(r => rankTag(r, g))).toEqual(['best', 'next', null])
  })

  it('tags nothing in an unranked group', () => {
    expect([a, b].map(r => rankTag(r, { best: a, next: b, unranked: true }))).toEqual([null, null])
  })

  it('a group with one live row has a best and no next', () => {
    expect([a, b].map(r => rankTag(r, { best: a }))).toEqual(['best', null])
  })

  it('an estimates-only group (no live rows) tags nothing', () => {
    expect([a, b].map(r => rankTag(r, {}))).toEqual([null, null])
  })
})

describe('value fill', () => {
  it('is the share of the top price, at least a sliver', () => {
    expect(barWidth(138, 138)).toBe('100%')
    expect(barWidth(69, 138)).toBe('50%')
    expect(barWidth(0.1, 138)).toBe('3%')
    expect(barWidth(5, 0)).toBe('0%')
  })
})
