import { describe, expect, it } from 'vitest'
import { levelWheel } from '@/web/woke/ui/tooltip/level-wheel'
import type { LevelWheel } from '@/web/woke/ui/tooltip/level-wheel'

// Guy (12 Dec): a gem tooltip's level moves with the mouse wheel.
describe('gem level wheel', () => {
  const range = { min: 13, max: 40 }
  it('steps one level per mouse notch, up raises it', () => {
    const s: LevelWheel = { px: 0, dir: 0 }
    expect(levelWheel(s, { deltaY: -100, deltaMode: 0 }, 13, range)).toEqual({ take: true, at: 14 })
    expect(levelWheel(s, { deltaY: 100, deltaMode: 0 }, 14, range)).toEqual({ take: true, at: 13 })
    expect(levelWheel(s, { deltaY: -3, deltaMode: 1 }, 20, range)).toEqual({ take: true, at: 21 })
  })
  // Review (12 Dec): at the end of the range the list must still scroll.
  it("doesn't take the wheel at either end", () => {
    const s: LevelWheel = { px: 0, dir: 0 }
    expect(levelWheel(s, { deltaY: 100, deltaMode: 0 }, 13, range).take).toBe(false)
    expect(levelWheel(s, { deltaY: -100, deltaMode: 0 }, 40, range).take).toBe(false)
    expect(levelWheel(s, { deltaY: 0, deltaMode: 0 }, 20, range).take).toBe(false)
  })
  it("adds up a touchpad's small steps instead of racing to the end", () => {
    const s: LevelWheel = { px: 0, dir: 0 }
    let at = 13
    for (let i = 0; i < 20; i++) at = levelWheel(s, { deltaY: -10, deltaMode: 0 }, at, range).at
    expect(at).toBe(17)
  })
})
