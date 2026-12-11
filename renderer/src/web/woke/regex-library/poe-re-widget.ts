// The poe.re window's config and page reading. No app imports here: Config.ts
// adds the window to old configs, and the tests load it on its own.
import type { Widget, Anchor } from '@/web/overlay/widgets'
import { popupAnchor } from '../ui/window-anchor'

export const POE_RE_TYPE = 'woke-poe-re'
export const POE_RE_URL = 'https://poe.re/'
// PoE 2's site, by the same author: same result box, PoE 2 pages. Its root
// sends you to /favorites, empty for a new player, so open the waystone page
// (poe.re's root lands on its /vendor generator).
export const POE2_RE_URL = 'https://poe2.re/waystone'

export function poeReUrl (poe2: boolean): string {
  return poe2 ? POE2_RE_URL : POE_RE_URL
}

export type PoeReWidget = Widget & {
  anchor: Anchor
  // The library window that last opened it: Save goes there.
  libraryId?: number
}

export function initPoeReWidget (wmId: number): PoeReWidget {
  return {
    wmId,
    wmType: POE_RE_TYPE,
    wmTitle: 'poe.re',
    wmWants: 'hide',
    wmZorder: null,
    // Not a tool of its own: the Regex library opens it, so no tab or launcher entry.
    wmFlags: ['invisible-on-blur', 'menu::skip'],
    anchor: popupAnchor()
  }
}

// Reads the string poe.re has built, and the page it's on. Runs inside the page.
export const READ_RESULT_JS = `(() => {
  const t = document.querySelector('.rrb-result-text')
  const h = document.querySelector('h1.page-header')
  return { found: !!t, text: t ? t.textContent : '', page: h ? h.textContent : '', path: location.pathname }
})()`

// poe2.re's result box is poe.re's (.rrb-result-text, heading "Waystone
// Regex"), but while a page works out its string the box holds a spinner
// ("Loading…") beside the string in a hidden span: read just that span then.
export const POE2_READ_RESULT_JS = `(() => {
  const t = document.querySelector('.rrb-result-text')
  const busy = t && t.classList.contains('rrb-result-loading') ? t.querySelector('.rrb-result-hidden') : null
  const h = document.querySelector('h1.page-header')
  const text = busy ? busy.textContent : (t ? t.textContent : '')
  return { found: !!t, text: text || '', page: h ? h.textContent : '', path: location.pathname }
})()`

export function readResultJs (poe2: boolean): string {
  return poe2 ? POE2_READ_RESULT_JS : READ_RESULT_JS
}

export interface PoeReResult {
  // poe.re's result box is on the page (empty when nothing is picked yet).
  found: boolean
  text: string
  page: string
  path: string
}

export function asResult (v: unknown): PoeReResult {
  const o = (v && typeof v === 'object') ? v as Record<string, unknown> : {}
  const s = (x: unknown) => typeof x === 'string' ? x : ''
  return { found: o.found === true, text: s(o.text).trim(), page: s(o.page).trim(), path: s(o.path) }
}

// poe.re's page (its first path segment) as a library category.
const CATEGORIES: Record<string, string> = {
  maps: 'Maps',
  vendor: 'Vendor',
  gems: 'Gems',
  items: 'Items',
  boat: 'Boat',
  expedition: 'Expedition',
  heist: 'Heist',
  beast: 'Bestiary',
  tattoo: 'Tattoo',
  runegraft: 'Runegraft',
  scarab: 'Scarab'
}

// poe2.re's pages, filed with PoE 2's starters (poe2/starters.ts folders).
const POE2_CATEGORIES: Record<string, string> = {
  waystone: 'PoE 2/Waystones',
  tablet: 'PoE 2/Tablets',
  relic: 'PoE 2/Relics',
  vendor: 'PoE 2/Vendor',
  item: 'PoE 2/Items'
}

export function categoryFor (path: string, poe2 = false): string {
  const seg = path.replace(/^\/+/, '').split(/[/?#]/)[0].toLowerCase()
  if (poe2) return POE2_CATEGORIES[seg] ?? 'PoE 2'
  return CATEGORIES[seg] ?? 'poe.re'
}

// A name to start from: the page's heading without the "Regex" on the end.
export function suggestName (page: string, path: string, poe2 = false): string {
  const name = page.replace(/\s*regex\s*$/i, '').trim()
  return name || categoryFor(path, poe2).split('/').pop()!
}

export function isDefaultAnchor (a: Anchor | undefined): boolean {
  const d = popupAnchor()
  return !a || (a.pos === d.pos && a.x === d.x && a.y === d.y)
}

// Next to a window: on its right if that half of the screen is free, else on its left.
export function anchorBeside (r: { left: number, top: number, right: number }, w: number, h: number): Anchor {
  const y = Math.max(0, r.top) / h * 100
  const gap = 8
  if ((r.left + r.right) / 2 <= w / 2) return { pos: 'tl', x: Math.min(r.right + gap, w) / w * 100, y }
  return { pos: 'tr', x: Math.max(r.left - gap, 0) / w * 100, y }
}

// Clipboard text that could be a search string: one line, no longer than the
// game takes. Anything else (item text, a page, a note) isn't offered.
export function clipboardSearch (text: string, max: number): string {
  const t = text.trim()
  return t && !/[\r\n]/.test(t) && t.length <= max ? t : ''
}
