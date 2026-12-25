// The Regex library as the app draws it, for every part that needs a window to do something with, and its site
// (poe.re, poe2.re) with the page of ../site.mjs in it. The library's own parts are in small-tools.mjs.
import { NotReached } from '../runner.mjs'
import { middle } from '../player.mjs'
import { PAGE, PINK } from '../site.mjs'
import { sleep } from '../session.mjs'
import { config, widget } from './settings-page.mjs'
import { sitePage } from './site-page.mjs'
import { O, inBox, mustWindow, spot, tapIn, windowOf } from './trades-read.mjs'

export const LIB = 'woke-regex-library', HOST = { 1: 'poe.re', 2: 'poe2.re' }
/**
 * A tool the page still draws, for what is about the page: that it rests, scales with the game, lies under what the
 * app draws. The last ones to go: once the app draws this one too, those parts take another or have had their time.
 */
export const PAGED = { type: 'woke-megalo', name: 'jewel searcher' }

export const mustLibrary = p => mustWindow(p, LIB, 'regex library')
/** What it saved, for the game played. */
export const saved = (s, game) => { const w = widget(config(s), LIB); return (game === 2 ? w?.poe2?.entries : w?.entries) ?? [] }
export const rows = p => { const w = windowOf(p, LIB); return w ? inBox(p, w).map(a => a[0]).filter(n => /^saved-\d+$/.test(n)) : [] }
/** Its words typed into the filter, in place of what stood there. */
export async function filter (p, what) { await tapIn(p, LIB, 'filter'); await p.key('Ctrl+A'); await p.act(what ? `type ${what}` : 'key Delete'); await sleep(400) }
/** A window the app draws, by its title: its corner goes about there. Answers where it is. */
export async function moveWindow (p, type, x, y) {
  const bar = await spot(p, type, 'title')
  if (!bar) throw new NotReached(`${type} has no title bar to drag`)
  const from = [bar[0] + 90, bar[1] + bar[3] / 2]
  await p.act(`drag ${[...from, x + 90, y + bar[3] / 2].map(Math.round).join(' ')}`)
  await sleep(600)
  return windowOf(p, type)
}
/** A button that only shows with the mouse on its row. */
export async function inRow (p, row, name) {
  const at = () => { const w = windowOf(p, LIB); return w && p.inside(O, w, row) }
  if (!await p.wait(at, 3000)) throw new NotReached(`no ${row} in the library: ${rows(p).join(', ') || 'no rows'}`)
  await p.act(`move ${middle(at()).map(Math.round).join(' ')}`)
  const b = await p.wait(() => at() && p.inside(O, at(), name), 3000)
  if (!b) throw new NotReached(`no ${name} in ${row}`)
  await p.click(middle(b))
  await sleep(250)
}

// ---- its site ----

/** The site beside the list, with the page of site.mjs in it. `said`: what that page told. `shut` it in the end. */
export async function withSite (p, game, hash = '') {
  await mustLibrary(p)
  if (!await spot(p, LIB, 'beside', 500)) await tapIn(p, LIB, 'generate')
  if (!await spot(p, LIB, 'beside', 6000)) throw new NotReached("the site didn't open beside the list")
  // A path of its own for each hash: only another path loads the page anew.
  const page = await sitePage(p, HOST[game], PAGE, `/woke${hash.slice(1)}${hash}`)
  if (!await p.wait(() => page.said.includes('up'), 5000)) { page.shut(); throw new NotReached('the page of this PC never came up in the site') }
  await sleep(600)
  return page
}
/** Where the site's page is in a picture: all of it is of one colour, and nothing else has that. */
export function siteIn (pic) {
  let [l, t, r, b] = [Infinity, Infinity, -1, -1]
  pic.share([0, 0, pic.w, pic.h], (red, green, blue, x, y) => { if (PINK(red, green, blue)) { l = Math.min(l, x); t = Math.min(t, y); r = Math.max(r, x); b = Math.max(b, y) } return false })
  return r < 0 ? null : [l, t, r - l + 1, b - t + 1]
}
