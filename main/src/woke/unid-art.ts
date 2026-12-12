// Guessing an unidentified unique from its art (unid-art-match.ts). At the
// price check hotkey, when the copied text is an unidentified unique, the
// square around the mouse is kept, before the overlay can draw over it. The
// price check then asks which of its candidates that square shows.
import { net, nativeImage, screen } from 'electron'
import type { GameWindow } from '../windowing/GameWindow'
import { CELL, MARGIN_CELLS, cellPxFor, cropSquare, finishGuess, makeTemplate, prepareShot, scoreCandidate, type ArtGuess, type Candidate, type Template } from './unid-art-match'
import { perfRecord } from './perf'

// The kept square fits the biggest item PoE 2 compares (2x4) wherever the
// mouse sits on it; each guess crops it to its item's size (cropSquare).
const MAX_CELLS = { w: 2, h: 4 }
// A guess is asked for right after the text arrives; an older square is another item's.
const KEEP_MS = 20_000
const ICON_TIMEOUT_MS = 8_000

// The item text it was kept for: a check from a menu or a paste is another item.
interface Square { at: number, text: string, width: number, height: number, data: Uint8Array, cellPx: number, mx: number, my: number }
let last: Square | null = null

const UNID_UNIQUE = /^Rarity: Unique\r?$/m
const UNIDENTIFIED = /^Unidentified\r?$/m

// Same units as uiohook's mouse events: physical pixels on Windows.
export function cursorInScreenPixels (): { x: number, y: number } {
  const p = screen.getCursorScreenPoint()
  return process.platform === 'win32' ? screen.dipToScreenPoint(p) : p
}

/** Keeps the square under the mouse when the copied item is an unidentified unique. */
export function keepUnidArt (poeWindow: GameWindow, itemText: string, cursor: { x: number, y: number }): void {
  last = null
  if (!UNID_UNIQUE.test(itemText) || !UNIDENTIFIED.test(itemText)) return
  try {
    const t0 = performance.now()
    const bounds = poeWindow.bounds
    if (!bounds.width || !bounds.height) return
    const cx = cursor.x - bounds.x
    const cy = cursor.y - bounds.y
    if (cx < 0 || cy < 0 || cx >= bounds.width || cy >= bounds.height) return
    const cellPx = bounds.height * CELL
    const halfX = Math.round(cellPx * (MAX_CELLS.w + MARGIN_CELLS))
    const halfY = Math.round(cellPx * (MAX_CELLS.h + MARGIN_CELLS))
    const x0 = Math.max(0, Math.round(cx) - halfX)
    const y0 = Math.max(0, Math.round(cy) - halfY)
    const width = Math.min(bounds.width, Math.round(cx) + halfX) - x0
    const height = Math.min(bounds.height, Math.round(cy) + halfY) - y0
    const shot = poeWindow.screenshot()
    if (!shot || shot.length < bounds.width * bounds.height * 4) return
    const data = new Uint8Array(width * height * 4)
    for (let y = 0; y < height; y++) {
      const from = ((y0 + y) * bounds.width + x0) * 4
      data.set(shot.subarray(from, from + width * 4), y * width * 4)
    }
    last = { at: Date.now(), text: itemText, width, height, data, cellPx, mx: Math.round(cx) - x0, my: Math.round(cy) - y0 }
    perfRecord('Unid unique: art square', performance.now() - t0)
  } catch {
    last = null
  }
}

// The renderer's rawText may differ in line endings or trailing space.
function sameItem (a: string, b: string | undefined): boolean {
  const norm = (t: string) => t.replace(/\r/g, '').trim()
  return b != null && norm(a) === norm(b)
}

/** A failed copy or a copy of another item leaves no square behind. */
export function forgetUnidArt (): void {
  last = null
}

// PoE 2 art shipped with the app (renderer public/images/poe2-art), from the overlay's own page server.
export const LOCAL_ART = /^http:\/\/(localhost|127\.0\.0\.1):\d{2,5}\/images\/poe2-art\/(?!.*\.\.)[\w/' -]+\.png$/

const templates = new Map<string, Promise<Template | null>>()

async function iconTemplate (url: string, cells: { w: number, h: number }): Promise<Template | null> {
  const key = `${cells.w}x${cells.h} ${url}`
  let p = templates.get(key)
  if (!p) {
    p = (async () => {
      if (!/^https:\/\/web\.poecdn\.com\//.test(url) && !LOCAL_ART.test(url)) return null
      const res = await net.fetch(url, { signal: AbortSignal.timeout(ICON_TIMEOUT_MS) })
      if (!res.ok) throw new Error(`icon ${res.status}`)
      const img = nativeImage.createFromBuffer(Buffer.from(await res.arrayBuffer()))
      const { width, height } = img.getSize()
      if (!width || !height) return null
      // toBitmap is BGRA on Windows; makeTemplate wants RGBA.
      const data = new Uint8Array(img.toBitmap())
      for (let i = 0; i < data.length; i += 4) {
        const b = data[i]; data[i] = data[i + 2]; data[i + 2] = b
      }
      return makeTemplate({ width, height, data }, cells)
    })()
    templates.set(key, p)
    // A failed download is tried again next time.
    p.catch(() => { templates.delete(key) })
  }
  return await p
}

export type UnidArtResult = ArtGuess | { ranked: null, reason: 'no-art' | 'icons' }

// One size for every candidate (they share a base), in cells; PoE 1 asks one-slot only.
function cellsOf (size: unknown): { w: number, h: number } {
  const s = size as { w?: unknown, h?: unknown } | undefined
  const w = Number(s?.w); const h = Number(s?.h)
  return Number.isInteger(w) && Number.isInteger(h) && w >= 1 && h >= 1 && w <= MAX_CELLS.w && h <= MAX_CELLS.h ? { w, h } : { w: 1, h: 1 }
}

/** Ranks the candidates against the kept square. */
export async function guessUnidArt (args: { itemText?: string, candidates?: Array<{ name: string, icon: string }>, size?: { w: number, h: number } }): Promise<UnidArtResult> {
  const cells = cellsOf(args?.size)
  const square = last
  const list = (args?.candidates ?? []).slice(0, 60)
  if (!square || Date.now() - square.at > KEEP_MS || list.length < 2 || !sameItem(square.text, args?.itemText)) return { ranked: null, reason: 'no-art' }
  let cands: Candidate[]
  try {
    cands = await Promise.all(list.map(async c => ({ name: String(c.name), art: String(c.icon), template: await iconTemplate(String(c.icon), cells) })))
  } catch {
    return { ranked: null, reason: 'icons' }
  }
  // One candidate at a time (a few ms each), so main's other work isn't held up.
  let busy = 0
  let t0 = performance.now()
  const prepared = prepareShot(cropSquare(square, cells), square.cellPx, cellPxFor(cells.w, cells.h))
  const scores: number[] = []
  for (const c of cands) {
    busy += performance.now() - t0
    await new Promise(resolve => setImmediate(resolve))
    t0 = performance.now()
    scores.push(scoreCandidate(prepared, c.template))
  }
  busy += performance.now() - t0
  perfRecord('Unid unique: art match', busy)
  return finishGuess(cands, scores, cells)
}
