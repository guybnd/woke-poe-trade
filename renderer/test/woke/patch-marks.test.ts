// Chart patch marks: the seed list of patches merged with the versions
// Client.txt showed (real lines from both games, testing/fixtures/client-logs).
import { beforeEach, describe, expect, it } from 'vitest'
import { fixture } from '../helpers/game-data'
import { addSeen, clientVersion, noteVersionLine, readSeen } from '@/web/woke/shared/game-version'
import { listRev, marksIn, mergePatchMarks, patchMarks, pickList, readLivePatches, readPatchFile, seedList } from '@/web/woke/shared/patch-marks'
import { SHARED } from '@/assets/bump-data-version.mjs'
import SHIPPED from '../../public/data/league/patches.json'
import { chartGeometry, pathPoints, placeLabels, timeX } from '@/web/woke/price-insight/history'
import { sparkCoords, sparkMarks } from '@/web/woke/ui/spark-geo'
import { graphTimes, rowRange, rowRangeTimes } from '@/web/woke/market/ranges'
import { pastOf } from '@/web/woke/market/past'
import { lineTime as logLineTime } from '@/web/woke/campaign/log-tail'

const lines = (name: string) => fixture(`client-logs/${name}`).split('\n').filter(l => l.trim() && !l.startsWith('#'))
const real = lines('version-lines.txt')
// The fixture's first four lines are from PoE 1's Client.txt, the rest PoE 2's.
const fromLog = (i: number) => i < 4 ? 'poe1' as const : 'poe2' as const
const realOf = (game: 'poe1' | 'poe2') => real.filter((_, i) => fromLog(i) === game)
const at = (iso: string) => Date.parse(iso)

// A plain in-memory localStorage for the "seen" record.
beforeEach(() => {
  const store = new Map<string, string>()
  ;(globalThis as any).localStorage = {
    getItem: (k: string) => store.get(k) ?? null,
    setItem: (k: string, v: string) => { store.set(k, String(v)) },
    removeItem: (k: string) => { store.delete(k) }
  }
})

