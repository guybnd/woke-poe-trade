// Scan modes, main side: while one is on and the game is focused, it takes a
// screenshot a few times a second, asks the vision worker to read the text
// under the cursor, and sends new readings to the overlay. Text is re-read
// whenever it changes, so rerolling the same map gives a new reading.
// Used by map scan (map tooltips) and essence scan (essence monolith labels).
import fs from 'fs'
import os from 'os'
import path from 'path'
import type { ServerEvents } from '../server'
import type { Logger } from '../RemoteLogger'
import type { GameWindow } from '../windowing/GameWindow'
import { OcrWorker } from '../vision/link-main'
import type { ScanOptions, ScanResult, LineImage } from './map-scan-vision'
import { perfRecord } from './perf'
import { uIOhook } from '../../native/uiohook'
import { UiohookKey } from '../../native/uiohook'
import type { UiohookKeyboardEvent, UiohookMouseEvent } from '../../native/uiohook'
import { cursorInScreenPixels } from './unid-art'
import { ocrDir, USER_OCR_DIR, OCR_GUIDE_URL, missingOcrFiles, ensureOcrFiles, lastOcrDownloadError, ocrDownloading } from './ocr-dir'

// quickHide: how soon after Esc or a click it looks again (the panel's
// closing has to have drawn).
const QUICK_LOOK_MS = 120

// About one quad-tab cell, as a fraction of the game window height.
const LOCK_LEAVE = 0.024
// Stop after this long without the game focused, so it can't run forever.
const IDLE_STOP_MS = 30 * 60 * 1000
// A scan started by entering a map stops sooner once the game is left
// (closed, or tabbed out for long), so the OCR worker can shut down.
const AUTO_AWAY_STOP_MS = 10 * 60 * 1000
export interface OcrCheck {
  ok: boolean
  windows: boolean
  dir: string
  missing: string[]
  message: string | null
}

// The worker swallows load errors, so the files are checked up front instead.
export function checkOcr (): OcrCheck {
  const windows = process.platform === 'win32'
  const dir = ocrDir()
  const missing = missingOcrFiles(dir)
  let message: string | null = null
  if (!windows) {
    message = 'Scanning needs Windows (it uses the game screenshot API).'
  } else if (missing.length) {
    const failed = lastOcrDownloadError()
    message = ocrDownloading()
      ? 'Downloading the OCR files (about 3 MB). Try again in a moment.'
      : `OCR files missing: ${missing.join(', ')}. ` +
      (failed ? `Downloading them failed (${failed}). ` : '') +
      `Set them up by hand with the guide at ${OCR_GUIDE_URL} (unzip into ${USER_OCR_DIR()}), then restart the app.`
  }
  return { ok: !message, windows, dir, missing, message }
}

// checkOcr, after fetching the files if no folder has them all. Waits at most
// waitMs (default under the overlay's 30 s request timeout); a slower download
// carries on and the check says so.
export async function ensureOcr (waitMs = 20_000): Promise<OcrCheck> {
  const check = checkOcr()
  if (check.ok || !check.windows) return check
  await ensureOcrFiles(waitMs)
  return checkOcr()
}

export interface MapScanReading {
  lines: string[]
  // Cursor position as a fraction of the game window, for placing the badge.
  at: { x: number, y: number }
  sig: string
  ocrMs: number
  // Read from the locked box in rolling mode.
  rolling?: boolean
  // What a scan mode found besides text lines (Runeshape scan's panels).
  data?: unknown
}

interface Rect { x: number, y: number, width: number, height: number }

export interface ScannerKind {
  // Event topic for the overlay, and the start of its op names.
  topic: 'map-scan' | 'essence-scan' | 'runeshape-scan'
  // Shown in errors, e.g. 'Map scan mode'.
  name: string
  frameMs: number
  // Stop when nothing has been read for this long (e.g. the stash was closed).
  noReadingStopMs?: number
  // Only this much of the screen either side of the cursor is sent to the
  // vision worker, as a fraction of the window height.
  cropHalfWidth: number
  // Reads panels anywhere on screen, not a tooltip at the cursor: every
  // frame sends the whole window, cursor moving or not.
  wholeWindow?: boolean
  // While it runs, right-clicks in the game go to the overlay as
  // { type: 'right-click', at } (window fractions): Runeshape scan marks the
  // rune clicked as carried.
  rightClicks?: boolean
  // While something is read: Esc (it closes the game's panel) takes it down
  // at once, and a left click looks again shortly, not at the next frame.
  quickHide?: boolean
  // What counts as something to read for noReadingStopMs (default: any
  // frame that found something).
  keepsAlive?: (res: ScanResult) => boolean
  // Rolling mode: lock onto the hovered tooltip and read only that box.
  canRoll?: boolean
  // The worker returns line images, OCR'd here across the worker pool.
  pooledLines?: boolean
  // Start the extra pool workers with the scan. Each is a full tesseract
  // instance (hundreds of MB): worth it for a map's long mod list, not for an
  // essence label's few lines, which the scan's own worker reads.
  warmPool?: boolean
  read: (worker: OcrWorker, image: { width: number, height: number, data: Uint8Array }, opts: ScanOptions) => Promise<ScanResult>
  // More options for every frame (Expedition Solver's scan area).
  extraOpts?: () => Partial<ScanOptions>
}

