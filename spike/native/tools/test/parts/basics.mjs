// The app as a player starts it, over PoE 2's stand-in: what only real Windows can show of it, in one start.
// What the app does with the keys, lines and hangs of a game is in game.mjs, in PoE 1. All else is tested off the
// screen, in the crates. A new part goes here only if no test of a crate can show it: ../WRITING-PARTS.md.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { cross, grown } from '../png.mjs'
import { PINK } from '../site.mjs'
import { sleep } from '../session.mjs'
import { LIB, moveWindow, siteIn, withSite } from './library-window.mjs'
import { without } from './settings-page.mjs'
import { O, names, shutWindow, spot, tapIn, whisper, windowOf } from './trades-read.mjs'
import { library, wants } from './windows.mjs'

const GAME = { 1: 'Path of Exile', 2: 'Path of Exile 2' }
const json = file => { try { return JSON.parse(fs.readFileSync(file, 'utf8')) } catch { return null } }
/** How often the app said so by the clock. */
const clock = (s, title) => s.log.filter(l => l.endsWith(`app: by the clock: ${title}`)).length

const ALREADY = 'Woke PoE Trade is already running'
const second = part('second-start', 30, 'A second start ends within 2 seconds, and the first goes on and says by the clock that it runs.', "Windows' own drawing of that note: its title is in the app's log.", async (p, finds, ctx, s) => {
  const none = clock(s, ALREADY), told = await p.second(), ms = Number(/^ended after (\d+) ms$/.exec(told)?.[1] ?? NaN)
  finds.check('the second one ends by itself within 2 s', ms <= 2000, told)
  finds.check('the first says that it runs, once', none === 0 && await p.wait(() => clock(s, ALREADY) === 1, 4000), `${clock(s, ALREADY)} times`)
})

const MINE = 'what I had copied'
const check = part('overlay-and-check', 65, "The overlay's key opens it over the game and shuts it, Escape too, and the game gets neither. Ctrl + D copies the item once, the price check comes with it, Escape gives the game the keyboard, and the clipboard has what it had, for who wants that. Letters typed with the mouse on the check look for a mod to add, and the game gets none. With that switched off a letter shuts the check.", 'The prices: nothing is searched here.', async (p, finds) => {
  await p.got()
  finds.check('the key opens the overlay', await p.overlay(true) && await p.at(O, 'all-tools'), names(p))
  finds.check('and shuts it', await p.overlay(false))
  await p.overlay(true)
  await p.key('Escape')
  finds.check('so does Escape', await p.wait(() => p.front(), 2000))
  const got = await p.got()
  finds.check('the game got none of those keys', !got, got)
  await p.key('K')
  await sleep(200)
  const key = await p.got()
  finds.check('but has the keyboard after them', /K/.test(key), key || 'nothing')

  if (await p.act(`clip ${MINE}`) !== 'true') throw new NotReached("the clipboard can't be set")
  await p.item('poe2/RareRingResLife.txt')
  await p.act('move 600 500')
  await p.key('Ctrl+D')
  finds.check('Ctrl + D opens a price check of the item', await p.at(O, 'bar', 6000) && p.place(O, 'filters'), names(p))
  const copied = await p.got()
  finds.check('the game was asked for the item once, and got nothing else', copied === 'Ctrl+C', copied || 'nothing')
  finds.check('the clipboard has what it had', await p.wait(async () => await p.act('clip') === MINE, 2000), 'something else')
  await p.key('Escape')
  finds.check('Escape gives the game the keyboard', await p.wait(() => p.front(), 2000))

  // Held until the mouse is on the check, as a player does it: then the check has the keyboard.
  await p.act('move 600 500')
  await p.act('down Ctrl')
  await p.key('D')
  const lines = await p.at(O, 'filters', 6000)
  if (lines) await p.act(`move ${middle(lines).map(Math.round).join(' ')}`)
  const ours = await p.wait(() => p.handed(), 3000)
  await p.act('up Ctrl')
  await sleep(200)
  await p.got()
  await p.act('type speed')
  finds.check('letters typed over the check open its list of mods', ours && await p.at(O, 'tip-add'), names(p))
  const typed = await p.got()
  finds.check('and none of them is the game\'s', !typed, typed)
  await p.key('Ctrl+A')
  await p.key('Ctrl+C')
  finds.check('its box has the word', await p.wait(async () => await p.act('clip') === 'speed', 2000), await p.act('clip'))
  await p.act('move 600 500')
  await p.act('move 5 5')
  await sleep(500)
  finds.check('the mouse off it leaves it open, the keyboard too', p.place(O, 'tip-add') && await p.handed(), names(p))
  await p.key('Escape')
  finds.check('Escape shuts the list and not the check', await p.gone(O, 'tip-add') && p.place(O, 'filters') && await p.handed(), names(p))
  await p.key('Escape')
  finds.check('and then the check', await p.wait(() => p.front(), 2000))
  await p.key('W')
  await sleep(200)
  const walks = await p.got()
  finds.check('the game has its letters again', /W/.test(walks), walks || 'nothing')

  // With "Type to Search Mods" off the keys lead out of the check.
  await p.act('move 600 500')
  await p.act('down Ctrl')
  await p.key('D')
  const again = await p.at(O, 'filters', 6000)
  if (again) await p.act(`move ${middle(again).map(Math.round).join(' ')}`)
  await p.wait(() => p.handed(), 3000)
  await p.act('up Ctrl')
  for (const name of ['look', 'fold-when', 'type-adds']) await p.tap(O, name)
  await sleep(300)
  await p.got()
  await p.key('W')
  finds.check('with the switch off a letter shuts the check, and the game has the keyboard', await p.wait(() => p.front(), 2000) && await p.gone(O, 'filters'), names(p))
  const first = await p.got()
  finds.check('which did not get that one letter', !first, first)
  await p.key('W')
  await sleep(200)
  const out = await p.got()
  finds.check('so the next one walks', /W/.test(out), out || 'nothing')
  const held = await p.act('held')
  finds.check('no key is stuck', !held, held)
})