describe('Client.txt version lines', () => {
  it('reads PoE 1 versions', () => {
    expect(realOf('poe1').map(l => clientVersion(l, 'poe1'))).toEqual(['3.30.0b', '3.30.0c', '3.30.0d', '3.30.0e'])
  })

  it('reads PoE 2 versions, turning its old 4.x tags into 0.x', () => {
    expect(realOf('poe2').map(l => clientVersion(l, 'poe2'))).toEqual(['0.5.4f', '0.5.5', '0.5.5b', '0.5.5h'])
    const first = lines('poe2-lines.txt').map(l => clientVersion(l, 'poe2')).find(Boolean)
    expect(first).toBe('0.1.0')
  })

  it('takes the game from the log read, not the tag: PoE 2 1.0 may be tagged "release" like PoE 1', () => {
    const line = '2026/12/11 21:05:00 1 a1e2d5d9 [INFO Client 1] [HTTP2] User agent: PoE release/tags/1.0.0 Windows x64'
    expect(clientVersion(line, 'poe2')).toBe('1.0.0')
    noteVersionLine(line, at('2026-12-11T10:05:00Z'), 'poe2')
    expect(readSeen('poe2').map(s => s.v)).toEqual(['1.0.0'])
    expect(readSeen('poe1')).toEqual([])
    // 4.x is only PoE 2's old numbering: in PoE 1 a 4.0 stays 4.0.
    expect(clientVersion('2027/06/01 10:00:00 1 a [INFO Client 1] [HTTP2] User agent: PoE release/tags/4.0.0 Windows x64', 'poe1')).toBe('4.0.0')
  })

  it("never takes the other game's version: a PoE 1 3.x line read for PoE 2 is no PoE 2 patch (Guy, Dec 3)", () => {
    const poe1Line = '2026/11/30 10:00:00 1 a [INFO Client 1] [HTTP2] User agent: PoE release/tags/3.30.9 Windows x64'
    expect(clientVersion(poe1Line, 'poe2')).toBeNull()
    expect(clientVersion(poe1Line, 'poe1')).toBe('3.30.9')
    noteVersionLine(poe1Line, at('2026-11-30T00:00:00Z'), 'poe2')
    expect(readSeen('poe2')).toEqual([])
    // Saved before this rule: a PoE 1 version under PoE 2 is dropped on read.
    localStorage.setItem('woke.seenVersions', JSON.stringify({ poe2: [{ v: '3.30.9', at: 1 }, { v: '0.5.9', at: 2 }] }))
    expect(readSeen('poe2').map(s => s.v)).toEqual(['0.5.9'])
  })

  it("never takes PoE 2's poe2_production lines for PoE 1, and drops ones saved before (review, Dec 3)", () => {
    const poe2Line = '2026/09/11 13:18:26 1 a [INFO Client 1] [HTTP2] User agent: PoE poe2_production/tags/4.5.5b Windows x64'
    expect(clientVersion(poe2Line, 'poe1')).toBeNull()
    expect(clientVersion(poe2Line, 'poe2')).toBe('0.5.5b')
    noteVersionLine(poe2Line, at('2026-09-11T00:00:00Z'), 'poe1')
    expect(readSeen('poe1')).toEqual([])
    localStorage.setItem('woke.seenVersions', JSON.stringify({ poe1: [{ v: '4.5.5b', at: 1 }, { v: '3.30.0e', at: 2 }, { v: '4.0.0', at: 3 }] }))
    expect(readSeen('poe1').map(s => s.v)).toEqual(['3.30.0e', '4.0.0'])
  })

  it('ignores every other line', () => {
    for (const l of lines('mapping-session.txt')) expect(clientVersion(l, 'poe1')).toBeNull()
  })

  it('keeps the first time each version was seen, per game', () => {
    real.forEach((l, i) => noteVersionLine(l, logLineTime(l)!, fromLog(i)))
    // Seen again later: the first time stays.
    noteVersionLine(real[3], logLineTime(real[3])! + 86400e3, 'poe1')
    expect(readSeen('poe1').map(s => s.v)).toEqual(['3.30.0b', '3.30.0c', '3.30.0d', '3.30.0e'])
    expect(readSeen('poe1')[3].at).toBe(logLineTime(real[3]))
    expect(readSeen('poe2').map(s => s.v)).toEqual(['0.5.4f', '0.5.5', '0.5.5b', '0.5.5h'])
    expect(addSeen([{ v: '3.30.0e', at: 5 }], '3.30.0e', 9)).toBeNull()
    expect(addSeen([{ v: '3.30.0e', at: 5 }], '3.30.0e', 2)).toEqual([{ v: '3.30.0e', at: 2 }])
  })

  it('a full list ignores a version older than all it keeps: nothing is written', () => {
    const full = Array.from({ length: 40 }, (_, i) => ({ v: `3.30.${i}`, at: 1000 + i }))
    expect(addSeen(full, '3.29.0', 10)).toBeNull()
    // A newer one still goes in, the oldest out.
    const next = addSeen(full, '3.31.0', 5000)!
    expect(next).toHaveLength(40)
    expect(next[0].v).toBe('3.30.1')
    expect(next[39].v).toBe('3.31.0')
  })
})

describe('seed list', () => {
  it.each(['poe1', 'poe2'] as const)('%s: versions in time order, real times', (game) => {
    const seed = seedList(game)
    expect(seed.length).toBeGreaterThan(5)
    const times = seed.map(p => Date.parse(p.at))
    expect(times.every(Number.isFinite)).toBe(true)
    expect([...times].sort((a, b) => a - b)).toEqual(times)
    expect(new Set(seed.map(p => p.v)).size).toBe(seed.length)
  })

  // Each patch is out before this PC first started the game on it.
  it.each(['poe1', 'poe2'] as const)('%s: every listed patch is before Client.txt first saw it', (game) => {
    const seed = new Map(seedList(game).map(p => [p.v, Date.parse(p.at)]))
    let checked = 0
    for (const l of realOf(game)) {
      const v = clientVersion(l, game)!
      if (!seed.has(v)) continue
      expect(seed.get(v)!).toBeLessThan(logLineTime(l)!)
      checked++
    }
    expect(checked).toBeGreaterThan(2)
  })
})