export const MAP_SCAN: ScannerKind = {
  topic: 'map-scan',
  name: 'Map scan mode',
  frameMs: 150,
  noReadingStopMs: 3 * 60 * 1000,
  cropHalfWidth: 0.6,
  canRoll: true,
  pooledLines: true,
  warmPool: true,
  read: async (worker, image, opts) => await worker.scanMapTooltip(image, opts)
}

export const ESSENCE_SCAN: ScannerKind = {
  topic: 'essence-scan',
  name: 'Essence scan mode',
  frameMs: 200,
  cropHalfWidth: 0.3,
  pooledLines: true,
  read: async (worker, image, opts) => await worker.scanEssenceLabel(image, opts)
}

// PoE 2's Runeshape Combinations and Uncharted Waters panels. They aren't
// tooltips at the cursor, so the whole window is sent; nothing is OCR'd
// until a panel is found and has held still for a frame.
// Expedition Solver's scan area, set by hand in the overlay (fractions of the
// game window), or null for the built-in place per resolution.
let runeshapeArea: ScanOptions['area'] | null = null
export function setRuneshapeArea (area: unknown): void {
  const a = area as Record<string, unknown> | null
  const ok = a && ['x', 'y', 'width', 'height'].every(k => typeof a[k] === 'number' && Number.isFinite(a[k])) &&
    (a.width as number) > 0.02 && (a.height as number) > 0.02
  runeshapeArea = ok ? { x: a.x as number, y: a.y as number, width: a.width as number, height: a.height as number } : null
}

export const RUNESHAPE_SCAN: ScannerKind = {
  topic: 'runeshape-scan',
  name: 'Runeshape scan',
  frameMs: 400,
  cropHalfWidth: 0,
  wholeWindow: true,
  rightClicks: true,
  quickHide: true,
  // A panel on screen, or a charted island's tooltip once read: an item's
  // tooltip doesn't keep it running.
  keepsAlive: res => res.data != null || /^[cr]:/.test(res.sig ?? ''),
  // Every frame is the whole window: with no panel on screen for this long,
  // it stops rather than run all session.
  noReadingStopMs: 10 * 60 * 1000,
  read: async (worker, image, opts) => await worker.scanRuneshape(image, opts),
  extraOpts: () => runeshapeArea ? { area: runeshapeArea } : {}
}

// Tesseract model trained on the game's tooltip font (Fontin SmallCaps), see
// ocr-bench/README.md. Much better than stock English at "+", small caps
// and digits. Ships with the renderer's static data; stock English is used
// if it's missing.
const SCAN_MODEL = 'poe'
let scanModel: Uint8Array | null | undefined

function readScanModel (): Uint8Array | null {
  if (scanModel !== undefined) return scanModel
  const candidates = [
    path.join(__dirname, 'data/ocr', `${SCAN_MODEL}.traineddata`),
    path.join(__dirname, '../../renderer/public/data/ocr', `${SCAN_MODEL}.traineddata`)
  ]
  scanModel = null
  for (const file of candidates) {
    try { scanModel = new Uint8Array(fs.readFileSync(file)); break } catch {}
  }
  return scanModel
}

async function useScanModel (w: OcrWorker) {
  const data = readScanModel()
  if (!data) return
  // Each worker gets its own copy (it's transferred to the worker's heap).
  try { await w.loadModel(data.slice(), SCAN_MODEL) } catch {}
}

// One OCR worker shared by all scan modes (each would load tesseract + opencv).
// It holds 100-200 MB, so it's shut down once no scan has run for a while.
// Long enough that a read key pressed now and then finds it warm.
const WORKER_IDLE_MS = 10 * 60 * 1000
let sharedWorker: Promise<OcrWorker> | null = null
let idleTimer: ReturnType<typeof setTimeout> | undefined
const runningScanners = new Set<ScreenScanner>()

