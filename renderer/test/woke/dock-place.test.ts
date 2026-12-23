// The icon row stays whole on screen, like a pin.
import { describe, expect, it } from 'vitest'
import { dockSpot } from '@/web/woke/dock/place'

describe('dockSpot', () => {
  it('pulls a row saved near the right or bottom edge back in by its size', () => {
    expect(dockSpot(97, 96, { w: 300, h: 40 })).toEqual({
      left: 'min(97%, calc(100% - 300px / var(--w-ui-scale, 1)))',
      top: 'min(96%, calc(100% - 40px / var(--w-ui-scale, 1)))'
    })
  })
  it('centred (the default), x is the middle of the row and it never leaves the screen', () => {
    expect(dockSpot(50, 92, { w: 300, h: 40 }, 300)).toEqual({
      left: 'max(0px, min(calc(50% - 150px / var(--w-ui-scale, 1)), calc(100% - 300px / var(--w-ui-scale, 1))))',
      top: 'min(92%, calc(100% - 40px / var(--w-ui-scale, 1)))'
    })
  })
})
