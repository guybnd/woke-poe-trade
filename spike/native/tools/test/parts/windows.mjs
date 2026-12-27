// Today's other windows in the native app: sites inside a tool, All tools over
// them, the page's notes, keys, sound, and the game that goes and comes back.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, player } from '../player.mjs'
import { cross, grown } from '../png.mjs'
import { PINK } from '../site.mjs'
import { sleep } from '../session.mjs'
import { searchUp } from './ctrl-space.mjs'
import { LIB, filter, inRow, moveWindow, mustLibrary, rows, saved, siteIn, withSite } from './library-window.mjs'
import { withFilter } from './loot-filter.mjs'
import { SEARCHES, mustWindow, names, openWindow, says, shutWindow, spot, tapIn, windowOf, wordsIn } from './trades-read.mjs'

const TRADES = 'woke-trade', NET = 'woke-net-worth'
/** Whether this lies in the bar of that window. */
const inBar = ({ box, cross }, b) => { const [x, y] = middle(b); return x > box[0] && x < cross[0] && Math.abs(y - middle(cross)[1]) < 20 }
const show = v => JSON.stringify(v)
/** PoE 2's saved searches come a moment after its first start: here they are there at once. */
export const library = c => {
  const w = c.widgets.find(w => w.wmType === LIB)
  w.poe2 = { entries: [1, 2, 3].map(id => ({ id, hotkey: null, name: `Test ${id}`, text: `"test ${id}"`, category: 'Test', tags: [], notes: '' })), starters: true }
  Object.assign(w, { poe2Starters: true, poe2StartersMoved: true })
}

/** The keys a tool gives itself as it's added. One in the settings without them has none, and Alt + M, which checks a map without the tool, does nothing then. */
export const KEYS = {
  'woke-map-mods': { hotkey: 'Alt + M' },
  'woke-essence-scan': { hotkey: 'Alt + V' },
  'woke-runeshape-scan': { hotkey: 'Alt + J', scanHotkey: 'Alt + Q', carryHotkey: 'Alt + X', keysJX: true, resetHotkey: 'Ctrl + Alt + G' },
  'woke-loot-filter': { sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F', reloadHotkey: 'Ctrl + Alt + F', stricterHotkey: 'Alt + BracketRight', looserHotkey: 'Alt + BracketLeft' }
}
/** A tool with these settings. Where a new player has it nowhere yet it's added as one who has had it for a while: with its own keys, and shut. */
export const wants = (c, type, more) => {
  let w = c.widgets.find(w => w.wmType === type)
  if (!w) c.widgets.push(w = { wmId: Math.max(0, ...c.widgets.map(w => w.wmId)) + 1, wmType: type, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 30, y: 15 }, ...KEYS[type] })
  return Object.assign(w, more)
}
const traded = c => { library(c); wants(c, 'woke-trade', { ping: true }) }

const open = o => async ctx => {
  // The three test searches in both games: PoE 1's own list is a new player's.
  const own = o(ctx), change = c => { (own.change ?? library)(c); if (ctx.game === 1) { const w = c.widgets.find(w => w.wmType === LIB); w.entries = structuredClone(w.poe2.entries) } }
  return player(ctx, { run: 'tools', title: `Woke windows ${ctx.game}`, ...own, change })
}

/**
 * The Undo of the note about a removed search, or null: other notes can be up, each with an Undo.
 */