const siteInTool = part('site-in-a-tool', 60, "A site in a tool shows in its window, goes along when that is dragged and leaves nothing behind, and a menu lies over it. It takes typing, and Escape and the overlay's key give the game the keyboard back from it.", 'The site is a made-up page at its own address.', async (p, finds, ctx) => {
  await p.overlay(true)
  await sleep(700)
  const clean = await p.shot('site-none'), { w, h } = ctx.screen, page = await withSite(p, ctx.game)
  try {
    // It goes down, not across: beside its list it's too wide to leave its place.
    await moveWindow(p, LIB, w * 0.05, h * 0.01)
    await p.act('move 5 5'); await sleep(300)
    const at = siteIn(await p.shot('site-there'))
    if (!finds.check('the site shows in its window', at && at[2] > w * 0.15, `at ${at}`)) return
    await moveWindow(p, LIB, w * 0.05, h * 0.17)
    await p.act('move 5 5'); await sleep(300)
    const moved = await p.shot('site-moved'), now = siteIn(moved)
    if (!finds.check('it moved, with its window', now && now[1] > at[1] + 50 && moved.share(grown(now, -8), PINK).share > 0.8, `${at} to ${now}`)) return
    const left = moved.changed(clean, at, [grown(windowOf(p, LIB), 60)])
    finds.check('nothing is left where it was', left.all > 5000 && left.share < 0.002, `${left.yes} of ${left.all} pixels are other than before it was there`)

    const bar = await spot(p, LIB, 'title')
    if (!bar) throw new NotReached('the window has no title bar')
    await p.act(`right ${Math.round(now[0] + 100)} ${Math.round(middle(bar)[1])}`)
    const menu = await p.at(O, 'menu', 2000)
    await sleep(300)
    if (finds.check("the window's menu opens on a right click", menu)) {
      const c = cross(menu, now), v = (await p.shot('site-menu')).share(grown(c, -6), PINK)
      finds.check('it lies over the site', v.all > 400 && v.share < 0.03, `${Math.round(v.share * 100)} % of ${c} is still the site`)
    }
    // The first shuts the menu alone.
    await p.key('Escape')
    for (const k of ['Escape', 'Shift+Space']) {
      await p.overlay(true)
      if (!await spot(p, LIB, 'beside')) throw new NotReached(`the site isn't there again. There: ${names(p)}`)
      await sleep(500)
      await p.click(middle(now))
      page.said.length = 0
      await p.act('type a')
      if (!finds.check(`the site has the keyboard before ${k}`, await p.wait(() => page.said.includes('key KeyA'), 2000), page.said.join(', '))) continue
      await p.key(k)
      finds.check(`${k} on the site goes back to the game`, await p.wait(() => p.front(), 2000))
    }
  } finally { page.shut() }
  await p.overlay(true)
  await tapIn(p, LIB, 'site-close')
  await shutWindow(p, LIB)
})

