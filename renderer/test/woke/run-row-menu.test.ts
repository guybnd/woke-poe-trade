import { describe, expect, it, vi } from 'vitest'
import { runRowActs, runRowMark, runRowMenu } from '@/web/woke/campaign/run-row-menu'
import { stopwatchButtons } from '@/web/stopwatch/stopwatch-tips'

const labels = (items: ReturnType<typeof runRowMenu>) => items.map(i => 'label' in i ? i.label : '-')

describe('Past runs row marks (pick t5)', () => {
  it('seals the PB, flags the raced run, PB wins when you race the PB', () => {
    expect(runRowMark(1, 1, 2)).toBe('pb')
    expect(runRowMark(2, 1, 2)).toBe('racing')
    expect(runRowMark(1, 1, 1)).toBe('pb')
    expect(runRowMark(3, 1, 2)).toBe(null)
    expect(runRowMark(3, null, null)).toBe(null)
  })
})

describe('Past runs row menu (pick t5)', () => {
  const on = { open: vi.fn(), race: vi.fn(), remove: vi.fn() }

  it('PoE 1 (timelines): open, race, remove; remove is always there', () => {
    const items = runRowMenu({ timeline: true, complete: true, racing: false }, on)
    expect(labels(items)).toEqual(['Open its timeline', 'Race this run', 'Remove'])
    const remove = items[2]
    expect('danger' in remove && remove.danger).toBe(true)
    if ('action' in remove) remove.action()
    expect(on.remove).toHaveBeenCalledOnce()
  })

  it('PoE 2 run being raced or abandoned: no Race line', () => {
    expect(labels(runRowMenu({ timeline: true, complete: true, racing: true }, on))).toEqual(['Open its timeline', 'Remove'])
    expect(labels(runRowMenu({ timeline: true, complete: false, racing: false }, on))).toEqual(['Open its timeline', 'Remove'])
  })

  it('a game without timelines: race and remove', () => {
    expect(labels(runRowMenu({ timeline: false, complete: true, racing: false }, on))).toEqual(['Race this run', 'Remove'])
  })

  it('names the row gestures for the themed tip', () => {
    expect(runRowActs({ timeline: true, complete: true, racing: false })).toBe('click:Timeline|right:More')
    expect(runRowActs({ timeline: false, complete: true, racing: false })).toBe('click:Race it|right:More')
    expect(runRowActs({ timeline: false, complete: false, racing: false })).toBe('right:More')
  })
})

describe('Stopwatch buttons (picks t2, t3)', () => {
  it("shows the player's own keys in the tips, none when unset", () => {
    const b = stopwatchButtons(true, 'F5', 'Shift + F5')
    expect(b.toggle).toMatchObject({ title: 'Pause', icon: 'fas fa-pause', keys: 'F5', acts: 'click:Pause|right:Reset' })
    expect(b.reset).toMatchObject({ title: 'Reset', keys: 'Shift + F5', acts: 'click:Reset' })
    const idle = stopwatchButtons(false, null, '')
    expect(idle.toggle).toMatchObject({ title: 'Start', icon: 'fas fa-play', keys: undefined })
    expect(idle.reset.keys).toBeUndefined()
  })
})
