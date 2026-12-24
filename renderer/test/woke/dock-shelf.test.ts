import { describe, it, expect } from 'vitest'
import { MAIN_KEY, countdownText, dropMessage, putMessage, secondsLeft, shelfAlignEnd, shelfLines, shelfSide, staysClosed } from '@/web/woke/dock/shelf'

// One shelf of messages beside the icon row (A), two lines then "+N more" (1),
// each counting down 30 s.
const T1 = 'HardStuckSkrub: Demon Grasp, Prismatic Ring · 14 ex'
const T2 = 'Lilyth_RF: Prismatic Ring · 3 ex'
const T3 = 'Xhelza: Demon Grasp · 9 ex'

describe('dock message shelf', () => {
  it('keeps one line per key, and a refreshed line keeps its place', () => {
    let l = putMessage([], 'a', T1, 1000, 30_000)
    l = putMessage(l, 'b', T2, 2000, 30_000)
    l = putMessage(l, 'a', T1, 5000, 30_000)
    expect(l.find(m => m.key === 'a')).toMatchObject({ at: 1000, until: 35_000 })
    l = putMessage(l, 'a', 'changed', 6000, 30_000)
    expect(l.find(m => m.key === 'a')).toMatchObject({ at: 6000, text: 'changed' })
    expect(dropMessage(l, 'a').map(m => m.key)).toEqual(['b'])
    expect(dropMessage(l)).toEqual([])
  })

  it('shows the two newest, then "+N more", across icons', () => {
    const trade = [putMessage([], 'a', T1, 1000, 30_000)[0], putMessage([], 'b', T2, 3000, 30_000)[0], putMessage([], 'c', T3, 4000, 30_000)[0]]
    const lab = [putMessage([], MAIN_KEY, 'Normal lab · layout ready', 2000, 30_000)[0]]
    const owners = [{ owner: 'trade', messages: trade }, { owner: 'lab', messages: lab }]
    const folded = shelfLines(owners, 5000, false)
    expect(folded.lines.map(l => l.msg.text)).toEqual([T3, T2])
    expect(folded.more).toBe(2)
    expect(shelfLines(owners, 5000, true).lines.map(l => l.owner)).toEqual(['trade', 'trade', 'lab', 'trade'])
    // Two fit without a fold.
    expect(shelfLines([{ owner: 'trade', messages: trade.slice(0, 2) }], 5000, false)).toMatchObject({ more: 0 })
  })

  it('puts the last one on top of those put up together', () => {
    let m = putMessage([], 'a', T1, 1000, 30_000)
    m = putMessage(m, 'b', T2, 1000, 30_000)
    m = putMessage(m, 'c', T3, 1000, 30_000)
    expect(shelfLines([{ owner: 'trade', messages: m }], 1000, false)).toMatchObject({ lines: [{ msg: { text: T3 } }, { msg: { text: T2 } }], more: 1 })
  })

  it('drops lines whose time ran out, and counts down the rest', () => {
    const m = putMessage([], 'a', T1, 0, 30_000)[0]
    expect(secondsLeft(m, 0)).toBe(30)
    expect(secondsLeft(m, 20_500)).toBe(10)
    expect(shelfLines([{ owner: 1, messages: [m] }], 30_000, false).lines).toEqual([])
    const kept = putMessage([], 'a', T1, 0, Infinity)[0]
    expect(secondsLeft(kept, 1e12)).toBeNull()
    expect(shelfLines([{ owner: 1, messages: [kept] }], 1e12, false).lines).toHaveLength(1)
  })

  it('sits under the row, above it in the bottom half, beside a row on its side', () => {
    expect(shelfSide({ x: 35, y: 1.2, vertical: false })).toBe('below')
    expect(shelfSide({ x: 35, y: 88, vertical: false })).toBe('above')
    expect(shelfSide({ x: 2, y: 30, vertical: true })).toBe('right')
    expect(shelfSide({ x: 95, y: 30, vertical: true })).toBe('left')
  })

  it('keeps a refreshed line\'s full time, so the bar never refills while seconds fall', () => {
    let l = putMessage([], 'offer1', T1, 0, 30_000)
    l = putMessage(l, 'offer1', T1, 20_000, 10_000)
    expect(l[0]).toMatchObject({ ms: 30_000, until: 30_000 })
  })

  it('writes the countdown short, and leaves out very long ones', () => {
    const at = (ms: number) => putMessage([], 'a', T1, 0, ms)[0]
    expect(countdownText(at(30_000), 2_000)).toBe('28s')
    expect(countdownText(at(300_000), 1_000)).toBe('4:59')
    expect(countdownText(at(2 * 3_600_000), 0)).toBeNull()
  })

  it('keeps a closed offer down, but a tool\'s main line comes back', () => {
    const closed = [{ key: 'offer1', text: T1 }, { key: MAIN_KEY, text: 'Strict' }]
    expect(staysClosed(closed, 'offer1', T1)).toBe(true)
    expect(staysClosed(closed, 'offer1', 'changed')).toBe(false)
    expect(staysClosed(closed, MAIN_KEY, 'Strict')).toBe(false)
  })

  it('lines up with the right end of a row far right, so it stays on screen', () => {
    expect(shelfAlignEnd({ x: 35, vertical: false })).toBe(false)
    expect(shelfAlignEnd({ x: 80, vertical: false })).toBe(true)
    expect(shelfAlignEnd({ x: 80, vertical: true })).toBe(false)
  })
})
