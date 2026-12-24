// When a scan looks at the screen and what it sends on (map-scan.ts), and the
// reader loading ahead when a scan tool is opened. PoE 1's essence scan reads
// by the mouse, PoE 2's Expedition Solver the whole window.
import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'

const h = vi.hoisted(() => ({ live: 0, made: 0, broken: false, hooks: new Map<string, Set<(e: unknown) => void>>() }))
vi.mock('../../main/src/vision/link-main', () => ({
  OcrWorker: {
    create: async () => {
      h.live++
      h.made++
      return { ocrLines: async (l: unknown[]) => { if (h.broken) throw new Error('no reader'); return l.map(String) }, terminate: async () => { h.live-- } }
    }
  }
}))
vi.mock('../../main/src/woke/ocr-dir', () => ({
  ocrDir: () => '', USER_OCR_DIR: () => '', OCR_GUIDE_URL: '', missingOcrFiles: () => [], ensureOcrFiles: async () => {}, lastOcrDownloadError: () => null, ocrDownloading: () => false
}))
vi.mock('../../main/native/uiohook', () => ({
  uIOhook: {
    on: (name: string, f: (e: unknown) => void) => { h.hooks.set(name, (h.hooks.get(name) ?? new Set()).add(f)) },
    removeListener: (name: string, f: (e: unknown) => void) => { h.hooks.get(name)?.delete(f) }
  },
  UiohookKey: { Escape: 1 }
}))

let game: typeof import('../fake-host/game').game
const platform = Object.getOwnPropertyDescriptor(process, 'platform')!
beforeEach(async () => {
  vi.resetModules()
  vi.useFakeTimers()
  Object.assign(h, { live: 0, made: 0, broken: false, hooks: new Map() })
  // The copy the scan gets: modules are fresh for each test.
  game = (await import('../fake-host/game')).game
  game.cursor = { x: 50, y: 50 }
  Object.defineProperty(process, 'platform', { value: 'win32' })
})
afterEach(() => { vi.useRealTimers(); Object.defineProperty(process, 'platform', platform) })

interface Shown { sig: string | null, text?: string }

// screen(): what's there at each look. Gives when it looked (ms since the
// start) and what the overlay was sent.
async function scan (kind: 'ESSENCE_SCAN' | 'RUNESHAPE_SCAN', screen: () => Shown) {
  const m = await import('../../main/src/woke/map-scan')
  const looks: number[] = []
  const sent: string[] = []
  const started = Date.now()
  const server = {
    sendEventTo: (_: string, e: { payload: { data: { type: string, message?: string, reading?: { lines: string[] } } } }) => {
      const d = e.payload.data
      if (d.type === 'state') { if (d.message) sent.push(d.message) } else sent.push(d.reading ? d.reading.lines.join() : d.type)
    }
  }
  const win = { isActive: true, bounds: { x: 0, y: 0, width: 200, height: 200 }, screenshot: () => { looks.push(Date.now() - started); return new Uint8Array(200 * 200 * 4) } }
  const s = new m.ScreenScanner(server as never, { write: () => {} } as never, win as never, {
    ...m[kind],
    // As the vision worker answers.
    read: async (_w, _i, o) => {
      const { sig, text } = screen()
      const read = sig != null && (o.instant === true || sig === o.stableSig) && sig !== o.lastReadSig
      return { sig, elapsed: 0, ...read ? { lineImages: [text ?? sig] as never } : {} }
    }
  })
  await s.start()
  const wait = async (ms: number) => { await vi.advanceTimersByTimeAsync(ms) }
  return { s, looks, sent, wait }
}

