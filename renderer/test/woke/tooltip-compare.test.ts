// Two kept tooltips dropped together compare: each lights the lines the other lacks.
import { beforeEach, describe, expect, it } from 'vitest'
import { linesNotIn, pairParked, parkTip, parkedTips, moveParked, unparkTip, setParkedOverGame } from '@/web/woke/ui/tooltip/tooltip'
import type { TipEntry } from '@/web/woke/ui/tooltip/tooltip'

const entry = (name: string) => ({ content: { kind: 'item', name }, anchor: { left: 0, right: 10, top: 0, bottom: 10 } }) as unknown as TipEntry
const ids = () => parkedTips.value.map(p => p.id)

describe('compare kept tooltips', () => {
  beforeEach(() => { parkedTips.value = [] })

  it('lights lines by text: a different roll differs, the same line does not', () => {
    // PoE 1 rings; PoE 2 the same wording rules.
    const a = ['+40 to maximum Life', '+30% to Fire Resistance', 'Item Level: 84']
    const b = ['+52 to maximum Life', '+30%  to Fire Resistance', 'Item Level: 84']
    expect([...linesNotIn(a, b)]).toEqual([0])
    expect([...linesNotIn(b, a)]).toEqual([0])
    // PoE 2 waystone vs another: an extra line lights alone.
    expect([...linesNotIn(['Waystone Tier: 15', 'Monsters have 30% increased Area of Effect'], ['Waystone Tier: 15'])]).toEqual([1])
  })

  it('pairs on drop, splits when either moves away, and a closed one frees its pair', () => {
    parkTip(entry('A'), { left: 0, top: 0 }, false)
    parkTip(entry('B'), { left: 300, top: 0 }, false)
    parkTip(entry('C'), { left: 600, top: 0 }, false)
    const [a, b, c] = ids()
    pairParked(b, a, { left: 200, top: 0 })
    expect(parkedTips.value.find(p => p.id === a)?.pair).toBe(b)
    expect(parkedTips.value.find(p => p.id === b)?.pair).toBe(a)
    // Dropping C on A takes A from B.
    pairParked(c, a, { left: 200, top: 0 })
    expect(parkedTips.value.find(p => p.id === b)?.pair).toBeUndefined()
    expect(parkedTips.value.find(p => p.id === a)?.pair).toBe(c)
    moveParked(a, { left: 10, top: 400 })
    expect(parkedTips.value.every(p => p.pair == null)).toBe(true)
    pairParked(b, c, { left: 0, top: 0 })
    unparkTip(c)
    expect(parkedTips.value.find(p => p.id === b)?.pair).toBeUndefined()
  })

  it('a kept one pushed out by the limit of 6 frees its pair', () => {
    for (let i = 0; i < 6; i++) parkTip(entry(`T${i}`), { left: i * 10, top: 0 }, false)
    const [first, second] = ids()
    pairParked(second, first, { left: 0, top: 0 })
    parkTip(entry('T6'), { left: 0, top: 0 }, false)
    expect(ids()).not.toContain(first)
    expect(parkedTips.value.find(p => p.id === second)?.pair).toBeUndefined()
  })

  it('marks one to stay over the game', () => {
    parkTip(entry('A'), { left: 0, top: 0 }, false)
    const [a] = ids()
    setParkedOverGame(a, true)
    expect(parkedTips.value[0].overGame).toBe(true)
  })
})