async function getWorker (): Promise<OcrWorker> {
  clearTimeout(idleTimer)
  sharedWorker ??= OcrWorker.create().then(async (w) => {
    await w.updateOptions('en')
    await useScanModel(w)
    return w
  })
  return await sharedWorker
}

// Extra workers that only OCR text lines, so a tooltip's ~15 lines are read
// in parallel. Each holds its own tesseract + opencv (100-200 MB), so they
// only exist while map scan runs, and stop with the shared worker.
const POOL_SIZE = Math.max(1, Math.min(3, os.cpus().length - 2))
let linePool: Array<Promise<OcrWorker | null>> = []

function warmLinePool () {
  if (linePool.length) return
  for (let i = 0; i < POOL_SIZE; i++) {
    linePool.push(OcrWorker.create()
      .then(async (w) => { await w.updateOptions('en'); await useScanModel(w); return w })
      .catch(() => null))
  }
}

function stopLinePool () {
  const pool = linePool
  linePool = []
  for (const p of pool) p.then(async w => { await w?.terminate() }).catch(() => {})
}

// OCRs line images on the main worker plus every pool worker that's loaded,
// each pulling the next line, and returns the text in the original order.
async function ocrLinesPooled (lines: LineImage[], main: OcrWorker): Promise<string[]> {
  const pool = await Promise.all(linePool.map(async p => await Promise.race([p, Promise.resolve(null)])))
  const workers = [main, ...pool.filter((w): w is OcrWorker => w != null)]
  const out = new Array<string>(lines.length).fill('')
  // Longest lines first, so no worker is left with a big one at the end.
  const order = lines.map((_, i) => i).sort((a, b) => lines[b].width - lines[a].width)
  let next = 0
  await Promise.all(workers.map(async (w) => {
    while (next < order.length) {
      const i = order[next++]
      out[i] = (await w.ocrLines([lines[i]]))[0]
    }
  }))
  return out
}

function scannerStopped (scanner: ScreenScanner) {
  runningScanners.delete(scanner)
  releaseOcr(scanner)
  releaseWorker()
}

// One scan mode reads the screen at a time. Starting another pauses the
// current one, which carries on by itself once the newer one stops.
let ocrOwner: ScreenScanner | null = null
const waiting: ScreenScanner[] = []

function claimOcr (scanner: ScreenScanner) {
  if (ocrOwner === scanner) return
  const i = waiting.indexOf(scanner)
  if (i >= 0) waiting.splice(i, 1)
  if (ocrOwner) {
    waiting.push(ocrOwner)
    ocrOwner.pause(scanner.name)
  }
  ocrOwner = scanner
}

function releaseOcr (scanner: ScreenScanner) {
  const i = waiting.indexOf(scanner)
  if (i >= 0) waiting.splice(i, 1)
  if (ocrOwner !== scanner) return
  ocrOwner = null
  const next = waiting.pop()
  if (next) {
    ocrOwner = next
    next.resume()
  }
}

// Shuts the worker down after a while unless a scan is using it.
function releaseWorker () {
  if (runningScanners.size || !sharedWorker) return
  clearTimeout(idleTimer)
  idleTimer = setTimeout(() => {
    if (runningScanners.size || !sharedWorker) return
    const worker = sharedWorker
    sharedWorker = null
    worker.then(async w => { await w.terminate() }).catch(() => {})
    stopLinePool()
  }, WORKER_IDLE_MS)
}

export class ScreenScanner {
  private worker: OcrWorker | null = null
  private timer: ReturnType<typeof setTimeout> | undefined
  private running = false
  private mouse = { x: 0, y: 0 }
  // Cursor position of the last frame that found no tooltip; while the
  // cursor stays there, no screenshots are taken.
  private emptyAt: { x: number, y: number } | null = null
  private lastReadingAt = Date.now()
  private prevSig: string | null = null
  private lastReadSig: string | null = null
  private lastActive = Date.now()
  private failures = 0
  // Bumped on every start/stop so a frame still in flight from an earlier
  // run doesn't schedule a second loop.
  private loopId = 0
  // Rolling mode: once the tooltip is found, only `lock` (window pixels) is
  // sent to the worker, and readings are pinned to the cursor at lock time.
  private rolling = false
  // Another scan mode has the screen (see claimOcr).
  private paused = false
  private lock: Rect | null = null
  private lockAt: { x: number, y: number } | null = null
  // Started by entering a map (autoStart), not by hand: town stops it again.
  private auto = false
  // start() waits for the worker before it runs. A stop or a newer start in
  // that wait wins: these let the waiting start tell.
  private stopCount = 0
  private startSeq = 0
  // The newest start() still waiting came from autoStart.
  private autoPending = false
  // A frame is being read; lookSoon: the next one comes quickly (quickHide).
  private inFrame = false
  private lookSoon = false
  // Bumped by Esc: a frame shot before it drops what it read.
  private hideSeq = 0

