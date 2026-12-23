// The recorder: a run that ends while its saved timeline is still being read
// keeps the steps from the start-up catch-up.
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { readLogRange } from '../../../main/src/woke/game-log-range'
import { useLogReader } from '@/web/woke/campaign/log-parse'
import { newRun, POE1_TIMELINE } from '@/web/woke/campaign/run-timer'
import { poe2LogEvent } from '@/web/woke/poe2/client-log'
import { POE2_TIMELINE } from '@/web/woke/poe2/run-timer'

const files = new Map<string, unknown>()
let locked = false
const LOG = path.join(os.tmpdir(), `woke-timeline-${process.pid}.txt`)
vi.mock('@/web/woke/shared/host', () => ({
  hostRequest: async (op: string, args: { key: string, value?: unknown, from: number, to: number, sessions?: boolean }) => {
    await new Promise(resolve => setTimeout(resolve, 5))
    // As the app answers it (main/src/woke/index.ts).
    if (op === 'game-log-range') return await readLogRange(LOG, args.from, args.to, args.sessions === true)
    if (op === 'doc-get-strict' && locked) throw new Error('EBUSY')
    if (op === 'doc-get' || op === 'doc-get-strict') return files.get(args.key) ?? null
    if (op === 'doc-put') { files.set(args.key, JSON.parse(JSON.stringify(args.value))); return true }
    return true
  }
}))

const { timelineRecorder, rebuildFromLog } = await import('@/web/woke/campaign/run-timeline-store')
const { newTimeline, recordStep } = await import('@/web/woke/campaign/run-timeline')

beforeEach(() => { files.clear(); locked = false })

describe('timeline recorder', () => {
  it('saves both runs when one batch ends a run and starts the next', async () => {
    const old = newTimeline(1)
    recordStep(old, { kind: 'area', areaId: '1_1_1' }, 0, 1000)
    files.set('1', old)
    const rec = timelineRecorder()
    rec.record(1, { kind: 'area', areaId: '1_1_town' }, 60_000, 2000)
    rec.flush()
    rec.record(2, { kind: 'area', areaId: '1_1_1' }, 0, 3000)
    await new Promise(resolve => setTimeout(resolve, 50))
    const saved = files.get('1') as typeof old
    expect(saved.zones.map(z => z[0])).toEqual(['1_1_1', '1_1_town'])
    expect(rec.current(2)?.zones.map(z => z[0])).toEqual(['1_1_1'])
  })

  it("never starts a new timeline over one it can't read right now", async () => {
    vi.useFakeTimers()
    const old = newTimeline(1)
    recordStep(old, { kind: 'area', areaId: '1_1_1' }, 0, 1000)
    files.set('1', old)
    locked = true
    const rec = timelineRecorder()
    rec.record(1, { kind: 'area', areaId: '1_1_town' }, 60_000, 2000)
    await vi.advanceTimersByTimeAsync(10_000)
    expect((files.get('1') as typeof old).zones.map(z => z[0])).toEqual(['1_1_1'])
    locked = false
    await vi.advanceTimersByTimeAsync(40_000)
    expect((files.get('1') as typeof old).zones.map(z => z[0])).toEqual(['1_1_1', '1_1_town'])
    vi.useRealTimers()
  })
})

describe('a timeline rebuilt from Client.txt', () => {
  afterEach(() => { fs.rmSync(LOG, { force: true }); useLogReader(null) })

  const stamp = (t: string) => `2026/11/04 ${t} 300000000 2caa1679`
  const area = (t: string, id: string) => `${stamp(t)} [DEBUG Client 21088] Generating level 2 area "${id}" with seed 11`
  const info = (t: string, text: string) => `${stamp(t)} [INFO Client 21088] ${text}`
  // AFK for 5 min, then AFK again until the game closes at 18:22, back 8 min later.
  const log = (start: string, next: string) => [
    area('18:00:00', start),
    info('18:05:00', ': AFK mode is now ON. Autoreply "x"'),
    info('18:10:00', ': AFK mode is now OFF.'),
    info('18:20:00', ': AFK mode is now ON. Autoreply "x"'),
    info('18:22:00', '#Someone: hi'),
    '2026/11/04 18:30:00 ***** LOG FILE OPENING *****',
    area('18:40:00', next)
  ]
  const run = () => {
    const from = new Date('2026-11-04T18:00:00').getTime()
    return { ...newRun(from), endedAt: from + 60 * 60_000 }
  }
  const afk = [[300, 'a', 1], [600, 'a', 0], [1200, 'a', 1], [1320, 'a', 0]]

  it('keeps AFK and game starts (PoE 1)', async () => {
    fs.writeFileSync(LOG, log('1_1_1', '1_1_2').join('\r\n'))
    const tl = await rebuildFromLog(run(), POE1_TIMELINE)
    expect(tl!.ev.filter(e => e[1] === 'a')).toEqual(afk)
  })

  it('keeps AFK and game starts (PoE 2)', async () => {
    useLogReader(poe2LogEvent)
    fs.writeFileSync(LOG, log('G1_1', 'G1_2').join('\r\n'))
    const tl = await rebuildFromLog(run(), POE2_TIMELINE)
    expect(tl!.ev.filter(e => e[1] === 'a')).toEqual(afk)
  })
})