describe('looks', () => {
  it('something new is looked at again after 120 ms, and then at the usual pace', async () => {
    let shown: Shown = { sig: null }
    const { s, looks, sent, wait } = await scan('RUNESHAPE_SCAN', () => shown)
    await wait(100)
    shown = { sig: 'panel' }
    await wait(1500)
    expect(looks.slice(0, 5)).toEqual([0, 400, 520, 920, 1320])
    expect(sent).toEqual(['panel'])
    s.stop()
  })

  it('something that never holds still is not looked at twice as often', async () => {
    let n = 0
    const { s, looks, wait } = await scan('RUNESHAPE_SCAN', () => ({ sig: `moving ${n++}` }))
    await wait(4000)
    // One quick look when it showed up, then the usual pace.
    expect(looks.length).toBeLessThanOrEqual(12)
    s.stop()
  })

  it('with nothing there, it looks no more often than before', async () => {
    const { s, looks, wait } = await scan('RUNESHAPE_SCAN', () => ({ sig: null }))
    await wait(4000)
    expect(looks.length).toBe(11)
    s.stop()
  })

  it('the essence scan takes no pictures while the mouse moves or rests on nothing', async () => {
    const { s, looks, wait } = await scan('ESSENCE_SCAN', () => ({ sig: null }))
    await wait(2000)
    expect(looks.length).toBe(1)
    for (let i = 0; i < 100; i++) { game.cursor = { x: 50 + i, y: 50 }; await wait(20) }
    expect(looks.length).toBe(1)
    await wait(260)
    expect(looks.length).toBe(2)
    s.stop()
  })
})

describe('a panel read as soon as it showed', () => {
  it('is read once more, and only a different answer is sent', async () => {
    const shown = { sig: 'panel', text: 'half faded in' }
    const { s, sent, wait } = await scan('RUNESHAPE_SCAN', () => shown)
    await wait(1)
    expect(sent).toEqual(['half faded in'])
    shown.text = 'all there'
    await wait(2000)
    expect(sent).toEqual(['half faded in', 'all there'])
    shown.text = 'not looked at any more'
    await wait(2000)
    expect(sent.length).toBe(2)
    s.stop()
  })

  it('the same answer is not sent again', async () => {
    const { s, sent, wait } = await scan('RUNESHAPE_SCAN', () => ({ sig: 'panel' }))
    await wait(3000)
    expect(sent).toEqual(['panel'])
    s.stop()
  })

  it('Esc right after it, with the panel still open: its marks come back', async () => {
    const { s, sent, wait } = await scan('RUNESHAPE_SCAN', () => ({ sig: 'panel' }))
    await wait(1)
    for (const f of h.hooks.get('keydown')!) f({ keycode: 1 })
    await wait(3000)
    expect(sent).toEqual(['panel', 'clear', 'panel'])
    s.stop()
  })
})

describe('a text reader that fails', () => {
  for (const kind of ['ESSENCE_SCAN', 'RUNESHAPE_SCAN'] as const) {
    it(`${kind}: the scan stops and says so`, async () => {
      h.broken = true
      const { s, sent, wait } = await scan(kind, () => ({ sig: 'c:panel' }))
      await wait(10_000)
      expect(s.isRunning).toBe(false)
      expect(sent).toEqual([expect.stringMatching(/^OCR failed: Error: no reader\. Check that the OCR files/)])
    })
  }
})

describe('the reader loading ahead (ocr-warm)', () => {
  it('loads once, and goes after ten minutes unused', async () => {
    const m = await import('../../main/src/woke/map-scan')
    expect(await m.warmOcr()).toEqual({ ok: true })
    await vi.advanceTimersByTimeAsync(5 * 60_000)
    expect(await m.warmOcr()).toEqual({ ok: true })
    await vi.advanceTimersByTimeAsync(9 * 60_000)
    expect([h.made, h.live]).toEqual([1, 1])
    await vi.advanceTimersByTimeAsync(2 * 60_000)
    expect(h.live).toBe(0)
  })

  it('opening the tool while a scan runs never takes its reader away', async () => {
    const { s, wait } = await scan('RUNESHAPE_SCAN', () => ({ sig: 'c:panel' }))
    const m = await import('../../main/src/woke/map-scan')
    await m.warmOcr()
    await wait(20 * 60_000)
    expect([s.isRunning, h.made, h.live]).toEqual([true, 1, 1])
    s.stop()
    await wait(11 * 60_000)
    expect(h.live).toBe(0)
  })

  it('does nothing off Windows', async () => {
    Object.defineProperty(process, 'platform', { value: 'linux' })
    const m = await import('../../main/src/woke/map-scan')
    expect(await m.warmOcr()).toEqual({ ok: false })
    expect(h.made).toBe(0)
  })
})