  constructor (
    private readonly server: ServerEvents,
    private readonly logger: Logger,
    private readonly poeWindow: GameWindow,
    private readonly kind: ScannerKind = MAP_SCAN
  ) {}

  get isRunning () { return this.running }
  get isRolling () { return this.rolling }
  get isPaused () { return this.paused }
  get isAuto () { return this.auto }

  // Entering a map. Leaves a running scan as it is, never takes the screen
  // from another scan mode, and does nothing with the game in the background
  // (a log replayed at start-up still says you're in the last map).
  async autoStart (): Promise<{ running: boolean, auto: boolean }> {
    if (this.running || (ocrOwner && ocrOwner !== this) || !this.poeWindow.isActive) {
      return { running: this.running, auto: this.auto }
    }
    return { running: (await this.start(true)).running, auto: this.auto }
  }

  // Town or hideout: stops only a scan that autoStart began.
  autoStop (): { running: boolean } {
    if (this.running && this.auto) this.stop()
    // Still waiting for the worker: that start stays off.
    else if (!this.running && this.autoPending) this.stopCount++
    return { running: this.running }
  }
  get name () { return this.kind.name }

  pause (by: string) {
    if (!this.running || this.paused) return
    this.paused = true
    this.unlock()
    this.send({ type: 'clear' })
    this.emitState(`Paused while ${by} is on. Resumes when it stops.`)
  }

  resume () {
    if (!this.running || !this.paused) return
    this.paused = false
    this.fresh()
    this.emitState()
  }

  // Forget what was on screen: read from scratch, where the cursor is now.
  private instant = false
  // When it was started, until its first reading (timed: start to result).
  private startedAt = 0

  private fresh () {
    this.prevSig = null
    this.lastReadSig = null
    this.lastActive = Date.now()
    this.lastReadingAt = Date.now()
    this.emptyAt = null
    this.failures = 0
    this.mouse = cursorInScreenPixels()
  }

  // Toggles rolling mode, starting the scanner if it's off.
  async roll (): Promise<{ running: boolean, rolling: boolean }> {
    if (!this.kind.canRoll) throw new Error(`${this.kind.name} has no rolling mode.`)
    if (this.rolling) {
      this.unlock()
      this.emitState()
      return { running: this.running, rolling: false }
    }
    // Stopped while the worker loaded: nothing to roll with.
    if (!(await this.start()).running) return { running: false, rolling: false }
    this.rolling = true
    this.lock = null
    this.lockAt = null
    this.prevSig = null
    this.lastReadSig = null
    this.emitState()
    return { running: true, rolling: true }
  }

  private unlock () {
    this.rolling = false
    this.lock = null
    this.lockAt = null
  }

  async start (auto = false): Promise<{ running: boolean }> {
    const pressedAt = performance.now()
    const seq = ++this.startSeq
    const stops = this.stopCount
    this.autoPending = auto
    // May download the OCR files first (a few seconds, once).
    const check = await ensureOcr()
    // Stopped or superseded while downloading: no worker, no error.
    if (this.stopCount !== stops || seq !== this.startSeq) return { running: this.running }
    if (!check.ok) throw new Error(check.message!)
    try {
      // Every start: the shared worker may have been shut down while idle.
      this.worker = await getWorker()
    } catch (err) {
      sharedWorker = null
      throw err
    }
    // Stopped while waiting (portal out before the worker was up): stay off.
    // A newer start (hotkey during an auto start) decides, auto flag and all.
    if (this.stopCount !== stops || seq !== this.startSeq) {
      // getWorker called off the idle shutdown; this start won't use the worker.
      releaseWorker()
      return { running: this.running }
    }
    this.autoPending = false
    this.auto = auto
    if (this.kind.warmPool) warmLinePool()
    if (!this.running) {
      this.running = true
      this.paused = false
      runningScanners.add(this)
      if (this.kind.rightClicks) uIOhook.on('mousedown', this.onMouseDown)
      if (this.kind.quickHide) {
        uIOhook.on('keydown', this.onQuickKey)
        uIOhook.on('mousedown', this.onQuickClick)
      }
      this.fresh()
      this.loopId++
      claimOcr(this)
      // A key press: look at once, and read the first frame without waiting
      // for a second one to match (whatever was pressed for is already up).
      this.instant = true
      this.startedAt = pressedAt
      this.schedule(0)
      this.emitState()
    } else if (this.paused) {
      // Started again while paused: take the screen back.
      claimOcr(this)
      this.paused = false
      this.fresh()
      this.emitState()
    }
    return { running: true }
  }

