// Chart patch marks: the seed list of patches merged with the versions
// Client.txt showed (real lines from both games, testing/fixtures/client-logs).
import { beforeEach, describe, expect, it } from 'vitest'
import { fixture } from '../helpers/game-data'
import { addSeen, clientVersion, noteVersionLine, readSeen } from '@/web/woke/shared/game-version'
import { marksIn, mergePatchMarks, patchMarks, seedList } from '@/web/woke/shared/patch-marks'
import { chartGeometry, timeX } from '@/web/woke/price-insight/history'
import { lineTime as logLineTime } from '@/web/woke/campaign/log-tail'

const lines = (name: string) => fixture(`client-logs/${name}`).split('\n').filter(l => l.trim() && !l.startsWith('#'))
const real = lines('version-lines.txt')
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
    expect(real.map(clientVersion).filter(v => v?.game === 'poe1').map(v => v!.v))
      .toEqual(['3.30.0b', '3.30.0c', '3.30.0d', '3.30.0e'])
  })

  it('reads PoE 2 versions, turning its old 4.x tags into 0.x', () => {
    expect(real.map(clientVersion).filter(v => v?.game === 'poe2').map(v => v!.v))
      .toEqual(['0.5.4f', '0.5.5', '0.5.5b', '0.5.5h'])
    const first = lines('poe2-lines.txt').map(clientVersion).find(Boolean)
    expect(first).toEqual({ game: 'poe2', v: '0.1.0' })
  })

  it('ignores every other line', () => {
    for (const l of lines('mapping-session.txt')) expect(clientVersion(l)).toBeNull()
  })

  it('keeps the first time each version was seen, per game', () => {
    for (const l of real) noteVersionLine(l, logLineTime(l)!)
    // Seen again later: the first time stays.
    noteVersionLine(real[3], logLineTime(real[3])! + 86400e3)
    expect(readSeen('poe1').map(s => s.v)).toEqual(['3.30.0b', '3.30.0c', '3.30.0d', '3.30.0e'])
    expect(readSeen('poe1')[3].at).toBe(logLineTime(real[3]))
    expect(readSeen('poe2').map(s => s.v)).toEqual(['0.5.4f', '0.5.5', '0.5.5b', '0.5.5h'])
    expect(addSeen([{ v: '3.30.0e', at: 5 }], '3.30.0e', 9)).toBeNull()
    expect(addSeen([{ v: '3.30.0e', at: 5 }], '3.30.0e', 2)).toEqual([{ v: '3.30.0e', at: 2 }])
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
    for (const l of real) {
      const cv = clientVersion(l)!
      if (cv.game !== game || !seed.has(cv.v)) continue
      expect(seed.get(cv.v)!).toBeLessThan(logLineTime(l)!)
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
    for (const l of real) noteVersionLine(l, logLineTime(l)!)
    noteVersionLine('2026/12/12 10:00:00 1 a [INFO Client 1] [HTTP2] User agent: PoE poe2_production/tags/1.0.0 Windows x64', at('2026-12-12T00:00:00Z'))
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
