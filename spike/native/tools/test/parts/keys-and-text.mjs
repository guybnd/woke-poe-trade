// What every window shares: number boxes, dropdowns by keyboard, the keys that scroll, words to select and copy, and
// a double click in a text box. Tried in the window of Settings, which has all of them. The same steps are tried
// without Windows over the real window: ../fake/keys-and-text.mjs. How to write one: ../WRITING-PARTS.md.
import { NotReached } from '../runner.mjs'
import { middle, part } from '../player.mjs'
import { sleep } from '../session.mjs'
import { area, config, files, of, page, press, saved, seen, shutSettings, text, up, valueOf, widget, within, write } from './settings-page.mjs'

const WAIT = of('Extra time to prevent spurious Rate limiting'), COIN = of('Currency')
const FILL = of('Fill stat values')
const check_ = c => widget(c, 'price-check')
const box = (p, name) => p.places('overlay').filter(a => a[0] === name).pop()?.[1]
/** Its box: the last thing in the row that isn't as wide as the row. */
async function boxOf (p, label) { return press(p, label) }

/** `has(f)`: waits until what is saved is so. */
export async function numbers (p, { check, has, config }) {
  await page(p, 'Price check')
  await write(p, WAIT, '5')
  if (!await has(c => check_(c).apiLatencySeconds === 5)) throw new NotReached('a typed number is not saved')
  const at = await boxOf(p, WAIT)
  await p.key('Tab')
  // Another place first: a wheel that comes from a list still scrolls that.
  await sleep(700)
  const [x, y] = middle(at).map(Math.round)
  await p.act(`move ${x} ${y}`)
  await p.act('wheel 120')
  await p.act('wheel 120')
  check('two notches of the wheel over a number make it 7', await has(c => check_(c).apiLatencySeconds === 7), check_(config())?.apiLatencySeconds)
  await p.act('wheel -120')
  check('and one the other way 6', await has(c => check_(c).apiLatencySeconds === 6), check_(config())?.apiLatencySeconds)
  await p.click([x, y])
  await p.key('Down')
  await p.key('Down')
  check('Down twice in it makes it 4', await has(c => check_(c).apiLatencySeconds === 4), check_(config())?.apiLatencySeconds)
  await p.key('Up')
  check('and Up 5', await has(c => check_(c).apiLatencySeconds === 5), check_(config())?.apiLatencySeconds)
  await p.key('Tab')
}
export async function menus (p, { check, keep }) {
  await page(p, 'Price check')
  const open = async () => { await press(p, COIN); if (!await p.at('overlay', 'menu')) throw new NotReached('no list opened') }
  // Off the list, so that only the keys light a line.
  const away = async () => { const m = await seen(p, FILL); await p.act(`move ${Math.round(m[0] + 8)} ${Math.round(m[1] + 6)}`) }
  const was = await valueOf(p, COIN)
  await open()
  await away()
  await p.key('End')
  await keep?.('menu')
  await p.key('Enter')
  check('Enter shuts the list', await p.gone('overlay', 'menu', 2000))
  // The list goes a frame before the box says what was picked.
  await p.wait(async () => await valueOf(p, COIN) !== was, 2000)
  const last = await valueOf(p, COIN)
  check('End and Enter take the last of a dropdown', last !== was, `${was}, then ${last}`)
  await open()
  await away()
  await p.key('Up')
  await p.key('Enter')
  await p.gone('overlay', 'menu', 2000)
  await p.wait(async () => await valueOf(p, COIN) !== last, 2000)
  const before = await valueOf(p, COIN)
  check('Up takes the one before it', before !== last, before)
  await open()
  await away()
  await p.act(`type ${last.slice(0, 3)}`)
  await p.key('Enter')
  await p.gone('overlay', 'menu', 2000)
  await p.wait(async () => await valueOf(p, COIN) === last, 2000)
  check('typing its first letters finds one', await valueOf(p, COIN) === last, await valueOf(p, COIN))
  await open()
  await p.key('Home')
  await p.key('Escape')
  check('Escape shuts it', await p.gone('overlay', 'menu', 2000) && up(p))
  check('and picks nothing', await valueOf(p, COIN) === last, await valueOf(p, COIN))
}
export async function scrolls (p, { check }) {
  await page(p, 'Price check')
  const main = box(p, 'main')
  await p.click([main[0] + 8, main[1] + main[3] / 2])
  await p.key('Home')
  await sleep(300)
  const first = text(p)
  await p.key('PageDown')
  check('Page Down goes on', await p.wait(() => text(p) !== first, 2000))
  await p.key('End')
  await sleep(300)
  const end = text(p)
  await p.key('PageDown')
  await sleep(300)
  check('End goes to the end', end !== first && text(p) === end)
  await p.key('PageUp')
  check('Page Up goes back', await p.wait(() => text(p) !== end, 2000))
  await p.key('Home')
  check('Home goes to the top', await p.wait(() => text(p) === first, 2000), text(p).slice(0, 200))
}
export async function words (p, { check, keep }) {
  await page(p, 'Price check')
  const head = p.place('overlay', 'page Price check', 'words')
  if (!head) throw new NotReached('the page has no name')
  const [x, y, w, h] = head.map(Math.round), copied = async () => { await p.act('clip nothing yet'); await p.key('Ctrl+C'); await sleep(150); return (await p.act('clip')).trim() }
  await p.click([x + 6, y + h / 2])
  check('a click selects nothing', await copied() === 'nothing yet')
  await p.act(`drag ${x + 2} ${y + Math.round(h / 2)} ${x + w - 2} ${y + Math.round(h / 2)}`)
  await keep?.('selected')
  const all = await copied()
  check('words that are dragged over are copied', all === 'Price check', all)
  await sleep(700)
  await p.click([x + 8, y + h / 2])
  await p.click([x + 8, y + h / 2])
  const one = await copied()
  check('a double click takes the word', one === 'Price', one)
}
/** The one page whose name has no room beside its switch. */
export async function cutOff (p, { check }) {
  await page(p, 'Price check')
  const LONG = 'Campaign & run timer', at = p.place('overlay', LONG, 'words')
  if (!at) throw new NotReached(`${LONG} isn't in the list`)
  await p.act(`move ${Math.round(at[0] + 20)} ${Math.round(at[1] + at[3] / 2)}`)
  check('a name that is cut off shows whole under the mouse', await p.at('overlay', `tip ${LONG}`, 3000))
  const whole = p.place('overlay', 'All modules', 'words')
  await p.act(`move ${Math.round(whole[0] + 20)} ${Math.round(whole[1] + whole[3] / 2)}`)
  await p.gone('overlay', `tip ${LONG}`, 2000)
  await sleep(1200)
  check('one that has room shows nothing', !p.place('overlay', 'tip All modules'))
}
export async function typed (p, { check, has }) {
  const TITLE = of('Game window title')
  await page(p, 'Look & icon row')
  await write(p, TITLE, 'first second')
  if (!await has(c => c.windowTitle === 'first second')) throw new NotReached('a typed title is not saved')
  const at = await boxOf(p, TITLE), left = p.places('overlay').filter(a => within(at, a[1])).pop()?.[1] ?? at
  await sleep(700)
  // Well inside the first word, in a narrow font too.
  const spot = [left[0] + 12, left[1] + left[3] / 2]
  await p.click(spot)
  await p.click(spot)
  await p.act('type x')
  await p.key('Tab')
  check('a double click in a box takes only its word', await has(c => c.windowTitle === 'xsecond'))
}