  // A one-off read (the read key): any click in the game puts it away.
  async startOnce (): Promise<{ running: boolean }> {
    const res = await this.start()
    if (res.running && !this.once) {
      this.once = true
      uIOhook.on('mousedown', this.onAnyClick)
    }
    return res
  }

  // Watching from here on (Expedition mode): a one-off read running now no
  // longer stops at the next click.
  keepWatching () {
    if (!this.once) return
    this.once = false
    uIOhook.removeListener('mousedown', this.onAnyClick)
  }

  private once = false
  private readonly onAnyClick = (e: UiohookMouseEvent) => {
    if (!this.once || !this.poeWindow.isActive) return
    const b = this.poeWindow.bounds
    if (!b.width || !b.height || e.x < b.x || e.y < b.y || e.x >= b.x + b.width || e.y >= b.y + b.height) return
    this.stop()
  }

  stop (reason?: string): { running: boolean } {
    if (this.once) {
      this.once = false
      uIOhook.removeListener('mousedown', this.onAnyClick)
    }
    this.auto = false
    this.stopCount++
    if (this.running) {
      this.running = false
      this.paused = false
      if (this.kind.rightClicks) uIOhook.removeListener('mousedown', this.onMouseDown)
      if (this.kind.quickHide) {
        uIOhook.removeListener('keydown', this.onQuickKey)
        uIOhook.removeListener('mousedown', this.onQuickClick)
      }
      this.unlock()
      this.loopId++
      clearTimeout(this.timer)
      scannerStopped(this)
      this.emitState(reason)
    }
    return { running: false }
  }

  private readonly onMouseDown = (e: UiohookMouseEvent) => {
    // uiohook: 2 is the right button.
    if (e.button !== 2 || this.paused || !this.poeWindow.isActive) return
    const b = this.poeWindow.bounds
    if (!b.width || !b.height || e.x < b.x || e.y < b.y || e.x >= b.x + b.width || e.y >= b.y + b.height) return
    this.send({ type: 'right-click', at: { x: (e.x - b.x) / b.width, y: (e.y - b.y) / b.height } })
  }

  // Forget the last reading, so the tooltip under the cursor is read again.
  reread (): { ok: true } {
    this.lastReadSig = null
    this.emptyAt = null
    return { ok: true }
  }

  private schedule (delayMs = this.kind.frameMs) {
    const id = this.loopId
    this.timer = setTimeout(() => {
      this.inFrame = true
      this.frame().finally(() => {
        // A frame from a stopped run: the flags are the new run's now.
        if (id !== this.loopId) return
        this.inFrame = false
        if (!this.running) return
        const soon = this.lookSoon
        this.lookSoon = false
        this.schedule(soon ? QUICK_LOOK_MS : this.kind.frameMs)
      })
    }, delayMs)
  }

  // The next frame now-ish: after the one being read, or instead of the wait.
  private lookAgainSoon () {
    if (!this.running || this.paused) return
    if (this.inFrame) { this.lookSoon = true; return }
    clearTimeout(this.timer)
    this.schedule(QUICK_LOOK_MS)
  }

  private inGame (x: number, y: number): boolean {
    if (!this.poeWindow.isActive) return false
    const b = this.poeWindow.bounds
    return b.width > 0 && b.height > 0 && x >= b.x && y >= b.y && x < b.x + b.width && y < b.y + b.height
  }

  // Esc closes the game's open panel: its marks go now. Still open after all:
  // the next frame shows them again.
  private readonly onQuickKey = (e: UiohookKeyboardEvent) => {
    if (e.keycode !== UiohookKey.Escape || this.paused || !this.poeWindow.isActive || this.lastReadSig == null) return
    this.lastReadSig = null
    this.prevSig = null
    this.instant = true
    this.hideSeq++
    this.send({ type: 'clear' })
    this.lookAgainSoon()
  }

  // A left click may close the panel (its X, a button in it): look again soon.
  private readonly onQuickClick = (e: UiohookMouseEvent) => {
    if (e.button !== 1 || this.paused || this.lastReadSig == null || !this.inGame(e.x, e.y)) return
    this.lookAgainSoon()
  }