const offer = part('offer-heard', 30, "A whisper in the game's log is heard and has its icon over the game, with the overlay shut.", "What the app gives to Windows, not the speakers.", async (p, finds, ctx, s) => {
  const deaf = await p.act('sound 300') === 'none'
  p.mark()
  s.lines(whisper(ctx.game, 'Woke_test_buyer'))
  // On a PC without sound the app says that Windows took none: so it did try, at the whisper.
  if (deaf) finds.check('its sound is given to Windows, which has nothing to play it on', await p.wait(() => p.said("a sound couldn't be played"), 5000))
  else finds.check('it is heard within 5 s', await p.wait(async () => +await p.act('sound 200') > 2, 5000) === true)
  finds.check('Trades has its icon', await p.at('dock', 'icon trade'), p.places('dock').map(a => a[0]).join(', '))
})

const crash = part('crash', 60, 'After a crash the app starts again by itself, leaves one report that names the game, and the overlay opens and offers it.', "Report… isn't pressed: it would open GitHub.", async (p, finds, ctx, s) => {
  const dir = path.join(s.kept, 'crash-reports')
  const reports = () => (fs.existsSync(dir) ? fs.readdirSync(dir).filter(f => f.endsWith('.json') && f !== 'session.json').map(f => json(path.join(dir, f))).filter(Boolean) : [])
  if (reports().length) throw new NotReached('there are reports before anything broke')
  p.mark()
  if (await p.crash() !== 'true') throw new NotReached("the app's process couldn't be ended as by a fault")
  if (!finds.check('it starts again by itself', await p.wait(() => p.said('ready'), 20000))) return
  const all = reports()
  finds.check('one report of it, with the game', all.length === 1 && all[0].kind === 'process-gone' && all[0].game === `poe${ctx.game}`, all.map(r => `${r.kind} ${r.game}`).join(', ') || 'none')
  await sleep(1500)
  finds.check('the overlay opens and offers the report', await p.overlay(true) && await p.at(O, 'notice-crash', 6000), names(p))
})

const otherGame = part('other-game', 60, "The game closes with the app running on, and PoE 1 opens: the app finds it by its own window's name, though one name begins with the other, and its overlay and price check open over it.", 'Back to the first game.', async (p, finds) => {
  if (await p.act('leave') !== 'true') throw new NotReached("the stand-in's window didn't shut")
  await sleep(1000)
  finds.check('the app runs on', !p.session.over)
  const from = p.session.log.length
  p.mark()
  if (await p.act(`enter ${GAME[1]}`) !== 'true') throw new NotReached("the stand-in didn't open as PoE 1")
  if (!finds.check('the app finds PoE 1', await p.wait(() => p.session.log.slice(from).some(l => l.endsWith(`app: game: ${GAME[1]}`)), 8000))) return
  finds.check('and is ready for it', await p.wait(() => p.said('ready'), 20000))
  await sleep(1000)
  await p.item('items/rare-ring.txt')
  await p.act('move 600 500')
  await p.key('Ctrl+D')
  finds.check('Ctrl + D opens a price check there', await p.at(O, 'bar', 6000) && p.place(O, 'filters'), names(p))
  await p.key('Escape')
  finds.check('Escape gives the game the keyboard', await p.wait(() => p.front(), 2000))
})

export default [{
  name: 'basics', page: true, games: [2], start: 60000,
  open: start(() => ({ run: 'desktop', saved: true, prefs: { game: 'auto' }, change: c => { c.restoreClipboard = true; c.woke.hints = without; library(c); wants(c, 'woke-trade', { ping: true }) } })),
  parts: [second, check, siteInTool, offer, crash, otherGame]
}]
