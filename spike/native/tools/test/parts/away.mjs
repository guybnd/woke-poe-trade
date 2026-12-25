// With the game minimised or another program in front nothing of ours is on the screen, takes a click or has a
// key. By Windows' own word: what the app says of its places is asked too, but it draws nothing while it's hidden.
import { NotReached } from '../runner.mjs'
import { middle } from '../player.mjs'
import { sleep } from '../session.mjs'
import { names } from './trades-read.mjs'

/** The overlay's own key, as press names it and as another program hears it. */
export const KEY = 'Shift+Space', SPACE = '0x20'
const at = b => middle(b).map(Math.round).join(' ')

/** Whether the app has the overlay's key from Windows now. Nothing is pressed: taken by the test, it was free. */
export async function keyFree (p) {
  const told = await p.act(`take ${KEY}`)
  await p.give()
  return told === 'true'
}
/**
 * Before: the same questions with the overlay open and with the game in front have the other answer, so a wrong
 * one is seen. Leaves the overlay open. `corner`: the game's on the screen, where the app counts its places from.
 * The answer is where to look later: `[name, box]`, on the screen.
 */
export async function shown (p, finds, whole, [dx, dy]) {
  const there = ([x, y, w, h]) => [x + dx, y + dy, w, h]
  if (!await p.overlay(false)) throw new NotReached('the game is not in front')
  // Not taken from it just before it asks for it.
  await sleep(600)
  finds.check('with the game in front the overlay has its key from Windows', !await keyFree(p))
  const icon = p.places('dock').find(a => a[0].startsWith('icon '))
  if (!icon) throw new NotReached('the toolbar over the game has no icon')
  if (!await p.overlay(true) || !await p.wait(whole, 4000)) throw new NotReached("the overlay didn't open")
  await sleep(300)
  const spots = [['its window', there(whole())], [icon[0], there(icon[1])]]
  finds.check('the open overlay is a window on the screen', await p.act('ours') !== 'none')
  const on = await p.act(`hits ${at(spots[0][1])}`)
  finds.check('and gets a click', on.startsWith('ours'), on)
  return spots
}
/** Now, with the game out of the way. `other`: the test's own other program is in front, so keys can be pressed. */
export async function away (p, finds, name, whole, spots, other = false) {
  const none = async () => await p.act('ours') === 'none'
  finds.check(`${name}: no window is left on the screen`, await p.wait(none, 4000), await p.act('ours'))
  finds.check(`${name}: and the app says so of its places`, await p.wait(() => !whole() && !p.places('dock').length, 1000), names(p))
  finds.check(`${name}: the game isn't in front`, !await p.front())
  // The mouse goes there too: under it lies the window that takes the dock's clicks.
  for (const [what, box] of spots) {
    await p.act(`move ${at(box)}`)
    await sleep(300)
    const got = await p.act(`hits ${at(box)}`)
    finds.check(`${name}: a click where ${what} was isn't ours`, !got.startsWith('ours') && await none(), `${got}; ours: ${await p.act('ours')}`)
  }
  await p.act('move 5 5')
  finds.check(`${name}: the overlay's key is free for others`, await keyFree(p))
  if (!other) return
  p.mark()
  const before = (await p.act('other-got')).split(' ').filter(k => k === SPACE).length
  await p.key(KEY)
  await sleep(700)
  const got = await p.act('other-got')
  finds.check(`${name}: the overlay's key does nothing there`, !whole() && await none() && !p.since().some(l => /app: (hotkey |the overlay is open)/.test(l)), [await p.act('ours'), ...p.since().slice(-4)].join(' | '))
  finds.check(`${name}: and that program gets it, once`, got.split(' ').filter(k => k === SPACE).length === before + 1, got)
}