  private async frame () {
    if (this.paused) return
    if (!this.poeWindow.isActive) {
      // Time away isn't time with nothing to read: coming back must not stop it.
      this.lastReadingAt = Date.now()
      if (this.auto && Date.now() - this.lastActive > AUTO_AWAY_STOP_MS) this.stop()
      else if (Date.now() - this.lastActive > IDLE_STOP_MS) this.stop('Stopped after 30 minutes away from the game.')
      return
    }
    this.lastActive = Date.now()
    const bounds = this.poeWindow.bounds
    if (!bounds.width || !bounds.height) return
    // Asked for on every frame: the mouse hook reports no moves while a button
    // is held, which would leave the position (and the badge) behind.
    const now = cursorInScreenPixels()
    const moved = now.x !== this.mouse.x || now.y !== this.mouse.y
    this.mouse = now
    const cursor = { x: this.mouse.x - bounds.x, y: this.mouse.y - bounds.y }
    // Rolling: a lock holds while the cursor stays on that item. Once it moves
    // about a quad-tab cell away it may be on another one, so the tooltip is
    // found again when it rests. Small drift between clicks keeps the lock.
    if (this.lock && this.lockAt && moved) {
      const dx = cursor.x - this.lockAt.x * bounds.width
      const dy = cursor.y - this.lockAt.y * bounds.height
      if (Math.hypot(dx, dy) > bounds.height * LOCK_LEAVE) {
        this.lock = null
        this.lockAt = null
        this.prevSig = null
        this.lastReadSig = null
        this.emitState()
      }
    }
    const lock = this.lock
    const whole = this.kind.wholeWindow === true
    if (!lock && !whole && (cursor.x < 0 || cursor.y < 0 || cursor.x >= bounds.width || cursor.y >= bounds.height)) {
      this.lastReadingAt = Date.now()
      return
    }
    if (this.kind.noReadingStopMs && Date.now() - this.lastReadingAt > this.kind.noReadingStopMs) {
      this.stop(`Stopped: nothing to read for ${Math.round(this.kind.noReadingStopMs / 60000)} minutes.`)
      return
    }
    if (!lock && !whole) {
      // Wait for the cursor to rest, and skip frames while it sits where
      // there was nothing to read.
      if (moved) return
      if (this.emptyAt && this.emptyAt.x === this.mouse.x && this.emptyAt.y === this.mouse.y) return
    }

    try {
      const t0 = performance.now()
      const hide = this.hideSeq
      const shot = this.poeWindow.screenshot()
      // Send only part of the screen: a vertical strip around the cursor, or
      // the locked tooltip box. Less to copy into the worker and convert there.
      let crop: Rect
      if (lock) {
        crop = lock
      } else if (whole) {
        crop = { x: 0, y: 0, width: bounds.width, height: bounds.height }
      } else {
        const half = Math.round(bounds.height * this.kind.cropHalfWidth)
        const x0 = Math.max(0, cursor.x - half)
        crop = { x: x0, y: 0, width: Math.min(bounds.width, cursor.x + half) - x0, height: bounds.height }
      }
      const data = cropRegion(shot, bounds.width, bounds.height, crop)
      const instant = this.instant
      this.instant = false
      const again = instant ? data.slice() : null
      const opts = {
        cursor: { x: cursor.x - crop.x, y: cursor.y - crop.y },
        originX: crop.x,
        originY: crop.y,
        refHeight: bounds.height,
        whole: Boolean(lock),
        stableSig: this.prevSig,
        lastReadSig: this.lastReadSig,
        instant,
        ...this.kind.extraOpts?.()
      }
      let res = await this.kind.read(this.worker!, { width: crop.width, height: crop.height, data }, opts)
      // First frame after a start: found something but waits for a matching
      // frame. Read it now from the same frame.
      if (again && res.sig != null && !res.lines && !res.lineImages && this.running && !this.paused) {
        res = await this.kind.read(this.worker!, { width: crop.width, height: crop.height, data: again }, { ...opts, stableSig: res.sig })
      }
      perfRecord(`${this.kind.name}: ${lock ? 'locked frame' : 'frame'}`, performance.now() - t0)
      // Stopped or paused while the worker was reading, or Esc took it down
      // since the shot: drop the result.
      if (!this.running || this.paused || hide !== this.hideSeq) return
      this.failures = 0
      if (this.rolling && res.rect) {
        const found = { ...res.rect, x: res.rect.x + crop.x, y: res.rect.y + crop.y }
        if (!lock) {
          // First sight of the tooltip: lock onto it.
          this.lock = lockAround(found, bounds)
          this.lockAt = { x: cursor.x / bounds.width, y: cursor.y / bounds.height }
          this.emitState()
        } else if (touchesEdge(res.rect, crop, bounds)) {
          // The tooltip grew past the box (more mods): re-lock, read next frame.
          this.lock = lockAround(found, bounds)
          this.prevSig = null
          this.lastReadSig = null
          return
        }
      }
      this.prevSig = res.sig
      this.emptyAt = res.sig == null ? { ...this.mouse } : null
      if (res.sig != null && (!this.kind.keepsAlive || this.kind.keepsAlive(res))) this.lastReadingAt = Date.now()
      if (res.sig == null) {
        // Tooltip gone: hovering the same map again later reads it again.
        if (this.lastReadSig != null) {
          this.lastReadSig = null
          this.send({ type: 'clear' })
        }
        return
      }
      if (res.lineImages) {
        const t1 = performance.now()
        res.lines = res.lineImages.length ? await ocrLinesPooled(res.lineImages, this.worker!) : []
        const rows = (res.data as { rows?: Array<{ text: string }> } | undefined)?.rows
        if (res.lineRows && rows) {
          // Expedition Solver's reward texts: each goes back in its row.
          res.lineRows.forEach((row, i) => { if (rows[row]) rows[row].text = res.lines![i] ?? '' })
          res.lines = ['combos']
        }
        res.lines = res.lines.filter(l => l.length > 2)
        perfRecord(`${this.kind.name}: OCR ${res.lineImages.length} lines`, performance.now() - t1)
        res.elapsed += performance.now() - t1
        if (!this.running || this.paused || hide !== this.hideSeq) return
      }
      if (res.lines) {
        perfRecord(`${this.kind.name}: read text`, res.elapsed)
        this.lastReadSig = res.sig
        const reading: MapScanReading = {
          lines: res.lines,
          at: this.lockAt ?? { x: cursor.x / bounds.width, y: cursor.y / bounds.height },
          sig: res.sig,
          ocrMs: Math.round(res.elapsed),
          rolling: this.rolling,
          data: res.data
        }
        if (this.startedAt) {
          perfRecord(`${this.kind.name}: start to result`, performance.now() - this.startedAt)
          this.startedAt = 0
        }
        this.send({ type: 'reading', reading })
      }
    } catch (err) {
      this.failures++
      if (this.failures === 1) this.logger.write(`error [${this.kind.topic}] ${String(err)}`)
      if (this.failures >= 5) {
        this.stop(`OCR failed: ${String(err)}. Check that the OCR files are installed.`)
      }
    }
  }

