// A press on empty screen with a menu open shuts the menu and nothing else; the next one leaves the overlay.
// In the price check, two tools' windows, the loot filter and on the toolbar. The made-up app: fake/menus.mjs.
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { sleep } from '../session.mjs'
import { CRAFT } from './craft-windows.mjs'
import { open as openFilter, withFilter } from './loot-filter.mjs'
import { MAP } from './map-mods.mjs'
import { mustCheck, without } from './settings-page.mjs'
import { O, mustWindow, names, spot } from './trades-read.mjs'
import { wants } from './windows.mjs'

/** The place on the screen that is farthest from all the app says it shows, and how far. What covers most of the screen is the ground itself. */
export function empty (boxes, { w, h }) {
  const near = boxes.filter(b => b[2] * b[3] < w * h * 0.8)
  let best = [null, -1]
  for (let x = 40; x < w - 40; x += 20) {
    for (let y = 40; y < h - 40; y += 20) {
      const far = Math.min(x, y, w - x, h - y, ...near.map(b => Math.hypot(Math.max(b[0] - x, 0, x - b[0] - b[2]), Math.max(b[1] - y, 0, y - b[1] - b[3]))))
      if (far > best[1]) best = [[x, y], far]
    }
  }
  return best
}

/** `stays`: what the menu is in; `opens` opens the menu, which goes by `menu`. `pinned`: what it's in stays over the game too. */
async function twice (p, finds, ctx, what, stays, menu, opens, pinned = false) {
  await opens()
  if (!await p.at(O, menu, 5000)) throw new NotReached(`${what}: its menu ${menu} didn't open. There: ${names(p)}`)
  await sleep(400)
  const [at, far] = empty([...p.places(O), ...p.places('dock')].map(a => a[1]), ctx.screen)
  if (far < 30) throw new NotReached(`${what}: no empty screen beside it, only ${Math.round(far)} pixels`)
  await p.got()
  await p.click(at)
  const shut = await p.gone(O, menu, 2000)
  // Long enough for the game to be back in front, had the overlay left too.
  await sleep(500)
  const there = !stays || p.place(O, stays), front = await p.front(), got = await p.got()
  const first = finds.check(`${what}: a press on empty screen shuts the menu`, shut, `at ${at}: ${names(p)}`)
  if (!finds.check(`${what}: and only the menu, the overlay stays open and in front`, there && !front, `${stays ? `${stays} is ${there ? 'there' : 'gone'}, ` : ''}the game is ${front ? '' : 'not '}in front`)) return
  finds.check(`${what}: the game gets nothing of that press`, !got, `it got "${got}"`)
  if (!first) return
  await p.click(at)
  finds.check(`${what}: the next press there shuts the overlay, and the game is in front`, await p.wait(() => p.front(), 3000) && (pinned ? !!await p.at(O, stays, 2000) : !stays || await p.gone(O, stays, 2000)), names(p))
  const late = await p.got()
  finds.check(`${what}: nor does it get the next one`, !late, `it got "${late}"`)
  await p.overlay(false)
}
const right = (p, b) => p.act(`right ${middle(b).map(Math.round).join(' ')}`)
async function inside (p, type, name) { const b = await spot(p, type, name, 5000); if (!b) throw new NotReached(`no ${name} in ${type}: ${names(p)}`); return b }

const beside = part('menu-on-empty-screen', 180, 'With a menu open in the price check, in Craft, in Map mods, in the loot filter or on the toolbar, a press on empty screen shuts only the menu: the overlay stays open and in front and the game gets no click. The next press there shuts the overlay, and the game is in front.', 'The menus of the other windows: the tests of crates/ui and crates/panel.', async (p, finds, ctx) => {
  const go = (...a) => twice(p, finds, ctx, ...a)
  await mustCheck(p, ctx, 'ring')
  await go('the list of leagues', 'close', 'league-menu', () => p.tap(O, 'league'))
  await mustCheck(p, ctx, 'ring')
  await go("a mod's menu", 'close', 'menu', async () => {
    const row = p.places(O).find(a => /^row-\d+$/.test(a[0]))
    if (!row) throw new NotReached(`the check has no mods: ${names(p)}`)
    await right(p, row[1])
  })
  // Pinned, it stays over the game, and its menus lie over all other windows.
  await mustCheck(p, ctx, 'ring')
  await p.tap(O, 'pin')
  await go('the list of leagues of a pinned check', 'close', 'league-menu', () => p.tap(O, 'league'), true)
  await p.overlay(true)
  await go('All tools over a pinned check', 'close', 'popup', () => p.tap(O, 'all-tools'), true)
  await p.overlay(true)
  await p.tap(O, 'close')
  if (!await p.gone(O, 'name')) throw new NotReached('the pinned check stays open')
  await p.overlay(false)
  await mustWindow(p, CRAFT, 'craft')
  await go('Craft', CRAFT, 'craft-types', async () => p.click(middle(await inside(p, CRAFT, 'craft-type'))))
  await shutTool(p, CRAFT)
  await mustWindow(p, MAP, 'map mods')
  await go('Map mods', MAP, 'rate', async () => right(p, await inside(p, MAP, 'rate-1')))
  await shutTool(p, MAP)
  // Its key is the game's to give.
  await p.overlay(false)
  await openFilter(p)
  await go('the loot filter', 'loot-filter', 'profiles', async () => p.click(middle(await inside(p, 'loot-filter', 'profile'))))
  await openFilter(p)
  await go("the loot filter's search", 'loot-filter', 'found', async () => { await p.click(middle(await inside(p, 'loot-filter', 'find'))); await p.act('type orb') })
  await shutTool(p, 'loot-filter')
  await go('All tools', 'all-tools', 'popup', () => p.tap(O, 'all-tools'))
  await p.overlay(true)
  await go("the toolbar's own menu", 'all-tools', 'popup', async () => { if (!await p.at(O, 'grip')) throw new NotReached(`the toolbar has no grip: ${names(p)}`); await right(p, p.place(O, 'grip')) })
}, { covers: [] })
/** The next window is looked at alone. Leaves the overlay open. */
async function shutTool (p, type) {
  await p.overlay(true)
  if (await spot(p, type, 'close', 2000)) { await p.click(middle(p.inside(O, p.place(O, type), 'close'))); await p.gone(O, type) }
  await sleep(200)
}

export default [{
  name: 'menus', page: true, start: 60000, parts: [beside],
  open: start(ctx => ({
    run: 'tools', title: `Woke menus ${ctx.game}`, saved: true, page: false,
    change: c => { c.woke.hints = without; wants(c, CRAFT, { wmTitle: 'Craft' }); wants(c, MAP, { wmTitle: 'Map mods' }); withFilter(c) }
  }))
}]