export function undoRemoved (p) {
  const z = p.ctx.screen.dpi / 96, mid = b => b[1] + b[3] / 2
  const note = p.places('overlay', 'words').find(w => /^Removed ["\d]/.test(w[0]))?.[1]
  return note && (p.places('overlay').filter(a => a[0] === 'button undo' && a[1][0] >= note[0] && a[1][0] < note[0] + 360 * z && Math.abs(mid(a[1]) - mid(note)) < 12 * z)[0]?.[1] ?? null)
}

const ROW = 'saved-2'
/** The library with a search of the start's in sight, which is then taken out by its bin. */
async function removed (p, s, id = 2) {
  const there = () => saved(s, p.ctx.game).some(e => e.id === id), row = `saved-${id}`
  if (!there()) throw new NotReached('no saved search to remove')
  await mustLibrary(p)
  await filter(p, `test ${id}`)
  await inRow(p, row, 'remove')
  if (!await p.wait(() => !there() && !rows(p).includes(row), 6000, 150)) throw new NotReached(`its bin doesn't take it out: ${rows(p).join(', ')}`)
  return there
}

const parts = [
  part('site-over', 90, 'A site inside a tool: dragged away with its window it leaves nothing where it was, and another window, a menu and a tooltip lie over it.', "The site is a made-up page at its own address. A trail in the middle of a drag isn't looked for, only what is left at the end.", async (p, finds, ctx, s) => {
    await p.overlay(true)
    await sleep(700)
    const clean = await p.shot('site-none'), { w, h } = ctx.screen
    const page = await withSite(p, ctx.game)
    try {
      // It goes down, not across: beside its list it's too wide to leave its place.
      await moveWindow(p, LIB, w * 0.05, h * 0.01)
      await p.act('move 5 5'); await sleep(300)
      const first = await p.shot('site-there'), at = siteIn(first)
      if (!finds.check('the site shows in its window', at && at[2] > w * 0.15 && first.share(grown(at, -8), PINK).share > 0.8, `at ${show(at)}`)) return
      await moveWindow(p, LIB, w * 0.05, h * 0.17)
      await p.act('move 5 5'); await sleep(300)
      const moved = await p.shot('site-moved'), now = siteIn(moved)
      if (!finds.check('it moved, with its window', now && now[1] > at[1] + 50 && moved.share(grown(now, -8), PINK).share > 0.8, `${show(at)} to ${show(now)}`)) return
      const left = moved.changed(clean, at, [grown(windowOf(p, LIB), 60)])
      finds.check('nothing is left where it was', left.all > 5000 && left.share < 0.002, `${left.yes} of ${left.all} pixels are other than before it was there`)

      const over = (name, box, pic) => {
        const c = cross(box, now), v = pic.share(grown(c, -6), PINK)
        if (v.all <= 400) return finds.unproven(`${name} wasn't over the site: ${show(box)}, ${show(now)}`)
        finds.check(`${name} lies over the site`, v.share < 0.03, `${Math.round(v.share * 100)} % of ${show(c)} is still the site`)
      }
      await mustWindow(p, TRADES, 'trades')
      const trades = await moveWindow(p, TRADES, now[0] + 60, now[1] + 60)
      await p.act('move 5 5'); await sleep(300)
      over('another window', trades, await p.shot('site-window'))
      await shutWindow(p, TRADES)
      const bar = await spot(p, LIB, 'title')
      await p.act(`right ${Math.round(now[0] + 100)} ${Math.round(middle(bar)[1])}`)
      const menu = await p.at('overlay', 'menu', 2000)
      await sleep(300)
      if (finds.check("the window's menu opens on a right click", menu)) over('the menu', menu, await p.shot('site-menu'))
      await p.key('Escape')
      await p.overlay(true)
      await sleep(300)
      const again = await spot(p, LIB, 'site-reload')
      if (!again) throw new NotReached("no button with a tooltip over the site")
      await p.act(`move ${middle(again).map(Math.round).join(' ')}`)
      const tip = await p.at('overlay', 'tip Load again', 3000)
      await sleep(300)
      if (finds.check('a tooltip comes over the site', tip)) over('the tooltip', tip, await p.shot('site-tooltip'))
      await p.act('move 5 5')
    } finally { page.shut() }
    await tapIn(p, LIB, 'site-close')
    await shutWindow(p, LIB)
  }),
  part('all-tools-over-tools', 60, 'All tools opened by its icon lies over a site in a tool that had the keyboard, takes typing, and opens what was typed.', '', async (p, finds, ctx) => {
    const page = await withSite(p, ctx.game)
    try {
      // Beside the toolbar: it is as wide as the screen allows, and over the toolbar a click would be its own.
      const bar = p.place('overlay', 'all-tools')
      await moveWindow(p, LIB, bar ? bar[0] * 2 + bar[2] : 30, 30)
      const at = siteIn(await p.shot('site-before'))
      if (!at) throw new NotReached("the site isn't drawn")
      await p.click([at[0] + at[2] - 60, at[1] + 60])
      finds.check('the site had the click', await p.wait(() => page.said.includes('click'), 2000), show(page.said))
      page.said.length = 0
      await p.tap('overlay', 'all-tools')
      const box = await p.at('overlay', 'popup', 2000)
      if (!box) throw new NotReached("All tools didn't open")
      const c = cross(box, at), v = (await p.shot('all-tools')).share(grown(c, -6), PINK)
      if (c[2] * c[3] > 4000) finds.check('it lies over the site', v.share < 0.03, `${Math.round(v.share * 100)} % of ${show(c)} is still the site`)
      else finds.unproven(`All tools and the site weren't at the same place: ${show(box)}, ${show(at)}`)
      await p.act('type trades')
      await sleep(400)
      await p.key('Enter')
      finds.check('what was typed opens', await spot(p, TRADES, 'close', 5000), p.places('overlay').map(a => a[0]).slice(0, 40).join(', '))
      finds.check('none of it went to the site', !page.said.some(l => l.startsWith('key')), show(page.said))
    } finally { page.shut() }
    if (await spot(p, TRADES, 'close', 500)) await shutWindow(p, TRADES)
    await tapIn(p, LIB, 'site-close')
    await shutWindow(p, LIB)
  }),
  part('window-gear', 60, "The gear on a tool's title bar opens Settings, also where the tool lies over another one.", "That Settings shows that tool's own page is only in the picture.", async (p, finds, ctx) => {
    // PoE 1's has a site in it, which is a window of its own over the overlay.
    await (ctx.game === 1 ? mustWindow(p, 'woke-challenges', 'challenges') : mustWindow(p, TRADES, 'trades'))
    await mustWindow(p, NET, 'net worth')
    const of = name => p.windows().find(w => w.name === name), gear = () => p.places('overlay').findLast(a => a[0] === 'settings' && a[1][2] < 200 && inBar(of(NET), a[1]))?.[1]
    const at = gear()
    if (!at) throw new NotReached(`no gear on Net worth's bar. There: ${names(p)}`)
    await p.click(middle(at))
    finds.check('one click opens Settings', await p.wait(() => of('settings'), 5000), `a click at ${middle(at).map(Math.round)}, open: ${p.tools().join(', ')}`)
    await p.keep('settings')
  }, { covers: [] }),
  part('undo-with-nothing-open', 60, 'A saved search is removed and its window, the last one, shut: Undo on the note brings it back, with the overlay open.', '', async (p, finds, ctx, s) => {
    const there = await removed(p, s)
    await shutWindow(p, LIB)
    finds.check('the overlay is still open', !await p.front())
    const undo = await p.wait(() => undoRemoved(p), 2500)
    await p.keep('undo-overlay')
    if (!finds.check('the note with Undo shows', undo, `the words there: ${show(p.places('overlay', 'words').map(w => w[0]).slice(0, 12))}`)) return
    await p.click(middle(undo))
    finds.check('it is back', await p.wait(there, 6000, 150), show(saved(s, ctx.game).map(e => e.name)))
    finds.check('the note goes', await p.wait(() => !p.places('overlay', 'words').some(w => /^Removed ["\d]/.test(w[0])), 2000))
  }),
  part('notes-over-the-game', 60, 'The same with the overlay shut: the note shows over the game, Undo works there, and the game gets no click.', '', async (p, finds, ctx, s) => {
    // The part before this one may have left it out.
    const id = saved(s, ctx.game).some(e => e.id === 2) ? 2 : 3
    const there = await removed(p, s, id)
    finds.check('the overlay shuts', await p.overlay(false))
    await p.got()
    const button = await p.wait(() => undoRemoved(p), 3000)
    await p.keep('undo-play')
    if (finds.check('the note with Undo shows over the game', button, `the words there: ${show(p.places('overlay', 'words').map(w => w[0]).slice(0, 12))}`)) {
      await p.click(middle(button))
      finds.check('it is back', await p.wait(there, 6000, 150), show(saved(s, ctx.game).map(e => e.name)))
      const got = await p.got()
      finds.check('the game got nothing, and stays in front', !got && await p.front(), got)
    }
    await mustLibrary(p)
    await shutWindow(p, LIB)
  }),
  part('hotkey-with-alt', 45, 'A field that waits for a hotkey takes Alt + O, and Escape only ends the waiting.', "The key itself isn't pressed in the game after that.", async (p, finds, ctx, s) => {
    const hotkey = () => saved(s, ctx.game).find(e => e.id === 1)?.hotkey ?? null, waits = () => says(p, LIB, 'Press a key')
    await mustLibrary(p)
    await filter(p, 'test 1')
    await inRow(p, 'saved-1', 'edit')
    await tapIn(p, LIB, 'entry-hotkey')
    finds.check('it waits for a key', await p.wait(waits, 2000), wordsIn(p, windowOf(p, LIB)).join(', '))
    await p.key('Alt+O')
    finds.check('a key ends the waiting', await p.wait(() => !waits(), 2000))
    await tapIn(p, LIB, 'form-save')
    finds.check('Alt + O is saved', await p.wait(() => hotkey() === 'Alt + O', 6000, 150), String(hotkey()))
    await inRow(p, 'saved-1', 'edit')
    await tapIn(p, LIB, 'entry-hotkey')
    if (!await p.wait(waits, 2000)) throw new NotReached("it doesn't wait for a key a second time")
    await p.key('Escape')
    finds.check('Escape ends the waiting, and the window and its form stay', await p.wait(() => !waits(), 2000) && !!windowOf(p, LIB) && !!await spot(p, LIB, 'form') && !await p.front())
    await tapIn(p, LIB, 'form-save')
    await sleep(1500)
    finds.check('with the key as it was', hotkey() === 'Alt + O', String(hotkey()))
    await shutWindow(p, LIB)
  }),
  part('f5-and-zoom-in-tools', 60, "With the keyboard in a tool, F5, Ctrl + R, Ctrl + F and zoom do nothing; copy, paste and a row's right click work.", '', async (p, finds, ctx) => {
    await mustLibrary(p)
    await filter(p, 'test 2')
    if (!await p.wait(() => show(rows(p)) === show([ROW]), 3000)) throw new NotReached(`the filter leaves ${rows(p).join(', ') || 'nothing'}`)
    const state = () => show([windowOf(p, LIB), rows(p), !!p.inside('overlay', windowOf(p, LIB) ?? [0, 0, 0, 0], 'filter')]), before = state(), was = await p.shot('before-keys')
    const { w, h } = ctx.screen, corner = [Math.round(w / 2), 0, w / 2 - 80, Math.round(h / 4)]
    for (const k of ['F5', 'Ctrl+R', 'Ctrl+Plus', 'Ctrl+Minus', 'Ctrl+F']) { await p.key(k); await sleep(700); finds.check(`${k} does nothing`, state() === before, `${before}, now ${state()}`) }
    await p.act('down Ctrl'); await p.act('wheel 120'); await p.act('wheel 120'); await p.act('up Ctrl')
    await sleep(500)
    finds.check('Ctrl + wheel does nothing', state() === before, `${before}, now ${state()}`)
    const bar = (await p.shot('after-keys')).changed(was, corner, [grown(windowOf(p, LIB), 30)])
    finds.check('and no bar of a browser is there', bar.all > 5000 && bar.share < 0.01, `${bar.yes} of ${bar.all} pixels changed`)
    if (await p.act('clip something else') !== 'true') throw new NotReached("the clipboard can't be set")
    await tapIn(p, LIB, 'filter')
    await p.key('Ctrl+A'); await p.key('Ctrl+C')
    finds.check('copy works, and the text is as it was typed', await p.wait(async () => await p.act('clip') === 'test 2', 1500), await p.act('clip'))
    await p.act('clip test 3')
    await p.key('Ctrl+A'); await p.key('Ctrl+V')
    finds.check('and so does paste', await p.wait(() => show(rows(p)) === show(['saved-3']), 2000), rows(p).join(', '))
    const row = await spot(p, LIB, 'saved-3')
    if (!row) throw new NotReached('no saved search to right-click')
    await p.act(`right ${middle(row).map(Math.round).join(' ')}`)
    finds.check("a right click opens the row's menu", await p.at('overlay', 'menu', 2000))
    await p.key('Escape')
    const got = await p.got()
    finds.check('the game got none of it', !got, got)
    await p.overlay(true)
    if (await spot(p, LIB, 'close', 1000)) await shutWindow(p, LIB)
  }),
  part('site-keys', 75, 'With the keyboard in a site: Escape, Ctrl + W and Shift + Space go back to the game, Ctrl + Space stays the site\'s own, as in today\'s app.', "The site is a made-up page at its own address.", async (p, finds, ctx) => {
    const page = await withSite(p, ctx.game)
    const inSite = async () => {
      if (!await p.overlay(true) || !await spot(p, LIB, 'beside', 3000)) return false
      await sleep(600)
      const at = siteIn(await p.shot('site-keys'))
      if (!at) return false
      await p.click(middle(at))
      page.said.length = 0
      await p.act('type a')
      return p.wait(() => page.said.includes('key KeyA'), 2000)
    }
    try {
      for (const k of ['Escape', 'Ctrl+W', 'Shift+Space']) {
        if (!finds.check(`the site has the keyboard before ${k}`, await inSite(), show(page.said))) continue
        await p.key(k)
        finds.check(`${k} on a site goes back to the game`, await p.wait(() => p.front(), 2000))
      }
      if (finds.check('the site has the keyboard before Ctrl+Space', await inSite(), show(page.said))) {
        await p.key('Ctrl+Space')
        finds.check('Ctrl+Space goes to the site', await p.wait(() => page.said.includes('key Ctrl+Space'), 2000), show(page.said))
        await sleep(700)
        finds.check('and opens nothing: no search, no All tools, and the overlay stays', !searchUp(p) && !p.place('overlay', 'popup') && windowOf(p, LIB) && !await p.front())
      }
    } finally { page.shut() }
    await p.overlay(true)
    if (await spot(p, LIB, 'close', 3000)) await shutWindow(p, LIB)
  })
]
/** Listens in short pieces for up to `long` ms: when the first sound came, and how loud. */
async function hears (p, long = 5000) {
  const from = Date.now()
  let first = null, top = 0
  while (Date.now() - from < long && (first === null || Date.now() - from < first + 700)) {
    const v = +await p.act('sound 200')
    if (v > 2 && first === null) first = Date.now() - from
    top = Math.max(top, v || 0)
  }
  return { first, top }
}
let buyers = 0
const buyer = () => `Woke_test_${String.fromCharCode(65 + buyers++ % 26)}${buyers}`
const whisper = who => `@From ${who}: Hi, I would like to buy your Headhunter Leather Belt listed for 5 divine in Standard (stash tab "Sale"; position: left 3, top 5)`
/** An offer's alert, which the app plays by itself: heard, and then no more. */
async function whispered (p, finds, s, name) {
  if ((await hears(p, 600)).first !== null) throw new NotReached('something of the app is playing already')
  s.lines(whisper(buyer()))
  const got = await hears(p)
  finds.check(`${name}: heard`, got.first !== null, got.first === null ? 'nothing in 5 s' : `after ${got.first} ms, ${got.top} of 1000`)
  const more = await hears(p, 4000)
  finds.check(`${name}: and no second time`, got.first !== null && more.first === null, `${more.first} ms, ${more.top} of 1000`)
}
const sounds = [
  part('tool-sounds', 60, 'A site is silent until it is clicked, and heard after.', "Measured as what the app's processes give to Windows, not at the speakers. The site is a made-up page at its own address. The tools' own sounds: alert-sounds.", async (p, finds, ctx, s) => {
    if (await p.act('sound 300') === 'none') throw new NotReached('this PC has nothing to play sound on')
    s.lines(whisper(buyer()))
    const own = await hears(p)
    finds.check("a tool's sound is heard, with nothing clicked yet", own.first !== null, `${own.first} ms, ${own.top} of 1000`)
    const page = await withSite(p, ctx.game, '#sound'), at = siteIn(await p.shot('site-sound'))
    if (!at) throw new NotReached("the site isn't drawn")
    finds.check('the site plays', await p.wait(() => page.said.includes('sound running'), 4000), show(page.said.slice(-3)))
    const muted = +await p.act('sound 1200')
    finds.check('but nobody hears it before a click', muted <= 1, `${muted} of 1000`)
    await p.click(middle(at))
    const loud = await hears(p)
    finds.check('and after a click it is heard', loud.first !== null, `${loud.first} ms, ${loud.top} of 1000`)
    page.shut()
    await tapIn(p, LIB, 'site-close')
    finds.check('and no more once the site is shut', await p.wait(async () => +await p.act('sound 400') <= 1, 5000))
    await shutWindow(p, LIB)
  })
]
/** Each with the page in another state. A run that hears nothing fails. */
const alarms = [
  part('price-alert', 20, 'A price alert of the page reaches the app.', '', async (p, finds) => {
    p.mark()
    await p.js("new Notification('Woke test item', { body: '5 div is at or above your 4 div alert' }); 0")
    finds.check('the app hears of it', await p.wait(() => p.said('price alert: Woke test item'), 2000))
    finds.unproven("a test start has no icon by the clock, so Windows shows nothing: the notification itself is by hand, and so is a price that crosses its limit")
  }),
  part('alert-sounds', 150, "The real alert of a whisper is heard within 5 s, once: on a fresh start, again after a pause, and with the tools' page at rest.", 'What the app gives to Windows, not the speakers. The sound of a live search: alert-live-search.', async (p, finds, ctx, s) => {
    if (await p.act('sound 300') === 'none') throw new NotReached('this PC has nothing to play sound on')
    await whispered(p, finds, s, 'the first after the start')
    // Windows lets go of a sound device after a while with nothing on it.
    await sleep(12000)
    await whispered(p, finds, s, 'after a pause')
    await mustLibrary(p)
    p.mark()
    await shutWindow(p, LIB)
    await p.overlay(false)
    if (!await p.wait(() => p.said('tools: none open, the browser window rests'), 8000)) throw new NotReached("the tools' page never went to rest")
    // After 30 s it gives back what memory it can.
    await sleep(33000)
    await whispered(p, finds, s, "with the tools' page at rest")
  }, { covers: [] }),
  part('alert-while-loading', 100, "A whisper written while the tools' page loads anew is heard once it is up, once, and the toolbar shows it: right after the page went, and a second later.", '', async (p, finds, ctx, s) => {
    if (await p.act('sound 300') === 'none') throw new NotReached('this PC has nothing to play sound on')
    for (const [name, after] of [['right after the page went', 150], ['a second later', 1050]]) {
      // The log has whole seconds: the page goes in the middle of one, so the first is in the same.
      await sleep(1400 - Date.now() % 1000)
      p.mark()
      await p.js('setTimeout(() => location.reload(), 50); 0')
      await sleep(after)
      s.lines(whisper(buyer()))
      const got = await hears(p, 15000)
      finds.check(`${name}: the page loaded anew`, p.said('tools: the page loads again'))
      finds.check(`${name}: it is heard`, got.first !== null, `${got.first} ms, ${got.top} of 1000`)
      finds.check(`${name}: the toolbar shows it`, await p.wait(() => p.place('dock', 'icon trade'), 5000), p.places('dock').map(a => a[0]).join(', '))
      const more = await hears(p, 4000)
      finds.check(`${name}: and no second time`, got.first !== null && more.first === null, `${more.first} ms, ${more.top} of 1000`)
    }
  }, { covers: [] })
]
const goes = [
  part('game-closes', 90, 'The game closes with a tool open: the app stays, and the same game again has the tool with what was in it.', '', async (p, finds) => {
    await mustLibrary(p)
    await filter(p, 'test 2')
    if (!await p.wait(() => show(rows(p)) === show([ROW]), 3000)) throw new NotReached(`the filter leaves ${rows(p).join(', ') || 'nothing'}`)
    p.mark()
    if (await p.act('leave') !== 'true') throw new NotReached("the stand-in's window didn't shut")
    await sleep(2500)
    finds.check('no tool shows without a game', !p.tools().length, p.tools().join(', '))
    finds.check('the app runs on', !p.session.over)
    await p.act(`enter Woke windows ${p.ctx.game}`)
    finds.check('the app finds the game again', await p.wait(() => p.said(`game: Woke windows ${p.ctx.game}`), 8000))
    await sleep(2500)
    finds.check('the overlay opens over it', await p.overlay(true))
    finds.check('the tool opens', await openWindow(p, LIB, 'regex library'), p.places('overlay').map(a => a[0]).slice(0, 40).join(', '))
    finds.check('with what was typed in it', await p.wait(() => show(rows(p)) === show([ROW]), 3000), rows(p).join(', '))
    await shutWindow(p, LIB)
  }),
  part('game-switch', 90, "The game closes and the other one starts: the tools are the other game's.", 'Back to the first game.', async (p, finds) => {
    const to = 3 - p.ctx.game, [type, name] = to === 2 ? ['woke-runeshape-scan', 'expedition solver'] : ['woke-wickerman', 'wickerman']
    await mustLibrary(p)
    p.mark()
    if (await p.act('leave') !== 'true') throw new NotReached("the stand-in's window didn't shut")
    await sleep(1500)
    await p.act(`enter Woke windows ${to}`)
    if (!finds.check(`the app finds PoE ${to}`, await p.wait(() => p.said(`game: Woke windows ${to}`), 8000))) return
    finds.check('and is ready for it', await p.wait(() => p.said('ready'), 30000))
    await sleep(3000)
    finds.check(`${name}, only in PoE ${to}, opens`, await openWindow(p, type, name), p.places('overlay').map(a => a[0]).slice(0, 40).join(', '))
    await p.keep('other-game')
  })
]

// ---- what was left open ----

const LOOT = 'loot-filter', SETS = 'settings'
/** Those of `types` on the overlay, the lowest first. */
const lying = (p, types) => p.places('overlay').map(a => a[0]).filter(n => types.includes(n))
const leftOpen = [
  part('windows-left-open', 150, 'Windows left open are there again after a restart, where they were and one over the other as they lay: with the overlay, never with a price check. One that was shut stays shut, and so does Settings.', '', async (p, finds, ctx) => {
    const left = [LIB, TRADES, LOOT], where = p => left.map(t => p.place('overlay', t)?.map(Math.round))
    await mustWindow(p, SEARCHES, 'trade searches')
    await shutWindow(p, SEARCHES)
    await mustWindow(p, TRADES, 'trades')
    // Clear of the loot filter's, which comes in the middle, and below the toolbar.
    await moveWindow(p, TRADES, 4, ctx.screen.h * 0.65)
    await mustWindow(p, LIB, 'regex library')
    await openWindow(p, 'woke-loot-filter', 'loot filter')
    if (!await p.at('overlay', LOOT, 8000)) throw new NotReached("the loot filter's window didn't open")
    // Pressed last, it lies over the loot filter's.
    await moveWindow(p, LIB, 340, 260)
    const at = where(p), order = lying(p, left)
    if (order.at(-1) !== LIB || order.length < 3) throw new NotReached(`they lie as ${order.join(', ')}`)
    await p.keep('before')
    await openWindow(p, SETS, 'settings')
    const alone = p.tools().includes(SETS)

    const q = await ctx.again()
    await sleep(3000)
    await q.item(ctx.game === 1 ? 'items/rare-ring.txt' : 'poe2/RareRingResLife.txt')
    await q.act('move 600 500')
    await q.key('Ctrl+D')
    finds.check('a price check comes first', await q.at('overlay', 'bar', 10000), names(q))
    await sleep(1000)
    finds.check('without them', !lying(q, [...left, SEARCHES, SETS]).length, lying(q, [...left, SEARCHES, SETS]).join(', '))
    await q.keep('check')
    await q.act('move 5 5')
    for (let i = 0; i < 4 && !await q.front(); i++) { await q.key('Escape'); await sleep(400) }
    if (!await q.overlay(true)) throw new NotReached("the overlay doesn't open")
    finds.check('with the overlay they are there again', await q.wait(() => lying(q, left).length === 3, 5000), names(q))
    await sleep(600)
    finds.check('where they were', show(where(q)) === show(at), `${show(where(q))} for ${show(at)}`)
    finds.check('one over the other as they lay', show(lying(q, left)) === show(order), `${lying(q, left).join(', ')} for ${order.join(', ')}`)
    finds.check('what was shut is shut', !q.place('overlay', SEARCHES))
    if (alone) finds.check('and Settings', !q.tools().includes(SETS), q.tools().join(', '))
    await q.keep('after')
    finds.check('one press on its cross shuts the one in front', await shutWindow(q, LIB))
    finds.check('and the one that lies lowest', await shutWindow(q, TRADES))
    const again = await ctx.again()
    await again.overlay(true)
    finds.check('shut, they stay shut, and the filter is there by itself', await again.at('overlay', LOOT, 5000) && !lying(again, [LIB, TRADES]).length, again.tools().join(', '))
  }, { covers: [] })
]

/** The alarms ask the page of today's app: what would sound from it. */
export default [
  { name: 'windows', page: true, start: 90000, open: open(() => ({})), parts },
  { name: 'sounds', page: true, start: 90000, open: open(() => ({ change: traded })), parts: sounds },
  { name: 'alarms', page: true, start: 90000, open: open(() => ({ page: true, change: traded })), parts: alarms },
  { name: 'left-open', page: true, start: 90000, open: open(() => ({ change: c => { traded(c); withFilter(c) } })), parts: leftOpen },
  { name: 'game-goes', page: true, start: 90000, open: open(ctx => ({ also: [`Woke windows ${3 - ctx.game}`] })), parts: goes }
]