  private emitState (message?: string) {
    this.send({ type: 'state', running: this.running, paused: this.paused, rolling: this.rolling, locked: this.lock != null, auto: this.auto, message })
  }

  private send (data: unknown) {
    this.server.sendEventTo('broadcast', {
      name: 'MAIN->CLIENT::woke-event',
      payload: { topic: this.kind.topic, data }
    })
  }
}

// Essence scan's one-shot: reads every label on screen once. Positions are
// fractions of the game window.
export async function readAllEssenceLabels (poeWindow: GameWindow):
Promise<{ labels: Array<{ lines: string[], at: { x: number, y: number } }> }> {
  const check = await ensureOcr()
  if (!check.ok) throw new Error(check.message!)
  const bounds = poeWindow.bounds
  if (!bounds.width || !bounds.height) throw new Error('Game window not found.')
  let worker: OcrWorker
  try {
    worker = await getWorker()
  } catch (err) {
    sharedWorker = null
    throw err
  }
  try {
    const t0 = performance.now()
    const shot = poeWindow.screenshot()
    const res = await worker.scanAllEssenceLabels({ width: bounds.width, height: bounds.height, data: shot })
    perfRecord('Essence scan: whole screen', performance.now() - t0)
    return {
      labels: res.labels.map(l => ({ lines: l.lines, at: { x: l.at.x / bounds.width, y: l.at.y / bounds.height } }))
    }
  } finally {
    releaseWorker()
  }
}