describe('mergePatchMarks', () => {
  const seed = [
    { v: '3.30.0d', at: '2026-11-19T19:32:37Z' },
    { v: '3.30.0e', at: '2026-11-29T21:27:23Z' }
  ]

  it('PoE 1: a listed version keeps its patch time; one only Client.txt knows is "seen"', () => {
    const marks = mergePatchMarks(seed, [
      { v: '3.30.0e', at: at('2026-11-30T15:40:10Z') },
      { v: '3.30.0f', at: at('2026-12-02T09:00:00Z') }
    ])
    expect(marks.map(m => [m.label, m.seen])).toEqual([['3.30.0d', false], ['3.30.0e', false], ['seen 3.30.0f', true]])
    expect(marks[1].at).toBe(at('2026-11-29T21:27:23Z'))
    expect(marks[1].title).toMatch(/^3\.30\.0e Patch Notes · /)
    expect(marks[2].title).toMatch(/^Patch 3\.30\.0f, seen /)
  })

  it('PoE 2: the real log versions merge with the shipped list', () => {
    real.forEach((l, i) => noteVersionLine(l, logLineTime(l)!, fromLog(i)))
    noteVersionLine('2026/12/12 10:00:00 1 a [INFO Client 1] [HTTP2] User agent: PoE poe2_production/tags/1.0.0 Windows x64', at('2026-12-12T00:00:00Z'), 'poe2')
    const marks = mergePatchMarks(seedList('poe2'), readSeen('poe2'))
    // Every version the log showed is listed, so only 1.0.0 is "seen".
    expect(marks.filter(m => m.seen).map(m => m.label)).toEqual(['seen 1.0.0'])
    expect(marks.find(m => m.label === '0.5.5h')?.at).toBe(at('2026-11-17T21:23:33Z'))
    // Hover: the patch notes thread's title and the day.
    expect(marks.find(m => m.label === '0.5.5h')?.title).toMatch(/^0\.5\.5h Patch Notes · /)
    // A PoE 2 version never leaks into PoE 1's marks.
    expect(mergePatchMarks(seedList('poe1'), readSeen('poe1')).some(m => m.label.includes('1.0.0'))).toBe(false)
  })

  it('a seen time before the list starts still shows, in time order', () => {
    const marks = mergePatchMarks(seed, [{ v: '3.29.0b', at: at('2026-07-26T22:46:36Z') }])
    expect(marks.map(m => m.label)).toEqual(['seen 3.29.0b', '3.30.0d', '3.30.0e'])
  })
})

describe('marks in a chart range', () => {
  const marks = mergePatchMarks(seedList('poe1'), [])

  it('only those inside the range', () => {
    const week = marksIn(marks, at('2026-11-26T00:00:00Z'), at('2026-12-03T00:00:00Z'))
    expect(week.map(m => m.label)).toEqual(['3.30.0e'])
    expect(marksIn(marks, at('2026-12-01T00:00:00Z'), at('2026-12-03T00:00:00Z'))).toEqual([])
    expect(marksIn(marks, 10, 5)).toEqual([])
    expect(patchMarks('poe2', at('2026-11-10T00:00:00Z'), at('2026-12-03T00:00:00Z')).map(m => m.label)).toEqual(['0.5.5h'])
  })

  it('price history chart: the mark sits between the edges at its time', () => {
    const pts = [{ ts: at('2026-11-26T00:00:00Z'), chaos: 10 }, { ts: at('2026-12-03T00:00:00Z'), chaos: 12 }]
    const geo = chartGeometry(pts, 400, 88)!
    const x = timeX(geo, at('2026-11-29T21:27:23Z'))!
    expect(x).toBeGreaterThan(geo.plot.left)
    expect(x).toBeLessThan(geo.plot.right)
    expect(timeX(geo, at('2026-11-20T00:00:00Z'))).toBeNull()
  })
})

