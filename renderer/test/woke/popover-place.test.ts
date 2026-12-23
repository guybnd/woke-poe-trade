import { describe, expect, it } from 'vitest'
import { placePopover, pointerStays } from '@/web/ui/popover-place'
import type { Placement } from '@/web/ui/popover-place'

const screen = { left: 0, top: 0, right: 1000, bottom: 600 }
const target = { left: 480, top: 300, right: 520, bottom: 320 }
const place = (placement: Placement, over: object = {}) =>
  placePopover({ target, width: 200, height: 100, placement, gap: 10, clip: screen, bounds: screen, ...over })

describe('where a popover goes', () => {
  it('on the side asked for, lined up as asked', () => {
    expect(place('bottom')).toEqual({ side: 'bottom', left: 400, top: 330, arrow: 100 })
    expect(place('top')).toMatchObject({ side: 'top', left: 400, top: 190 })
    expect(place('bottom-start')).toMatchObject({ left: 480, top: 330, arrow: 20 })
    expect(place('bottom-end')).toMatchObject({ left: 320, top: 330, arrow: 180 })
    expect(place('right-start')).toMatchObject({ side: 'right', left: 530, top: 300, arrow: 10 })
    expect(place('left')).toMatchObject({ side: 'left', left: 270, top: 260, arrow: 50 })
  })
  it('on the other side where there is no room', () => {
    const low = { ...target, top: 560, bottom: 580 }
    expect(place('bottom-end', { target: low })).toMatchObject({ side: 'top', top: 450, left: 320 })
    const right = { ...target, left: 900, right: 940 }
    expect(place('right-start', { target: right })).toMatchObject({ side: 'left', left: 690 })
  })
  it('lined up with the other end where that one runs off', () => {
    const left = { ...target, left: 10, right: 50 }
    expect(place('bottom-end', { target: left })).toMatchObject({ side: 'bottom', left: 10 })
  })
  it('as asked where no side has room, and never past its window\'s near edge', () => {
    expect(place('bottom', { height: 590 }).side).toBe('bottom')
    const box = { left: 450, top: 0, right: 640, bottom: 600 }
    expect(place('bottom', { bounds: box }).left).toBe(450)
    expect(place('bottom', { bounds: { ...box, left: 200, right: 560 } }).left).toBe(360)
  })
})

it('the pointer may cross the gap to the popover, not leave past it', () => {
  const pop = { left: 400, top: 330, right: 600, bottom: 430 }
  const stays = (x: number, y: number) => pointerStays(x, y, target, pop, 'bottom', 10)
  expect(stays(500, 310)).toBe(true)
  expect(stays(500, 325)).toBe(true)
  expect(stays(410, 325)).toBe(true)
  expect(stays(500, 432)).toBe(true)
  expect(stays(500, 440)).toBe(false)
  expect(stays(470, 310)).toBe(false)
  expect(stays(500, 295)).toBe(false)
})