// Runeshape scan's carry key over a socketed rune: the text of the tooltip by
// the cursor, read once. Only looks at the screen.
export async function readTooltipByCursor (poeWindow: GameWindow): Promise<{ lines: string[] }> {
  const check = await ensureOcr()
  if (!check.ok) throw new Error(check.message!)
  const bounds = poeWindow.bounds
  if (!bounds.width || !bounds.height) throw new Error('Game window not found.')
  let worker: OcrWorker
  try {
    worker = await getWorker()
  } catch (err) {
    sharedWorker = null
    throw err
  }
  try {
    const t0 = performance.now()
    const p = cursorInScreenPixels()
    const shot = poeWindow.screenshot()
    const lines = await worker.readTooltipText({ width: bounds.width, height: bounds.height, data: shot }, { x: p.x - bounds.x, y: p.y - bounds.y })
    perfRecord('Runeshape scan: tooltip', performance.now() - t0)
    return { lines }
  } finally {
    releaseWorker()
  }
}

// Death recap's read of the game's own map mod list (top right, when open).
// Only looks at the screen and reads it; no input goes to the game. Null when
// the list isn't showing. The worker only loads once blue text is there, so a
// collapsed list costs one screenshot.
// Wide enough for the longest mods in the data, about 100 characters.
const AREA_LIST_WIDTH = 0.7
const AREA_LIST_HEIGHT = 0.75
export async function readAreaMods (poeWindow: GameWindow, delayMs = 0): Promise<{ lines: string[] | null, ocrMissing?: boolean }> {
  // Doesn't wait on a download: the mod list is only up for a moment.
  const check = await ensureOcr(0)
  if (!check.ok) return ocrDownloading() ? { lines: null } : { lines: null, ocrMissing: true }
  if (delayMs > 0) await new Promise(resolve => setTimeout(resolve, Math.min(delayMs, 10_000)))
  // The capture copies the desktop, so anything in front of the game would be read.
  const bounds = poeWindow.bounds
  if (!poeWindow.hasFocus || !bounds.width || !bounds.height) return { lines: null }
  const t0 = performance.now()
  const width = Math.min(bounds.width, Math.round(bounds.height * AREA_LIST_WIDTH))
  const height = Math.round(bounds.height * AREA_LIST_HEIGHT)
  const corner = cropRegion(poeWindow.screenshot(), bounds.width, bounds.height,
    { x: bounds.width - width, y: 0, width, height })
  if (!hasBlueText(corner, bounds.height)) return { lines: null }
  let worker: OcrWorker
  try {
    worker = await getWorker()
  } catch (err) {
    sharedWorker = null
    throw err
  }
  try {
    const lines = await worker.scanAreaModList({ width, height, data: corner }, bounds.height)
    perfRecord('Death recap: map mod list', performance.now() - t0)
    return { lines }
  } finally {
    releaseWorker()
  }
}

// BGRA. Mod text is #8888FF; this is loose on purpose, as the worker looks properly.
function hasBlueText (bgra: Uint8Array, refH: number): boolean {
  const need = Math.round((refH / 1080) * (refH / 1080) * 400)
  let found = 0
  for (let i = 0; i < bgra.length; i += 4) {
    if (bgra[i] > 110 && bgra[i] > bgra[i + 2] * 1.3 && bgra[i] > bgra[i + 1] * 1.3 && ++found >= need) return true
  }
  return false
}

// Copies a rectangle of a 4-byte-per-pixel image.
function cropRegion (data: Uint8Array, width: number, height: number, r: Rect): Uint8Array {
  if (r.x === 0 && r.y === 0 && r.width === width && r.height === height) return data
  const rowBytes = r.width * 4
  const out = new Uint8Array(rowBytes * r.height)
  for (let y = 0; y < r.height; y++) {
    const from = ((r.y + y) * width + r.x) * 4
    out.set(data.subarray(from, from + rowBytes), y * rowBytes)
  }
  return out
}

// The box read while rolling: the tooltip plus room to grow, since a reroll
// can add mods (taller) or longer lines (wider).
function lockAround (r: Rect, bounds: { width: number, height: number }): Rect {
  const padX = Math.round(bounds.height * 0.05)
  const padY = Math.round(bounds.height * 0.12)
  const x = Math.max(0, r.x - padX)
  const y = Math.max(0, r.y - padY)
  return {
    x,
    y,
    width: Math.min(bounds.width, r.x + r.width + padX) - x,
    height: Math.min(bounds.height, r.y + r.height + padY) - y
  }
}

// Whether the text found (crop pixels) runs into a side of the locked crop
// that isn't also the window's edge.
function touchesEdge (r: Rect, crop: Rect, bounds: { width: number, height: number }): boolean {
  const m = 2
  return (r.x <= m && crop.x > 0) ||
    (r.y <= m && crop.y > 0) ||
    (r.x + r.width >= crop.width - m && crop.x + crop.width < bounds.width) ||
    (r.y + r.height >= crop.height - m && crop.y + crop.height < bounds.height)
}
