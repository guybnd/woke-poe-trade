// One round of every window of the app, the same for the native app and today's: what the memory and processor
// time after many openings is measured with (parts/memory-rounds.mjs, parts/idle-cost.mjs, ../drive/memory.mjs).
// A window counts as opened once its own cross is there, whoever draws it, and is shut by that.
import { withFilter } from './parts/loot-filter.mjs'
import { readerOn } from './parts/net-worth.mjs'
import { without } from './parts/settings-page.mjs'
import { EVERY, SETTINGS } from './parts/tool-windows.mjs'
import { wants } from './parts/windows.mjs'
import { middle } from './player.mjs'
import { sleep } from './session.mjs'

/** The filter's window has a key in both apps. `native`: what the app itself calls it. */
const FILTER = { type: 'woke-loot-filter', name: 'loot filter', key: 'Alt+Shift+F', native: 'loot-filter', rest: 3000 }
/** Not among EVERY, whose parts leave these two to campaign.mjs. */
const MORE = [{ type: 'woke-run-timer', name: 'run timer' }, { type: 'woke-lab', name: 'labyrinth', game: 1 }, { type: 'woke-net-worth', name: 'net worth' }]
/** Offered by All tools, but no window of its own: it opens its page of Settings. */
export const NO_WINDOW = ['woke-campaign']
/** Today's All tools finds items as well, and by its whole name the jewel's price check comes first. */
const typed = t => (t.type === 'woke-watchers-eye' ? { ...t, name: 'watcher' } : t)
export const windowsOf = game => [...[...EVERY, ...MORE].filter(t => !t.game || t.game === game).map(typed), FILTER]

/**
 * Before that start: Net worth is only there with the stash reader on. It stays signed out.
 */
export const before = kept => readerOn(kept)
/**
 * The settings of a start for it: every tool is there under its own title, as All tools finds it, and no tour comes.
 * Past the campaign Run timer is a window with a cross; before that today's is a strip without one.
 */
export function settings (c, game) {
  SETTINGS.tools(c, game)
  withFilter(c)
  wants(c, 'woke-campaign', { wmTitle: 'Campaign', state: { asleep: true } })
  wants(c, 'woke-run-timer', { wmTitle: 'Run timer' })
  if (game === 1) wants(c, 'woke-lab', { wmTitle: 'Labyrinth' })
  wants(c, 'woke-net-worth', { wmTitle: 'Net worth' })
  c.woke = { ...c.woke, hints: without }
}

/** Where the cross of a tool on the page is, in the screen's pixels, or null. */
const onPage = type => `(() => {
  if (document.visibilityState !== 'visible') return null
  for (const e of document.querySelectorAll('#overlay-window > [data-wm-type="${type}"]')) {
    if (getComputedStyle(e).display === 'none') continue
    for (const b of e.querySelectorAll('button')) {
      const r = b.getBoundingClientRect(), z = devicePixelRatio
      if (/^(close|hide)/i.test(b.title || b.getAttribute('aria-label') || '') && r.width && getComputedStyle(b).visibility !== 'hidden') return [r.x * z, r.y * z, r.width * z, r.height * z]
    }
  }
  return null })()`
/**
 * Each opened, looked at for a moment and shut: `{ opened, times, wrong }`, the last a line for each that didn't.
 * `hand`: `act(line)` as press.rs takes them, `js(code)` of the tools' page (null without one), `places()` the areas
 * the app says (none for today's), `dpi` the screen's. `seen(type)` is called with each while it's up.
 */
export async function round (hand, game, seen = () => {}) {
  const { act, js, places, dpi } = hand, z = dpi / 144
  const cross = async t => {
    const w = places().find(a => a[0] === (t.native ?? t.type))?.[1]
    const own = w && places().find(a => { const [x, y] = middle(a[1]); return a[0] === 'close' && x >= w[0] && x < w[0] + w[2] && y >= w[1] && y < w[1] + w[3] })?.[1]
    return own ?? await js(onPage(t.type)) ?? null
  }
  const until = async (f, ms) => { for (const end = Date.now() + ms; ;) { const v = await f(); if (v || Date.now() > end) return v; await sleep(10) } }
  const over = async on => {
    if (await act('front') === String(!on)) return
    await act('key Shift+Space')
    await until(async () => await act('front') === String(!on), 3000)
    await sleep(on ? 500 : 200)
  }
  const click = b => act(`click ${middle(b).map(Math.round).join(' ')}`)
  const wrong = [], times = []
  for (const t of windowsOf(game)) {
    await over(!t.key)
    if (!t.key) {
      const icon = places().find(a => a[0] === 'all-tools')?.[1]
      await (icon ? click(icon) : act(`click ${Math.round(27 * z)} ${Math.round(270 * z)}`))
      await sleep(450)
      await act(`type ${t.name}`)
      await sleep(350)
    }
    const from = Date.now()
    await act(`key ${t.key ?? 'Enter'}`)
    if (!await until(() => cross(t), 10000)) {
      wrong.push(`${t.name} didn't open`)
      // All tools stays up when it found nothing.
      await act('key Escape')
      await sleep(300)
      continue
    }
    times.push(Date.now() - from)
    await sleep(t.rest ?? 900)
    await seen(t)
    const b = await cross(t)
    if (b) await click(b)
    await act('move 5 5')
    if (!await until(async () => !await cross(t), 3000)) wrong.push(`${t.name} didn't shut`)
    await sleep(300)
  }
  await over(false)
  return { opened: times.length, times: times.sort((a, b) => a - b), wrong }
}
/** A price check by its key, over the game, and Escape. */
export async function check ({ act }, up = () => sleep(1500)) {
  await act('move 600 500')
  await act('key Ctrl+D')
  const came = await up()
  await sleep(1500)
  await act('move 5 5')
  await act('key Escape')
  await sleep(500)
  return came
}
