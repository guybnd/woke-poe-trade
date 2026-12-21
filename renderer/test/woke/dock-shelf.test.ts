import { describe, it, expect } from 'vitest'
import { MAIN_KEY, dropMessage, putMessage, secondsLeft, shelfLines, shelfSide } from '@/web/woke/dock/shelf'

// Guy's picks, 21 Dec 2026: one shelf of messages beside the icon row (A), two
// lines then "+N more" (1), each counting down 30 s.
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
})
