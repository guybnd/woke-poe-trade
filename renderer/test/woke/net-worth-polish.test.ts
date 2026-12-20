// Net worth polish (WOKEPOET-1095): the time bar's in-segment labels and the
// one-line basket's arrows. Shared by PoE 1 and PoE 2 (both panels use them).
import { describe, expect, it } from 'vitest'
import { fitsIn, splitLabels } from '@/web/woke/net-worth/split-fit'
import { moveCaret, moveSize } from '@/web/woke/net-worth/basket'
import { span } from '@/web/woke/net-worth/play-time'

const MIN = 60_000
const HOUR = 60 * MIN

describe('splitLabels', () => {
  // A real PoE 1 evening: 2h 10m of maps, 25m in hideout, 4m in other areas.
  const evening = [
    { id: 'map', short: 'Maps', ms: 2 * HOUR + 10 * MIN },
    { id: 'hub', short: 'Hideout', ms: 25 * MIN },
    { id: 'other', short: 'Other', ms: 4 * MIN }
  ]
  it('names the big segment, gives the middle one its time, leaves a sliver blank', () => {
    const out = splitLabels(evening, 320, span)
    expect(out.map).toBe(`Maps ${span(2 * HOUR + 10 * MIN)}`)
    expect(out.hub).toBe(span(25 * MIN))
    expect(out.other).toBe('')
  })
  it('drops to nothing when the bar is too narrow, and never overflows a segment', () => {
    const narrow = splitLabels(evening, 60, span)
    for (const x of evening) {
      const px = 60 * x.ms / evening.reduce((s, y) => s + y.ms, 0)
      if (narrow[x.id]) expect(fitsIn(narrow[x.id], px)).toBe(true)
    }
    expect(splitLabels(evening, 0, span)).toEqual({ map: '', hub: '', other: '' })
  })
  it('a PoE 2 window with only maps names it', () => {
    expect(splitLabels([{ id: 'map', short: 'Maps', ms: 50 * MIN }], 280, span).map).toBe(`Maps ${span(50 * MIN)}`)
  })
})

describe('basket arrows', () => {
  it('up, down and flat', () => {
    expect(moveCaret(0.2)).toBe('fas fa-caret-up')
    expect(moveCaret(-0.05)).toBe('fas fa-caret-down')
    expect(moveCaret(0.004)).toBe('fas fa-minus')
    expect(moveSize(-0.171)).toBe('17%')
  })
})
