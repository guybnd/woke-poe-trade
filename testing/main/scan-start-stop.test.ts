// A scan stopped while its OCR worker is still loading (map-scan.ts start()).
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'

const h = vi.hoisted(() => ({ up: [] as Array<() => void>, live: 0 }))
vi.mock('../../main/src/vision/link-main', () => ({
  OcrWorker: {
    create: async () => {
      await new Promise<void>(resolve => { h.up.push(resolve) })
      h.live++
      return { updateOptions: async () => {}, loadModel: async () => {}, terminate: async () => { h.live-- } }
    }
  }
}))
vi.mock('../../main/src/woke/ocr-dir', () => ({
  ocrDir: () => '', USER_OCR_DIR: () => '', OCR_GUIDE_URL: '', missingOcrFiles: () => [], ensureOcrFiles: async () => {}, lastOcrDownloadError: () => null, ocrDownloading: () => false
}))

// The real one is a Windows module, which the Linux checks can't load.
vi.mock('../../main/node_modules/uiohook-napi/dist/index.js', () => ({
  uIOhook: { on () {}, off () {}, removeListener () {} }, UiohookKey: {}
}))

const flush = async () => { await vi.advanceTimersByTimeAsync(1) }
const platform = Object.getOwnPropertyDescriptor(process, 'platform')!

async function setup (kind: 'MAP_SCAN' | 'ESSENCE_SCAN') {
  const m = await import('../../main/src/woke/map-scan')
  const states: Array<{ running: boolean, rolling: boolean }> = []
  const server = { sendEventTo: (_: string, e: any) => { if (e.payload.data.type === 'state') states.push(e.payload.data) } }
  const win = { isActive: true, bounds: { x: 0, y: 0, width: 0, height: 0 }, screenshot: () => new Uint8Array(0) }
  return { s: new m.ScreenScanner(server as any, { write () {} } as any, win as any, m[kind]), states }
}

beforeEach(() => {
  vi.resetModules()
  vi.useFakeTimers()
  h.up = []
  h.live = 0
  Object.defineProperty(process, 'platform', { value: 'win32' })
})
afterEach(() => { vi.useRealTimers(); Object.defineProperty(process, 'platform', platform) })

describe('a scan stopped while the OCR worker loads', () => {
  it('started, stopped, the worker is shut down after ten idle minutes', async () => {
    const { s } = await setup('ESSENCE_SCAN')
    const start = s.start()
    await flush()
    h.up.forEach(f => f())
    expect((await start).running).toBe(true)
    s.stop()
    await vi.advanceTimersByTimeAsync(11 * 60_000)
    expect(h.live).toBe(0)
  })

  it('stopped during the load: the worker is still shut down after ten idle minutes', async () => {
    const { s } = await setup('ESSENCE_SCAN')
    const start = s.start()
    await flush()
    s.stop()
    h.up.forEach(f => f())
    expect((await start).running).toBe(false)
    await vi.advanceTimersByTimeAsync(60 * 60_000)
    expect(h.live).toBe(0)
  })

  it('back in the hideout before the worker is up, the auto start stays off', async () => {
    const { s } = await setup('ESSENCE_SCAN')
    const start = s.autoStart()
    await flush()
    expect(s.autoStop().running).toBe(false)
    h.up.forEach(f => f())
    await start
    expect(s.isRunning).toBe(false)
  })

  it('map rolling: a stop during the load leaves rolling off', async () => {
    const { s, states } = await setup('MAP_SCAN')
    const roll = s.roll()
    await flush()
    s.stop()
    h.up.forEach(f => f())
    const res = await roll
    expect(s.isRunning).toBe(false)
    expect({ res, last: states.at(-1) && { running: states.at(-1)!.running, rolling: states.at(-1)!.rolling } }).toEqual({ res: { running: false, rolling: false }, last: undefined })
  })

  it('auto: a hotkey press in the wait is kept through the hideout', async () => {
    const { s } = await setup('ESSENCE_SCAN')
    const auto = s.autoStart()
    await flush()
    const hand = s.start()
    await flush()
    s.autoStop()
    h.up.forEach(f => f())
    await Promise.all([auto, hand])
    expect({ running: s.isRunning, auto: s.isAuto }).toEqual({ running: true, auto: false })
    s.stop()
  })
})