describe('small price lines (Market): marks by time, even with gaps', () => {
  const day = (d: string) => at(`2026-${d}T12:00:00Z`)
  const mark = { at: at('2026-11-29T21:27:23Z'), label: '3.30.0e' }

  it('Watchlist days Nov 15, 16, Dec 1, 2: 3.30.0e lands between Nov 16 and Dec 1, not between Dec 1 and Dec 2', () => {
    const times = [day('11-15'), day('11-16'), day('12-01'), day('12-02')]
    const values = [10, 11, 12, 13]
    const pts = sparkCoords(values, times, 64, 18)
    const [m] = sparkMarks(values, times, [mark], 64)
    expect(m.x).toBeGreaterThan(pts[1][0])
    expect(m.x).toBeLessThan(pts[2][0])
    // The points sit by time too: the long gap is a long segment.
    expect(pts[2][0] - pts[1][0]).toBeGreaterThan(5 * (pts[1][0] - pts[0][0]))
  })

  it('no mark before the first real value or without times', () => {
    const values = [10, 11]
    expect(sparkMarks(values, [day('12-01'), day('12-02')], [mark], 64)).toEqual([])
    expect(sparkMarks(values, null, [{ at: day('12-01') + 1 }], 64)).toEqual([])
    expect(sparkMarks(values, [day('12-02')], [mark], 64)).toEqual([])
  })

  it('poe.ninja 7 days with a missing day keeps each value at its own day', () => {
    const now = day('12-03')
    const graph = [0, null, 5, null, null, 8, 10]
    const trend = pastOf(100, { graph }).days.map(d => d.chaos)
    const times = graphTimes(graph, 7, now)
    expect(times).toHaveLength(trend.length)
    expect(times.map(t => Math.round((now - t) / 86400e3))).toEqual([6, 4, 1, 0])
    const row = { key: 'k', type: 'Currency', name: 'Divine Orb', variant: '', chaos: 100, trend, change: 10, dayChange: 2, gaps: 0, graph }
    expect(rowRangeTimes(row, '7d', null, now)).toEqual(times)
    // 3 days from poe.ninja: the last 4 days, missing ones left out like ninjaRange.
    expect(rowRangeTimes(row, '3d', null, now)!.map(t => Math.round((now - t) / 86400e3))).toEqual([1, 0])
    expect(rowRange(row, '3d', null).trend).toHaveLength(2)
  })

  it('saved snapshots: a missed snapshot is left out, today last', () => {
    const now = at('2026-12-03T12:00:00Z')
    const snapTimes = [now - 3 * 3600e3, now - 2 * 3600e3, now - 3600e3]
    const row = { key: 'k', type: 'Currency', name: 'Divine Orb', variant: '', chaos: 100, trend: [], change: null, dayChange: null, gaps: 0 }
    const saved = { times: snapTimes, rows: { k: [90, null, 95] } }
    expect(rowRange(row, '3h', saved.rows).trend).toEqual([90, 95, 100])
    expect(rowRangeTimes(row, '3h', saved, now)).toEqual([snapTimes[0], snapTimes[2], now])
  })
})

