// Today's other windows in the native app: sites inside a tool, All tools over
// them, the page's notes, keys, sound, and the game that goes and comes back.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, player } from '../player.mjs'
import { cross, grown } from '../png.mjs'
import { PINK, site } from '../site.mjs'
import { sleep } from '../session.mjs'
import { searchUp } from './ctrl-space.mjs'

const LIB = 'woke-regex-library', RE = 'woke-poe-re'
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
  'woke-runeshape-scan': { scanHotkey: 'Alt + Q', carryHotkey: 'Alt + U', resetHotkey: 'Ctrl + Alt + G' },
  'woke-loot-filter': { sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F', reloadHotkey: 'Ctrl + Alt + F', stricterHotkey: 'Alt + BracketRight', looserHotkey: 'Alt + BracketLeft' }
}
/** A tool with these settings. Where a new player has it nowhere yet it's added as one who has had it for a while: with its own keys, and shut. */
export const wants = (c, type, more) => {
  let w = c.widgets.find(w => w.wmType === type)
  if (!w) c.widgets.push(w = { wmId: Math.max(0, ...c.widgets.map(w => w.wmId)) + 1, wmType: type, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 30, y: 15 }, ...KEYS[type] })
  return Object.assign(w, more)
}
const traded = c => { library(c); wants(c, 'woke-trade', { ping: true }) }
const hits = c => { library(c); wants(c, 'woke-stacked-decks', { hitDiv: 1, hitPopup: true, hitSound: true }) }

const open = o => async ctx => {
  const own = await site()
  try {
    const s = await player(ctx, { run: 'tools', title: `Woke windows ${ctx.game}`, change: library, ...o(ctx) })
    s.site = own
    s.lines = (...said) => ctx.logged(s.kept, ctx.game, said)
    const after = s.after
    s.after = () => { own.shut(); after() }
    return s
  } catch (e) { own.shut(); throw e }
}

/**
 * The Undo of the note about a removed search, or null: other notes can be up, each with an Undo. This is of a note the app draws:
 * over the game, and with the overlay open while no tool of the page is. With one open the page draws it: `undoOnPage`.
 */