const wrap = (p, finds, s) => {
  const f = files(p, s)
  return { check: (what, ok, seen) => finds.check(what, !!ok, seen === undefined ? undefined : String(seen)), has: g => saved(f, g), config: () => config(s), keep: name => p.keep(name) }
}
const one = (id, seconds, shows, not, steps) => part(id, seconds, shows, not, async (p, finds, ctx, s) => {
  const t = wrap(p, finds, s)
  for (const step of steps) await step(p, t)
  await shutSettings(p)
}, { covers: [] })
export default [area('keys-and-text', [
  one('keys-and-text/numbers', 90, 'The wheel and Up and Down step a number box, and what they come to is saved.', "The boxes of the other windows: they are the same box, and each one's steps are tried without Windows.", [numbers]),
  one('keys-and-text/menus', 90, 'A dropdown goes by the arrows, End, Enter, Escape and its first letters.', 'The look of the lines: that is in the picture.', [menus]),
  one('keys-and-text/scrolls', 60, 'Page Up, Page Down, Home and End scroll the page.', 'Lists of the other windows.', [scrolls]),
  one('keys-and-text/words', 90, 'Words of a window are selected with the mouse and copied with Ctrl + C, and a double click takes one word, there and in a text box.', 'Selecting over the edge of what is in view.', [words, typed]),
  one('keys-and-text/cut-off', 60, 'A name that ends in dots shows whole on hover, one that fits shows nothing.', 'The other windows.', [cutOff])
])]