describe('Price history labels', () => {
  it('a label that would overlap the last one is left to the hover; near the right edge it goes left of its line', () => {
    const placed = placeLabels([
      { x: 100, label: '3.30.0c' },
      { x: 120, label: '3.30.0d' },
      { x: 300, label: '3.30.0e' },
      { x: 390, label: 'seen 3.30.9' }
    ], 34, 394)
    expect(placed.map(m => [m.label, m.showLabel, m.flip])).toEqual([
      ['3.30.0c', true, false],
      ['3.30.0d', false, false],
      ['3.30.0e', true, false],
      // Flipped left it would span 321..387, over 3.30.0e's 303..345: hover only.
      ['seen 3.30.9', false, true]
    ])
    // Far enough apart, a flipped label shows.
    expect(placeLabels([{ x: 200, label: '3.30.0e' }, { x: 390, label: 'seen 3.30.9' }], 34, 394).map(m => m.showLabel)).toEqual([true, true])
  })
  // How far a label's box (from placeLabels' baseline) is from a polyline.
  type Pts = Array<[number, number]>
  const boxOf = (m: { x: number, y: number, flip: boolean, label: string }, charPx = 6, h = 13) => {
    const w = m.label.length * charPx
    const x1 = m.flip ? m.x - 3 - w : m.x + 3
    const y1 = m.y - h * 0.78
    return { x1, x2: x1 + w, y1, y2: y1 + h }
  }
  const gapTo = (b: { x1: number, x2: number, y1: number, y2: number }, line: Pts) => {
    let best = Infinity
    for (let i = 1; i < line.length; i++) {
      const [ax, ay] = line[i - 1]
      const [bx, by] = line[i]
      for (let s = 0; s <= 200; s++) {
        const x = ax + (bx - ax) * s / 200
        const y = ay + (by - ay) * s / 200
        best = Math.min(best, Math.hypot(Math.max(b.x1 - x, 0, x - b.x2), Math.max(b.y1 - y, 0, y - b.y2)))
      }
    }
    return best
  }
  // The Doctor's League chart: its price peaks right at a patch (3.30.0c).
  // The label used to sit on the line's top; now it goes along the bottom edge.
  const peak = (game: 'poe1' | 'poe2', v: string) => {
    const mark = mergePatchMarks(seedList(game), []).find(m => m.label === v)!
    // The chart starts four days before the patch: the patch day is its top.
    const t0 = mark.at - 4 * 86400_000 + 3600e3
    const prices = [40, 48, 70, 125, 130, 128, 90, 60, 55]
    const g = chartGeometry(prices.map((chaos, i) => ({ ts: t0 + i * 86400_000, chaos })), 400, 88, 40, 16)!
    const x = timeX(g, mark.at)!
    return { g, x, price: pathPoints(g.path), label: mark.label }
  }
  for (const [game, v] of [['poe1', '3.30.0c'], ['poe2', '0.5.5c']] as const) {
    it(`${game}: a label over a price peak moves to the bottom edge, clear of the line`, () => {
      const p = peak(game, v)
      // Without the line it would be at the top (where the peak is).
      const [old] = placeLabels([{ x: p.x, label: p.label }], p.g.plot.left, p.g.plot.right)
      expect(gapTo(boxOf({ ...old, y: p.g.plot.top + 13 * 0.78 }), p.price)).toBe(0)
      const [m] = placeLabels([{ x: p.x, label: p.label }], p.g.plot.left, p.g.plot.right, 4, { top: p.g.plot.top, bottom: p.g.plot.bottom, price: p.price })
      expect(m.showLabel).toBe(true)
      const b = boxOf(m)
      expect(b.y2).toBeCloseTo(p.g.plot.bottom, 5)
      expect(gapTo(b, p.price)).toBeGreaterThanOrEqual(3)
    })
  }
  it('League range: price line low, last league high, the label sits between them', () => {
    // The common League chart: this league's line flat near the bottom, last league's near the top.
    const price: Pts = [[40, 62], [394, 62]]
    const last: Pts = [[40, 12], [394, 12]]
    const room = { top: 6, bottom: 72, price, soft: [last] }
    const placed = placeLabels([{ x: 100, label: '3.30.0c' }, { x: 200, label: '3.30.0d' }, { x: 300, label: 'seen 3.30.9' }], 40, 394, 4, room)
    expect(placed.map(m => m.showLabel)).toEqual([true, true, true])
    for (const m of placed) {
      const b = boxOf(m)
      expect(gapTo(b, price)).toBeGreaterThanOrEqual(3)
      expect(gapTo(b, last)).toBeGreaterThanOrEqual(3)
      // Centred in the band between the two lines.
      expect((b.y1 + b.y2) / 2).toBeCloseTo(37, 0)
    }
  })
  it("no room clear of both lines: last league's line gives way, the price line never does", () => {
    // Last league's line swings top to bottom across the label; the price line sits low.
    const last: Pts = [[40, 6], [120, 72], [200, 6], [280, 72], [394, 6]]
    const price: Pts = [[40, 66], [394, 66]]
    const [m] = placeLabels([{ x: 150, label: '3.30.0c' }], 40, 394, 4, { top: 6, bottom: 72, price, soft: [last] })
    expect(m.showLabel).toBe(true)
    expect(gapTo(boxOf(m), price)).toBeGreaterThanOrEqual(3)
    // A price line through every spot: hover only.
    const zigzag: Pts = Array.from({ length: 72 }, (_, i) => [40 + i * 5, i % 2 ? 72 : 6])
    expect(placeLabels([{ x: 200, label: '3.30.0c' }], 40, 394, 4, { top: 6, bottom: 72, price: zigzag })[0].showLabel).toBe(false)
  })
  it('a price line with a dip at the mark: the label sits in the dip at the top', () => {
    const price: Pts = [[40, 10], [150, 10], [155, 66], [260, 66], [265, 10], [394, 10]]
    const [m] = placeLabels([{ x: 160, label: '3.30.0c' }], 40, 394, 4, { top: 6, bottom: 72, price })
    expect(m.showLabel).toBe(true)
    expect(boxOf(m).y1).toBe(6)
    expect(gapTo(boxOf(m), price)).toBeGreaterThanOrEqual(3)
  })
  it('a narrow dip at the mark: the label goes below the line rather than on it', () => {
    const price: Pts = [[40, 10], [155, 10], [160, 40], [165, 10], [394, 10]]
    const [m] = placeLabels([{ x: 160, label: '3.30.0c' }], 40, 394, 4, { top: 6, bottom: 72, price })
    expect(m.showLabel).toBe(true)
    expect(gapTo(boxOf(m), price)).toBeGreaterThanOrEqual(3)
  })
  it('sized by the measured text: at Text size 130% the box is taller and wider', () => {
    const price: Pts = [[40, 10], [394, 10]]
    const size = { charPx: 6 * 1.3, height: 13 * 1.3 }
    const [m] = placeLabels([{ x: 100, label: '3.30.0c' }], 40, 394, 4, { top: 6, bottom: 72, price, ...size })
    const b = boxOf(m, size.charPx, size.height)
    expect(b.y2).toBeCloseTo(72, 5)
    expect(b.x2 - b.x1).toBeCloseTo(7 * 6 * 1.3, 5)
    // Near the right edge the wider label flips left sooner.
    expect(placeLabels([{ x: 340, label: '3.30.0c' }], 40, 394, 4, { top: 6, bottom: 72, price, ...size })[0].flip).toBe(true)
    expect(placeLabels([{ x: 340, label: '3.30.0c' }], 40, 394, 4, { top: 6, bottom: 72, price })[0].flip).toBe(false)
  })
  it('pathPoints reads the chart path', () => {
    expect(pathPoints('M40.0,6.5 L120.2,30.0 L394.0,72.1')).toEqual([[40, 6.5], [120.2, 30], [394, 72.1]])
    expect(pathPoints('')).toEqual([])
  })
})

