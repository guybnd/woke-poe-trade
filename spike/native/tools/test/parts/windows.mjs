// Today's other windows in the native app: sites inside a tool, All tools over
// them, the page's notes, keys, sound, and the game that goes and comes back.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { player, middle } from '../player.mjs'
import { cross, grown } from '../png.mjs'
import { PINK, site } from '../site.mjs'
import { sleep } from '../session.mjs'

const LIB = 'woke-regex-library', RE = 'woke-poe-re'
const show = v => JSON.stringify(v)
/** PoE 2's saved searches come a moment after its first start: here they are there at once. */
export const library = c => {
  const w = c.widgets.find(w => w.wmType === LIB)
  w.poe2 = { entries: [1, 2, 3].map(id => ({ id, hotkey: null, name: `Test ${id}`, text: `"test ${id}"`, category: 'Test', tags: [], notes: '' })), starters: true }
  Object.assign(w, { poe2Starters: true, poe2StartersMoved: true })
}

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
/** Each part leaves with nothing open. */
const part = (id, limit, shows, not, run, more = {}) => ({
  id, limit: limit * 1000, proves: { shows, not }, ...more,
  run: async (s, finds, ctx) => {
    const errors = s.player.errors.length
    await run(s.player, finds, ctx, s)
    finds.check('the page threw no error', s.player.errors.length === errors, s.player.errors.slice(errors).join('; '))
    return s.player.tidy()
  }
})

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
    const undo = await p.wait(() => p.place('overlay', 'button undo'), 2500)
    await p.keep('undo-overlay')
    if (!undo) {
      if (!p.session.log.some(l => l.includes('app: overlay where'))) throw new NotReached("this build doesn't say where the note's Undo is")
      return finds.check('the note with Undo shows', false, 'no "button undo" in "overlay where"')
    }
    await p.click(middle(undo))
    finds.check('it is back', await p.wait(async () => await rows() === had, 3000), `${had}, now ${await rows()}`)
    finds.check('the note goes', await p.wait(() => !p.place('overlay', 'button undo'), 2000))
  }),
  part('notes-over-the-game', 60, 'The same with the overlay shut: the note shows over the game, Undo works there, and the game gets no click.', '', async (p, finds) => {
    await p.must(LIB, 'regex library')
    const rows = () => p.js(`document.querySelectorAll('[data-wm-type="${LIB}"] [data-qa="regex-remove"]').length`)
    const had = await rows(), old = new Set(p.places('dock').map(a => a[0]))
    if (!had) throw new NotReached('no saved search to remove')
    await p.js(`document.querySelector('[data-wm-type="${LIB}"] [data-qa="regex-remove"]').click()`)
    await p.wait(async () => await rows() === had - 1, 2000)
    finds.check('the overlay shuts', await p.overlay(false))
    await p.got()
    const button = await p.wait(() => p.places('dock').find(a => a[0].startsWith('button') && !old.has(a[0]))?.[1], 3000)
    await p.keep('undo-play')
    if (!button) return finds.check('the note with Undo shows over the game', false, `the dock's places: ${p.places('dock').map(a => a[0]).join(', ') || 'none'}`)
    // The place is the whole note's, its text too: Undo is at the right end of it.
    await p.click([button[0] + button[2] - 30 * p.ctx.screen.dpi / 96, button[1] + button[3] / 2])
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
      finds.check('and opens nothing: no search, no All tools, and the overlay stays', !await p.shows('woke-search') && !p.place('overlay', 'popup') && await p.shows(RE) && !await p.front())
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
const sounds = [
  part('tool-sounds', 60, 'A sound of a tool is heard before anything was clicked; a site is silent until it is clicked, and heard after.', "Measured as what the app's processes give to Windows, not at the speakers. The site is a page of this PC.", async (p, finds, ctx, s) => {
    const tone = "setTimeout(() => { const c = new AudioContext(), o = c.createOscillator(), g = c.createGain(); g.gain.value = 0.05; o.connect(g).connect(c.destination); o.start(); o.stop(c.currentTime + 0.8); o.onended = () => c.close() }, 200); 0"
    if (await p.act('sound 300') === 'none') throw new NotReached('this PC has nothing to play sound on')
    await p.js(tone)
    const own = +await p.act('sound 1500')
    finds.check("a tool's sound is heard, with nothing clicked yet", own > 2, `${own} of 1000`)
    const at = await withSite(p, s, '#sound')
    await alone(p)
    finds.check('the site plays', await p.wait(() => s.site.said.includes('sound running'), 4000), show(s.site.said.slice(-3)))
    const muted = +await p.act('sound 1200')
    finds.check('but nobody hears it before a click', muted <= 1, `${muted} of 1000`)
    await p.click(middle(at))
    await sleep(400)
    const loud = +await p.act('sound 1200')
    finds.check('and after a click it is heard', loud > 2, `${loud} of 1000`)
    await p.js(`document.querySelector('[data-wm-type="${RE}"] webview').src = 'about:blank'; 0`)
    await sleep(300)
  })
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
  { name: 'sounds', page: true, start: 90000, open: open(() => ({})), parts: sounds },
  { name: 'decks', page: true, games: [1], start: 90000, open: open(() => ({ saved: true })), parts: decks },
  { name: 'game-goes', page: true, start: 90000, open: open(ctx => ({ also: [`Woke windows ${3 - ctx.game}`] })), parts: goes }
]