export function undoRemoved (p) {
  const z = p.ctx.screen.dpi / 96, mid = b => b[1] + b[3] / 2
  const note = p.places('overlay', 'words').find(w => /^Removed ["\d]/.test(w[0]))?.[1]
  return note && (p.places('overlay').filter(a => a[0] === 'button undo' && a[1][0] >= note[0] && a[1][0] < note[0] + 360 * z && Math.abs(mid(a[1]) - mid(note)) < 12 * z)[0]?.[1] ?? null)
}
export const undoOnPage = p => p.js(`(() => { const note = [...document.querySelectorAll('[role="status"]')].find(e => /^Removed ["\\d]/.test(e.innerText.trim())), b = [...(note?.querySelectorAll('button') ?? [])].find(b => b.textContent.trim() === 'Undo'), r = b?.getBoundingClientRect(), z = devicePixelRatio; return r?.width ? [r.x * z, r.y * z, r.width * z, r.height * z].map(Math.round) : null })()`)

/** The regex site's window, with the page of this PC in it; where the site is, in real pixels. */
async function withSite (p, s, hash = '') {
  await p.must(LIB, 'regex library')
  if (!await p.shows(RE)) await p.press('[data-qa="regex-poe-re"]', LIB)
  if (!await p.wait(() => p.shows(RE), 5000)) throw new NotReached("the site's window didn't open")
  await sleep(700)
  s.site.said.length = 0
  await p.js(`document.querySelector('[data-wm-type="${RE}"] webview').src = ${show(s.site.url + hash)}; 0`)
  if (!await p.wait(() => s.site.said.includes('up'), 10000)) throw new NotReached('the page of this PC never came up in the site')
  await sleep(500)
  return p.box('webview', RE)
}
const alone = async p => { await p.js(`[...document.querySelectorAll('[data-wm-type="${LIB}"] button')].find(b => /^(close|hide)/i.test(b.title || b.getAttribute('aria-label') || ''))?.click()`); await sleep(500) }

const parts = [
  part('site-over', 90, 'A site inside a tool: dragged away it leaves nothing where it was, and a window, a menu and a tooltip lie over it.', "The site is a page of this PC. A trail in the middle of a drag isn't looked for, only what is left at the end.", async (p, finds, ctx, s) => {
    await p.overlay(true)
    await sleep(700)
    const clean = await p.shot('site-none')
    let at = await withSite(p, s)
    await alone(p)
    const { w, h } = ctx.screen
    // Its first place well inside, so that a drag has room.
    await p.moveTo(RE, w * 0.08, h * 0.04)
    at = await p.box('webview', RE)
    const first = await p.shot('site-there'), pink = first.share(grown(at, -8), PINK).share
    if (!finds.check('the site shows in its window', pink > 0.8, `${Math.round(pink * 100)} % of its place, at ${show(at)}`)) return
    await p.moveTo(RE, w * 0.24, h * 0.14)
    const now = await p.box('webview', RE), moved = await p.shot('site-moved'), window = grown(await p.js(`(() => { const e = [...document.querySelectorAll('[data-wm-type="${RE}"] *')].find(e => e.getBoundingClientRect().width > 200).getBoundingClientRect(), z = devicePixelRatio; return [e.x * z, e.y * z, e.width * z, e.height * z].map(Math.round) })()`), 60)
    finds.check('it moved, with its window', now[0] > at[0] + 50 && moved.share(grown(now, -8), PINK).share > 0.8, `${show(at)} to ${show(now)}`)
    const left = moved.changed(clean, at, [window])
    finds.check('nothing is left where it was', left.all > 5000 && left.share < 0.002, `${left.yes} of ${left.all} pixels are other than before it was there`)

    await p.must(LIB, 'regex library')
    await p.moveTo(LIB, now[0] + 60, now[1] + 60)
    const over = async (name, box, pic) => { const c = cross(box, now), v = pic.share(grown(c, -6), PINK); finds.check(`${name} lies over the site`, v.all > 400 && v.share < 0.03, `${Math.round(v.share * 100)} % of ${show(c)} is still the site`) }
    const lib = await p.js(`(() => { const e = document.querySelector('[data-wm-type="${LIB}"] .w-surface')?.getBoundingClientRect(), z = devicePixelRatio; return e && [e.x * z, e.y * z, e.width * z, e.height * z].map(Math.round) })()`)
    if (lib) await over('another window', lib, await p.shot('site-window')); else throw new NotReached("the library's window has no box")
    await alone(p)
    const bar = await p.box('[data-widget-drag]', RE)
    await p.act(`right ${bar[0] + 90} ${bar[1] + Math.round(bar[3] / 2)}`)
    const menu = await p.wait(() => p.box('[role="menu"]'), 2000)
    await sleep(300)
    if (finds.check("the window's menu opens on a right click", menu)) await over('the menu', menu, await p.shot('site-menu'))
    await p.key('Escape')
    await p.overlay(true)
    await sleep(300)
    const again = await p.box('button[title="Reload"]', RE)
    if (!again) throw new NotReached('no button with a tooltip on the title bar')
    await p.act(`move ${middle(again).map(Math.round).join(' ')}`)
    await sleep(900)
    const tip = await p.js(`(() => { const e = [...document.body.children, ...document.querySelectorAll('#overlay-window > *')].find(e => getComputedStyle(e).position === 'fixed' && getComputedStyle(e).zIndex === '1002' && e.getBoundingClientRect().width > 8 && e.textContent.includes('Reload')); if (!e) return null; const r = e.getBoundingClientRect(), z = devicePixelRatio; return [r.x * z, r.y * z, r.width * z, r.height * z].map(Math.round) })()`)
    if (finds.check('a tooltip comes on the title bar', tip)) await over('the tooltip', tip, await p.shot('site-tooltip'))
    await p.act('move 5 5')
  }),
  part('all-tools-over-tools', 60, 'All tools opened by its icon lies over a site in a tool that had the keyboard, takes typing, and opens what was typed.', 'Its icon is clicked at a fixed place of a new player\'s bar.', async (p, finds, ctx, s) => {
    await withSite(p, s)
    await alone(p)
    await p.moveTo(RE, 30, 30)
    const at = await p.box('webview', RE)
    await p.click([at[0] + at[2] - 60, at[1] + 60])
    finds.check('the site had the click', await p.wait(() => s.site.said.includes('click'), 2000), show(s.site.said))
    s.site.said.length = 0
    await p.allTools()
    const box = await p.wait(() => p.place('overlay', 'popup'), 1500)
    if (box) {
      const c = cross(box, at), v = (await p.shot('all-tools')).share(grown(c, -6), PINK)
      if (c[2] * c[3] > 4000) finds.check('it lies over the site', v.share < 0.03, `${Math.round(v.share * 100)} % of ${show(c)} is still the site`)
      else finds.unproven(`All tools and the site weren't at the same place: ${show(box)}, ${show(at)}`)
    } else finds.unproven("this build doesn't say where All tools is, so whether it lay over the site is only in the picture")
    await p.act('type regex library')
    await sleep(400)
    await p.key('Enter')
    finds.check('what was typed opens', await p.wait(() => p.shows(LIB), 5000))
    finds.check('none of it went to the site', !s.site.said.some(l => l.startsWith('key')), show(s.site.said))
  }),
  part('undo-with-nothing-open', 60, 'A saved search is removed and its window, the last one, shut: Undo on the note brings it back, with the overlay open.', '', async (p, finds) => {
    await p.must(LIB, 'regex library')
    const rows = () => p.js(`document.querySelectorAll('[data-wm-type="${LIB}"] [data-qa="regex-remove"]').length`)
    const had = await rows()
    if (!had) throw new NotReached('no saved search to remove')
    await p.js(`document.querySelector('[data-wm-type="${LIB}"] [data-qa="regex-remove"]').click()`)
    finds.check('one is gone', await p.wait(async () => await rows() === had - 1, 2000), `${had}, then ${await rows()}`)
    await alone(p)
    finds.check('the overlay is still open', !await p.front())
    const undo = await p.wait(() => undoRemoved(p), 2500)
    await p.keep('undo-overlay')
    if (!undo) {
      if (!p.session.log.some(l => l.includes('app: overlay where'))) throw new NotReached("this build doesn't say where the note's Undo is")
      return finds.check('the note with Undo shows', false, `the words there: ${show(p.places('overlay', 'words').map(w => w[0]).slice(0, 12))}`)
    }
    await p.click(middle(undo))
    finds.check('it is back', await p.wait(async () => await rows() === had, 3000), `${had}, now ${await rows()}`)
    finds.check('the note goes', await p.wait(() => !p.places('overlay', 'words').some(w => /^Removed ["\d]/.test(w[0])), 2000))
  }),
  part('notes-over-the-game', 60, 'The same with the overlay shut: the note shows over the game, Undo works there, and the game gets no click.', '', async (p, finds) => {
    await p.must(LIB, 'regex library')
    const rows = () => p.js(`document.querySelectorAll('[data-wm-type="${LIB}"] [data-qa="regex-remove"]').length`)
    const had = await rows()
    if (!had) throw new NotReached('no saved search to remove')
    await p.js(`document.querySelector('[data-wm-type="${LIB}"] [data-qa="regex-remove"]').click()`)
    await p.wait(async () => await rows() === had - 1, 2000)
    finds.check('the overlay shuts', await p.overlay(false))
    await p.got()
    const button = await p.wait(() => undoRemoved(p), 3000)
    await p.keep('undo-play')
    if (!button) return finds.check('the note with Undo shows over the game', false, `the words there: ${show(p.places('overlay', 'words').map(w => w[0]).slice(0, 12))}`)
    await p.click(middle(button))
    finds.check('it is back', await p.wait(async () => await rows() === had, 3000), `${had}, now ${await rows()}`)
    const got = await p.got()
    finds.check('the game got nothing, and stays in front', !got && await p.front(), got)
  }),
  part('hotkey-with-alt', 45, 'A field that waits for a hotkey takes Alt + J, and Escape only ends the waiting.', "The key itself isn't pressed in the game after that.", async (p, finds) => {
    await p.must(LIB, 'regex library')
    await p.js(`document.querySelector('[data-wm-type="${LIB}"] [data-qa="regex-edit"]').click()`)
    const cell = 'button[title="Click, then press a key"]', words = () => p.js(`(document.querySelector('[data-wm-type="${LIB}"] [data-qa="regex-entry-form"] ${cell}')?.textContent ?? '').replace(/\\s+/g, ' ').trim()`)
    await p.press(cell, LIB)
    finds.check('it waits for a key', await p.wait(() => p.box('[data-takes-hotkey="all"]', LIB), 2000))
    await p.key('Alt+J')
    // Under the mouse a button has no title: the page's own tooltip takes it.
    await p.act('move 5 5')
    await sleep(400)
    const now = await words()
    finds.check('Alt + J is in it', /Alt/.test(now) && /J/.test(now), now)
    await p.press(cell, LIB)
    await p.key('Escape')
    await p.act('move 5 5')
    await sleep(400)
    finds.check('Escape leaves the key as it was, and the window open', await words() === now && await p.shows(LIB) && !await p.front(), await words())
    await p.js(`document.querySelector('[data-wm-type="${LIB}"] [data-qa="regex-cancel"]').click()`)
  }),
  part('f5-and-zoom-in-tools', 60, "With the keyboard in a tool, F5, Ctrl + R, Ctrl + F and zoom do nothing; copy, paste and a row's right click work.", '', async (p, finds) => {
    await p.must(LIB, 'regex library')
    const box = await p.press('input', LIB)
    const text = () => p.js('document.activeElement?.value ?? null'), state = () => p.js('JSON.stringify([window.__stays === 1, devicePixelRatio, innerWidth])')
    await p.js('window.__stays = 1; 0')
    const before = await state()
    await p.act('type abc')
    for (const k of ['F5', 'Ctrl+R', 'Ctrl+Plus', 'Ctrl+Minus']) { await p.key(k); await sleep(700); finds.check(`${k} does nothing`, await state() === before && await text() === 'abc', `${before}, now ${await state()}, ${await text()}`) }
    await p.act('down Ctrl'); await p.act('wheel 120'); await p.act('wheel 120'); await p.act('up Ctrl')
    await sleep(500)
    finds.check('Ctrl + wheel does nothing', await state() === before, `${before}, now ${await state()}`)
    const was = await p.shot('before-find')
    await p.key('Ctrl+F')
    await sleep(700)
    const { w, h } = p.ctx.screen, bar = (await p.shot('after-find')).changed(was, [Math.round(w / 2), 0, w / 2 - 80, Math.round(h / 4)], [grown(box, 30)])
    finds.check('Ctrl + F opens no bar of the browser', bar.share < 0.01, `${bar.yes} pixels changed`)
    await p.click(middle(box))
    await p.key('Ctrl+A'); await p.key('Ctrl+C'); await p.key('End'); await p.key('Ctrl+V')
    finds.check('copy and paste work', await p.wait(async () => await text() === 'abcabc', 1500), await text())
    await p.key('Ctrl+A'); await p.key('Delete')
    await sleep(400)
    const row = await p.box('[data-qa="regex-remove"]', LIB) ?? await p.box('.w-icon-btn[title="Copy to clipboard"]', LIB)
    if (!row) throw new NotReached('no saved search to right-click')
    await p.act(`right ${row[0] - 160} ${Math.round(row[1] + row[3] / 2)}`)
    finds.check("a right click opens the row's menu", await p.wait(() => p.box('[role="menu"]'), 2000))
    await p.key('Escape')
    const got = await p.got()
    finds.check('the game got none of it', !got, got)
  }),
  part('site-keys', 75, 'With the keyboard in a site: Escape, Ctrl + W and Shift + Space go back to the game, Ctrl + Space stays the site\'s own, as in today\'s app.', "The site is a page of this PC, not one of the internet's.", async (p, finds, ctx, s) => {
    const at = await withSite(p, s)
    await alone(p)
    const inSite = async () => {
      if (!await p.overlay(true) || !await p.wait(() => p.shows(RE), 3000)) return false
      await sleep(400)
      const b = await p.box('webview', RE) ?? at
      await p.click(middle(b))
      s.site.said.length = 0
      await p.act('type a')
      return p.wait(() => s.site.said.includes('key KeyA'), 2000)
    }
    for (const k of ['Escape', 'Ctrl+W', 'Shift+Space']) {
      if (!finds.check(`the site has the keyboard before ${k}`, await inSite(), show(s.site.said))) continue
      await p.key(k)
      finds.check(`${k} on a site goes back to the game`, await p.wait(() => p.front(), 2000))
    }
    if (finds.check('the site has the keyboard before Ctrl+Space', await inSite(), show(s.site.said))) {
      await p.key('Ctrl+Space')
      finds.check('Ctrl+Space goes to the site', await p.wait(() => s.site.said.includes('key Ctrl+Space'), 2000), show(s.site.said))
      await sleep(700)
      finds.check('and opens nothing: no search, no All tools, and the overlay stays', !searchUp(p) && !p.place('overlay', 'popup') && await p.shows(RE) && !await p.front())
      await p.key('Escape')
      await sleep(400)
    }
  }),
  part('price-alert', 20, 'A price alert of the page reaches the app.', '', async (p, finds) => {
    p.mark()
    await p.js("new Notification('Woke test item', { body: '5 div is at or above your 4 div alert' }); 0")
    finds.check('the app hears of it', await p.wait(() => p.said('price alert: Woke test item'), 2000))
    finds.unproven("a test start has no icon by the clock, so Windows shows nothing: the notification itself is by hand, and so is a price that crosses its limit")
  })
]
/** What the page's sounds do, written down by the page: made, playing, closed. */
const EAR = `(() => {
  if (window.__ear) return 0
  window.__ear = []
  const Real = window.AudioContext
  window.AudioContext = class extends Real {
    constructor (...a) {
      super(...a)
      const own = { made: Date.now(), runs: null, moves: null, notes: 0, ctx: this }
      window.__ear.push(own)
      const look = () => { if (this.state === 'running') own.runs ??= Date.now(); if (this.currentTime > 0) own.moves ??= Date.now(); if (this.state !== 'closed' && Date.now() - own.made < 12000) setTimeout(look, 20) }
      look()
    }
    createOscillator () { const own = window.__ear.find(e => e.ctx === this); if (own) own.notes++; return super.createOscillator() }
  }
  return 1 })()`
const heardBy = p => p.js(`(window.__ear ?? []).map(e => \`made, running after \${e.runs === null ? 'never' : e.runs - e.made + ' ms'}, clock after \${e.moves === null ? 'never' : e.moves - e.made + ' ms'}, \${e.notes} notes, now \${e.ctx.state} at \${e.ctx.currentTime.toFixed(2)} s\`)`)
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
/** The page's own words are in the app's file, not among the lines `said` looks through. */
const unplayed = s => fs.readdirSync(s.kept).filter(n => n.startsWith('native-log')).reduce((n, f) => n + fs.readFileSync(path.join(s.kept, f), 'utf8').split('alert sound not played').length - 1, 0)
/** An offer's alert, which the app plays by itself: heard, and then no more. */
async function whispered (p, finds, s, name) {
  if ((await hears(p, 600)).first !== null) throw new NotReached('something of the app is playing already')
  s.lines(whisper(buyer()))
  const got = await hears(p)
  finds.check(`${name}: heard`, got.first !== null, got.first === null ? 'nothing in 5 s' : `after ${got.first} ms, ${got.top} of 1000`)
  const more = await hears(p, 4000)
  finds.check(`${name}: and no second time`, got.first !== null && more.first === null, `${more.first} ms, ${more.top} of 1000`)
}
/** The tool's own alert, by a line of the game's log. Late and lost are told apart by the page's own word. */
async function alerts (p, finds, s, name, line) {
  await p.js(EAR)
  await p.js('window.__ear.length = 0; 0')
  if ((await hears(p, 600)).first !== null) throw new NotReached('something of the app is playing already')
  p.mark()
  const was = unplayed(s)
  s.lines(line)
  const got = await hears(p), said = await heardBy(p)
  finds.check(`${name}: heard`, got.first !== null, `${got.first === null ? 'nothing in 5 s' : `after ${got.first} ms, ${got.top} of 1000`}; the page: ${show(said)}${unplayed(s) > was ? '; the log says it was not played' : ''}`)
  await sleep(1500)
  const after = await heardBy(p) ?? []
  finds.check(`${name}: one sound, closed after`, after.length > 0 && after.every(l => l.includes('now closed')) && after.filter(l => !l.includes(' 0 notes')).length === 1, show(after))
}
const sounds = [
  part('tool-sounds', 60, 'A site is silent until it is clicked, and heard after.', "Measured as what the app's processes give to Windows, not at the speakers. The site is a page of this PC. The tools' own sounds: alert-sounds.", async (p, finds, ctx, s) => {
    if (await p.act('sound 300') === 'none') throw new NotReached('this PC has nothing to play sound on')
    s.lines(whisper(buyer()))
    const own = await hears(p)
    finds.check("a tool's sound is heard, with nothing clicked yet", own.first !== null, `${own.first} ms, ${own.top} of 1000`)
    const at = await withSite(p, s, '#sound')
    await alone(p)
    finds.check('the site plays', await p.wait(() => s.site.said.includes('sound running'), 4000), show(s.site.said.slice(-3)))
    const muted = +await p.act('sound 1200')
    finds.check('but nobody hears it before a click', muted <= 1, `${muted} of 1000`)
    await p.click(middle(at))
    const loud = await hears(p)
    finds.check('and after a click it is heard', loud.first !== null, `${loud.first} ms, ${loud.top} of 1000`)
    await p.js(`document.querySelector('[data-wm-type="${RE}"] webview').src = 'about:blank'; 0`)
    await sleep(300)
  })
]
/** Each with the page in another state. A run that hears nothing fails. */
const alarms = [
  part('alert-sounds', 150, "The real alert of a whisper is heard within 5 s, once: on a fresh start, again after a pause, and with the tools' page at rest.", 'What the app gives to Windows, not the speakers. The sound of a live search: alert-live-search.', async (p, finds, ctx, s) => {
    if (await p.act('sound 300') === 'none') throw new NotReached('this PC has nothing to play sound on')
    await whispered(p, finds, s, 'the first after the start')
    // Windows lets go of a sound device after a while with nothing on it.
    await sleep(12000)
    await whispered(p, finds, s, 'after a pause')
    await p.must(LIB, 'regex library')
    p.mark()
    await alone(p)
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
/** A big card, with the saved prices: The Doctor is worth more than any limit here. */
const chime = [
  part('big-card-sound', 75, "A big card's sound is heard, once, and its popup shows for some seconds.", "What the popup says: that is in the picture.", async (p, finds, ctx, s) => {
    if (await p.act('sound 300') === 'none') throw new NotReached('this PC has nothing to play sound on')
    const { w, h } = ctx.screen, middle = [Math.round(w * 0.3), Math.round(h * 0.15), Math.round(w * 0.4), Math.round(h * 0.35)]
    const none = await p.shot('big-card-none')
    s.lines(': Card drawn from the deck: <divination>{Rain of Chaos}')
    if (!await p.wait(() => p.place('dock', 'icon stacked-decks'), 8000)) throw new NotReached('no Stacked decks icon after a card in the log')
    await sleep(1500)
    finds.check('a cheap card has no popup', (await p.shot('big-card-cheap')).changed(none, middle).share < 0.002)
    await alerts(p, finds, s, 'The Doctor', ': Card drawn from the deck: <divination>{The Doctor}')
    const up = await p.shot('big-card')
    finds.check('its popup shows', up.changed(none, middle).share > 0.01, `${up.changed(none, middle).yes} pixels changed`)
    await sleep(7000)
    finds.check('and goes', (await p.shot('big-card-after')).changed(none, middle).share < 0.002)
  }, { covers: [] })
]
const goes = [
  part('game-closes', 90, 'The game closes with a tool open: the app stays, and the same game again has the tool with what was in it.', '', async (p, finds) => {
    await p.must(LIB, 'regex library')
    await p.press('input', LIB)
    await p.act('type flec')
    p.mark()
    if (await p.act('leave') !== 'true') throw new NotReached("the stand-in's window didn't shut")
    await sleep(2500)
    finds.check('nothing of the page shows without a game', !(await p.tools())?.length)
    finds.check('the app runs on', !p.session.over)
    await p.act(`enter Woke windows ${p.ctx.game}`)
    finds.check('the app finds the game again', await p.wait(() => p.said(`game: Woke windows ${p.ctx.game}`), 8000))
    await sleep(2500)
    finds.check('the overlay opens over it', await p.overlay(true))
    const back = await p.open(LIB, 'regex library')
    finds.check('the tool opens', back)
    const text = await p.js(`document.querySelector('[data-wm-type="${LIB}"] input')?.value ?? null`)
    finds.check("the same page, with what was typed in it", text === 'flec', String(text))
  }),
  part('game-switch', 90, "The game closes and the other one starts: the tools are the other game's.", 'Back to the first game.', async (p, finds) => {
    const to = 3 - p.ctx.game, [type, name] = to === 2 ? ['woke-runeshape-scan', 'expedition solver'] : ['woke-stacked-decks', 'stacked decks']
    await p.must(LIB, 'regex library')
    p.mark()
    if (await p.act('leave') !== 'true') throw new NotReached("the stand-in's window didn't shut")
    await sleep(1500)
    await p.act(`enter Woke windows ${to}`)
    if (!finds.check(`the app finds PoE ${to}`, await p.wait(() => p.said(`game: Woke windows ${to}`), 8000))) return
    finds.check('and is ready for it', await p.wait(() => p.said('ready'), 30000))
    await sleep(3000)
    await p.look()
    await sleep(2500)
    finds.check(`${name}, only in PoE ${to}, opens`, await p.open(type, name))
    await p.keep('other-game')
  })
]

/** The session as the log and the page make it: a card drawn from a deck. */
const decks = [
  part('stacked-decks-price', 90, "A card's price on the Stacked decks card over the game: Escape keeps the old one, Enter saves yours, and the game has the keyboard back after both.", '', async (p, finds, ctx, s) => {
    s.lines(': Card drawn from the deck: <divination>{The Doctor}', ': Card drawn from the deck: <divination>{Rain of Chaos}')
    const icon = await p.wait(() => p.place('dock', 'icon stacked-decks'), 8000)
    if (!icon) throw new NotReached(`no Stacked decks icon after two cards in the log. The dock's places: ${p.places('dock').map(a => a[0]).join(', ') || 'none'}`)
    const card = async () => { await p.act(`move ${middle(icon).map(Math.round).join(' ')}`); return p.wait(() => p.place('dock', 'card stacked-decks'), 3000) }
    if (!finds.check('its card opens under the mouse', await card())) return
    await sleep(500)
    const words = () => p.places('dock', 'words').filter(a => cross(a[1], p.place('dock', 'card stacked-decks') ?? [0, 0, 0, 0])[2] > 0)
    const row = words().find(a => a[0].includes('Doctor'))
    if (!row) throw new NotReached(`the card's words: ${words().map(a => a[0]).join(' | ')}`)
    // Its price: the last word on that line with a number or the dash for none.
    const price = () => words().filter(a => Math.abs(middle(a[1])[1] - middle(row[1])[1]) < row[1][3] && a[1][0] > row[1][0] && /[\d—–-]/.test(a[0])).at(-1)
    const old = price()
    if (!old) throw new NotReached(`no price beside The Doctor: ${words().map(a => a[0]).join(' | ')}`)
    // Yours, in chaos. The card shows it in divines, so its words don't say what was saved.
    const saved = () => { try { return JSON.parse(fs.readFileSync(path.join(s.kept, 'apt-data/config.json'), 'utf8')).widgets.find(w => w.wmType === 'woke-stacked-decks')?.session?.edits?.['The Doctor']?.each ?? null } catch { return 'unread' } }
    const before = saved()
    await p.got()
    p.mark()
    for (const end of ['Escape', 'Enter']) {
      await p.click(middle((price() ?? old)[1]))
      finds.check(`a click on the price opens a box for ${end}`, await p.wait(async () => !await p.front(), 2500))
      await p.key('Ctrl+A')
      await p.act('type 777')
      await p.key(end)
      finds.check(`${end} ends it, and the game has the keyboard`, await p.wait(() => p.front(), 2500) && p.said(`dock: stacked-decks press ${end}`))
      await p.act('move 5 5'); await sleep(700); await card(); await sleep(600)
      const right = () => saved() === (end === 'Escape' ? before : 777)
      // Settings are written a moment later: for Escape, time for a wrong one to get there.
      if (end === 'Escape') await sleep(3000); else await p.wait(right, 6000, 200)
      finds.check(end === 'Escape' ? 'Escape keeps the old price' : 'Enter saves yours', right() && (end === 'Enter' || price()?.[0] === old[0]), `saved ${before}, now ${saved()}; on the card ${old[0]}, now ${price()?.[0]}`)
    }
    const got = await p.got()
    finds.check('the game got no key and no click', !got, got)
  })
]

/** `page`: they ask the tools' page, which the runner's own tests don't have. */
export default [
  { name: 'windows', page: true, start: 90000, open: open(() => ({})), parts },
  { name: 'sounds', page: true, start: 90000, open: open(() => ({ change: traded })), parts: sounds },
  { name: 'alarms', page: true, start: 90000, open: open(() => ({ change: traded })), parts: alarms },
  { name: 'big-card', page: true, games: [1], start: 90000, open: open(() => ({ saved: true, change: hits })), parts: chime },
  { name: 'decks', page: true, games: [1], start: 90000, open: open(() => ({ saved: true })), parts: decks },
  { name: 'game-goes', page: true, start: 90000, open: open(ctx => ({ also: [`Woke windows ${3 - ctx.game}`] })), parts: goes }
]