// The list from GitHub master: a patch added there shows on every chart
// within hours, with the shipped list as the fallback.
describe('patch list through the live data', () => {
  const hotfix1 = { v: '3.30.0f', at: '2026-12-04T01:15:00Z', title: '3.30.0f Patch Notes' }
  const hotfix2 = { v: '0.5.5i', at: '2026-12-04T02:00:00Z', title: '0.5.5i Patch Notes' }
  const NOW = Date.parse('2026-12-04T06:00:00Z')
  const shipped = () => ({ poe1: (SHIPPED as any).poe1, poe2: (SHIPPED as any).poe2 })
  // Back to the shipped list after each test.
  beforeEach(async () => { await readLivePatches(async () => SHIPPED) })

  it('is one of the shared files the live data downloads, and every shipped entry is usable', () => {
    expect(SHARED).toContain('league/patches.json')
    const file = readPatchFile(SHIPPED)!
    expect(file.poe1).toHaveLength((SHIPPED as any).poe1.length)
    expect(file.poe2).toHaveLength((SHIPPED as any).poe2.length)
  })

  it('a hotfix only the downloaded file has shows, each in its own game only', async () => {
    const before = listRev.value
    expect(await readLivePatches(async () => ({ ...shipped(), poe1: [...shipped().poe1, hotfix1], poe2: [...shipped().poe2, hotfix2] }))).toBe(true)
    expect(listRev.value).toBe(before + 1)
    expect(seedList('poe1').map(p => p.v)).toContain('3.30.0f')
    expect(seedList('poe2').map(p => p.v)).toContain('0.5.5i')
    expect(seedList('poe1').map(p => p.v)).not.toContain('0.5.5i')
    expect(seedList('poe2').map(p => p.v)).not.toContain('3.30.0f')
    const from = Date.parse('2026-12-01T00:00:00Z')
    expect(patchMarks('poe1', from, NOW, 0).map(m => m.label)).toEqual(['3.30.0f'])
    expect(patchMarks('poe2', from, NOW, 0).map(m => m.label)).toEqual(['0.5.5i'])
  })

  it("never puts one game's patch on the other's chart, even listed under the wrong game", () => {
    const file = readPatchFile({ poe1: [hotfix2, hotfix1], poe2: [hotfix1, hotfix2] })!
    expect(file.poe1!.map(p => p.v)).toEqual(['3.30.0f'])
    expect(file.poe2!.map(p => p.v)).toEqual(['0.5.5i'])
  })

  it('leaves out unusable entries one by one, and an unusable file whole', () => {
    const file = readPatchFile({ poe1: [hotfix1, { v: '3.30.0g' }, { v: '<b>', at: hotfix1.at }, { v: '3.30.0h', at: 'soon' }, 'x', null] })!
    expect(file.poe1!.map(p => p.v)).toEqual(['3.30.0f'])
    expect(readPatchFile('nope')).toBeNull()
    expect(readPatchFile({ about: 'only text' })).toBeNull()
  })

  it('takes only a UTC or offset ISO time: none without a zone (read as local time) or odd strings', () => {
    const times = ['2026-12-04T18:00:00Z', '2026-12-04T18:00Z', '2026-12-04T18:00:00.250Z', '2026-12-05T07:00:00+13:00',
      '2026-12-04T18:00:00', '2026-12-04', '3', 'Dec 4 2026 18:00 UTC', '2026-12-04 18:00:00Z']
    const file = readPatchFile({ poe1: times.map((at, i) => ({ v: `3.30.${i}`, at })) })!
    expect(file.poe1!.map(p => p.at)).toEqual(times.slice(0, 4))
  })

  it('keeps the shipped list when the file is unreadable or unusable', async () => {
    const list = seedList('poe1').map(p => p.v)
    await readLivePatches(async () => { throw new Error('offline') })
    expect(seedList('poe1').map(p => p.v)).toEqual(list)
    await readLivePatches(async () => ({}))
    expect(seedList('poe1').map(p => p.v)).toEqual(list)
    await readLivePatches(async () => ({ poe2: shipped().poe2 }))
    expect(seedList('poe1').map(p => p.v)).toEqual(list)
    await readLivePatches(async () => ({ ...shipped(), poe1: [{ v: '3.30.0f', at: 'soon' }] }))
    expect(seedList('poe1').map(p => p.v)).toEqual(list)
  })

  it('a download replaces its game\'s list: a fixed time wins, and an entry taken out goes', () => {
    const list = readPatchFile(SHIPPED)!.poe1!
    const fixed = { ...list[list.length - 1], at: '2026-11-29T22:00:00Z' }
    const picked = pickList(list, [...list.slice(1, -1), fixed])
    expect(picked).toHaveLength(list.length - 1)
    expect(picked.find(p => p.v === list[0].v)).toBeUndefined()
    expect(picked.find(p => p.v === fixed.v)!.at).toBe('2026-11-29T22:00:00Z')
    expect(pickList(list, undefined)).toBe(list)
    // Every entry for a game left out: the shipped list, not a chart without marks.
    expect(pickList(list, [])).toBe(list)
  })

  it('an older read finishing last never wins over the newer one', async () => {
    let finishOld!: (v: unknown) => void
    const old = readLivePatches(async () => await new Promise(resolve => { finishOld = resolve }))
    await readLivePatches(async () => ({ ...shipped(), poe1: [...shipped().poe1, hotfix1] }))
    finishOld(shipped())
    expect(await old).toBe(false)
    expect(seedList('poe1').map(p => p.v)).toContain('3.30.0f')
  })
})
