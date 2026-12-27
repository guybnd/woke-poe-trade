// What the other parts of three rows leave out: the circle on the checked item and the window's fade, a filter
// the game still runs an older version of, and "Log keys" over another program. And what moves in the app's windows,
// with "Animations" on and off. How to write one: ../WRITING-PARTS.md.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { sleep } from '../session.mjs'
import { CARD, STRICTER, enter, gameFolder, once, saved as savedFilter, sent, shut as shutFilter, stepOf, strict, whole, withFilter, word } from './loot-filter.mjs'
import { read } from './idle-cost.mjs'
import { IN, ITEMS, area, config, files, glides, isOn, names, of, onPage, page, pct, press, saved, seen, shut, shutSettings, turn, up, widget, win, windowUp, within, without } from './settings-page.mjs'

// ---- the price check's window ----

const FADE = 6000
/** Its middle colour within `far` px of a spot, leaving out what is nearer than `near`. */
export function colour (pic, [x, y], near, far) {
  const sum = [0, 0, 0], out = Math.ceil(far)
  let n = 0
  pic.share([x - out, y - out, 2 * out + 1, 2 * out + 1], (r, g, b, i, j) => {
    const d = Math.hypot(i - x, j - y)
    if (d >= near && d <= far) { sum[0] += r; sum[1] += g; sum[2] += b; n++ }
    return false
  })
  return sum.map(v => v / n)
}
/** What white of that strength over the game would be. */
const white = (under, a) => under.map(v => v + (255 - v) * a)
const off = (a, b) => Math.max(...a.map((v, i) => Math.abs(v - b[i])))
const light = c => c.reduce((a, v) => a + v, 0) / 3
const rgb = c => c.map(Math.round).join(',')
/**
 * The circle on a spot of a picture: how far its edge is, which goes by the screen and the game's window, and its
 * colours with those just beside it. Null where nothing lies there.
 */
export function circleIn (pic, spot, at = null) {
  let size = at
  for (let d = 150; d > 20 && !size; d -= 2) if (off(colour(pic, spot, d - 2, d), colour(pic, spot, d + 14, d + 18)) > 24) size = d
  if (!size) return null
  const beside = colour(pic, spot, size + 8, size + 20), ring = colour(pic, spot, size * 0.4, size * 0.85), dot = colour(pic, spot, 0, size * 0.15)
  return {
    size, there: light(ring) > light(beside) + 30, middle: light(dot) > light(ring) + 30, none: off(ring, beside) < 12 && off(dot, beside) < 12,
    // Today's is white of 35 %, and what is under it can be seen.
    through: off(ring, white(beside, 0.35)) < 16, told: `beside it ${rgb(beside)}, the circle ${rgb(ring)}, its middle ${rgb(dot)}; seen through it would be ${rgb(white(beside, 0.35))}`
  }
}
const circle = part('price-check-window/circle', 90, "The price check's window fades in. A light circle with a lighter middle lies where the mouse was on the item, and the game shows through it; with the switch for it off there is none.", 'The fade is made 6 s long for the pictures: a player\'s takes 50 ms.', async (p, finds, ctx, s) => {
  const { w, h } = ctx.screen
  /** Checked with the mouse there; answers the first picture of its window. */
  const checkAt = async ([x, y], name) => {
    await shut(p)
    await p.item(ITEMS[ctx.game].ring)
    await p.act(`move ${x} ${y}`)
    await p.key('Ctrl+D')
    if (!await p.wait(() => windowUp(p), 6000)) throw new NotReached(`no price check window: ${names(p)}`)
    return p.shot(`${name}-first`)
  }
  // The window stands beside the mouse's half of the screen: one of these is clear of it.
  let spot = null, first = null
  for (const x of [0.12, 0.88, 0.3, 0.7]) {
    const at = [Math.round(w * x), Math.round(h * 0.4)]
    first = await checkAt(at, 'circle')
    const all = p.places('overlay').map(a => a[1]), room = 190
    if (!all.some(b => at[0] > b[0] - room && at[0] < b[0] + b[2] + room && at[1] > b[1] - room && at[1] < b[1] + b[3] + room)) { spot = at; break }
  }
  if (!spot) throw new NotReached('nowhere is clear of the window')
  const box = p.place('overlay', 'filters')
  await sleep(FADE + 1000)
  const late = await p.shot('circle-late')
  await sleep(400)
  const still = await p.shot('circle-still')
  const moved = late.changed(first, box).share, after = still.changed(late, box).share
  finds.check('the window fades in, and then stands still', moved > 0.02 && after < 0.01, `${pct(moved)} of it changed, then ${pct(after)}`)
  await p.keep('circle')
  const on = circleIn(late, spot)
  if (!finds.check('a circle lies on the item', on?.there, on?.told ?? `nothing at ${spot}`)) return shut(p)
  finds.check('with a lighter middle', on.middle, on.told)
  finds.check('and the item shows through it', on.through, on.told)

  const f = files(p, s), CURSOR = of('Show memorized cursor position')
  await shut(p)
  await page(p, 'Price check')
  finds.check('its switch goes off, and is saved', await turn(p, CURSOR, false) && await saved(f, c => widget(c, 'price-check').showCursor === false), String(widget(config(s), 'price-check')?.showCursor))
  await checkAt(spot, 'no-circle')
  await sleep(FADE + 1000)
  const none = circleIn(await p.shot('no-circle-late'), spot, on.size)
  finds.check('then there is no circle', none.none, none.told)
  await shut(p)
})

// ---- a filter the game has an older version of ----

const ITEM = { 1: ['items/currency-chaos.txt', 'Chaos Orb'], 2: ['poe2/SanguarThread.txt', 'Sanguar Thread'] }
const older = part('filter-warnings/older', 180, "While the game still runs an older version of the filter it says so: the icon's card has Reload now after a save out in a map, and an item's card warns when the game's version does otherwise with it. Each goes once the game was told, by one line.", 'That the game then has the new one: it is a stand-in.', async (p, finds, ctx, s) => {
  const file = await savedFilter(p, ctx, s), O = 'overlay'
  const icon = () => p.place('dock', 'icon loot-filter')
  /** Rests on the icon; answers where Reload now is on its card. */
  const reload = async ms => {
    for (const end = Date.now() + ms; Date.now() < end; await sleep(300)) {
      if (!icon()) continue
      await p.act(`move ${middle(icon()).map(Math.round).join(' ')}`)
      const box = await p.wait(() => p.place('dock', 'card loot-filter'), 2500)
      await sleep(400)
      const b = box && p.inside(O, p.place('dock', 'card loot-filter') ?? box, 'reload')
      if (b) return b
      await p.act('move 5 5')
      await p.wait(() => !p.place('dock', 'card loot-filter'), 2000)
    }
    return null
  }
  const was = strict(whole(file))
  finds.check('with the game on the saved one there is no Reload now', !await reload(2500))
  enter(ctx, s, 'map', 75)
  await sleep(1000)
  await p.got()
  await p.key(STRICTER)
  if (!await p.wait(() => strict(whole(file)) === was + 1, 25000)) throw new NotReached('the stricter key saved nothing')
  const quiet = await sent(p, 1500)
  finds.check('out in a map the game is told nothing', !quiet, quiet)
  const button = await reload(12000)
  await p.keep('icon')
  if (finds.check("the icon's card has Reload now", button, `on the screen: ${names(p)}`)) {
    await p.click(middle(button))
    const got = await sent(p)
    finds.check('which tells the game, once', once(got), got)
    await p.act('move 5 5')
    await sleep(600)
    finds.check('and is gone then', !await reload(2500))
  }

  enter(ctx, s, 'town', 1)
  await sleep(1000)
  const [text, name] = ITEM[ctx.game], card = async () => {
    await p.act('move 5 5')
    await p.item(text)
    await p.key(CARD)
    if (!await p.wait(() => word(p, 'card: ')?.startsWith(name) && word(p, 'card says: '), 15000)) throw new NotReached(`no card for ${name}`)
    if (await p.at(O, 'tour-done', 600)) { await p.tap(O, 'tour-done'); await p.gone(O, 'tour-done') }
    await sleep(1500)
  }
  await card()
  finds.check(`the card of ${name} warns of nothing yet`, !p.place(O, 'banner-save') && !p.place(O, 'banner-reload'), names(p))
  await p.key('0')
  const warns = await p.at(O, 'banner-save', 12000)
  await p.keep('card')
  if (!finds.check('changed, it warns that the game does otherwise with it', warns, `${word(p, 'card keys: ')}; ${names(p)}`)) return shutFilter(p)
  finds.check('and the file has the old one until then', stepOf(whole(file), name) !== 'hidden', stepOf(whole(file), name))
  await p.got()
  await p.tap(O, 'banner-save')
  finds.check("the warning's Save writes it", await p.wait(() => stepOf(whole(file), name) === 'hidden', 25000), stepOf(whole(file), name))
  const got = await sent(p)
  finds.check('and tells the game, once', once(got), got)
  await card()
  finds.check('then its card warns no more', !p.place(O, 'banner-save') && !p.place(O, 'banner-reload'), names(p))
  await p.key('Escape')
  await p.overlay(false)
})

// ---- the keys in the log ----

const elsewhere = part('app-log/other-program', 90, 'With "Log keys" on, what is typed in another program is on the Troubleshooting page, marked as outside the game, and in no file of the app; off again it is not heard.', 'A letter is "a key" everywhere: its name is never written.', async (p, finds, ctx, s) => {
  const SWITCH = of('Record all key presses'), OUT = /outside the game: .*key F9 down/, count = t => t.split('\n').filter(l => OUT.test(l)).length
  const onPage = async () => {
    await page(p, 'Troubleshooting')
    await seen(p, of('Log'))
    return /^text ([^]*)/m.exec(p.places('overlay', 'words').find(w => w[0].startsWith('text '))?.[0] ?? '')?.[1] ?? ''
  }
  /** Everything of the app's own that is text, whatever it is called. */
  const kept = () => fs.readdirSync(s.kept, { recursive: true, withFileTypes: true }).filter(f => f.isFile() && /\.(txt|log|json)$/.test(f.name)).map(f => { try { return fs.readFileSync(path.join(f.parentPath, f.name), 'utf8') } catch { return '' } }).join('\n')
  const there = async () => {
    await p.overlay(false)
    const front = await p.act('other')
    if (front !== 'true') throw new NotReached(`another program can't come to the front: ${front}`)
    await sleep(500)
    await p.act('other-got')
    await p.key('F9')
    await p.act('type zq')
    await sleep(700)
    const got = await p.act('other-got'), back = await p.act('game')
    if (!got) throw new NotReached("the other program didn't get the keys")
    if (back !== 'true') throw new NotReached(`the game didn't come back: ${back}`)
    await sleep(500)
  }
  await page(p, 'Troubleshooting')
  await press(p, SWITCH)
  if (!finds.check('the switch goes on', await p.wait(() => isOn(p, SWITCH), 1500))) return
  await sleep(600)
  await p.overlay(false)
  await p.key('F8')
  await there()
  const log = await onPage(), disk = kept()
  finds.check('the page has the key of the other program, once', count(log) === 1, log.split('\n').filter(l => /key/.test(l)).slice(-6).join(' | '))
  finds.check('and not which letters were typed', !/key [ZQ] /i.test(log), log.split('\n').filter(l => /key [ZQ] /i.test(l)).join(' | '))
  finds.check('no file has anything of it', /key F8 down/.test(disk) && !/outside the game|key F9/i.test(disk), /key F8 down/.test(disk) ? disk.split('\n').filter(l => /outside the game|key F9/i.test(l)).join(' | ') : "the game's own key isn't there either")
  await p.keep('log')
  await press(p, SWITCH)
  finds.check('the switch goes off', await p.wait(async () => await isOn(p, SWITCH) === false, 1500))
  await sleep(600)
  await there()
  const later = count(await onPage())
  finds.check('then it hears nothing there', later === 1, `${later} times`)
  await p.overlay(false)
})

// ---- what moves ----

// So many times as long as a player's, so that a picture is taken on the way. The longest takes 200 ms of his.
const SLOWER = 12, OVER = 200 * SLOWER + 400
const MOVED = 0.01, SAME = 0.002
/** Its page on the right, in the pictures of these parts, and its list on the left. */
const side = (p, name) => p.inside('overlay', win(p), name)
/** Three pictures: a moment after `does`, when it must be over, and a moment later. Shares of `box()` that differ. */
async function moves (p, name, does, box) {
  await does()
  // Drawn by then, and with the longer movements far from over.
  await sleep(120)
  const first = await p.shot(`${name}-first`)
  await sleep(OVER)
  const last = await p.shot(`${name}-last`), at = box()
  await sleep(500)
  const still = await p.shot(`${name}-still`)
  return { last, way: last.changed(first, at).share, after: still.changed(last, at).share }
}
const told = m => `${pct(m.way)} was elsewhere at first, ${pct(m.after)} later`
/** Settings by its button, as soon as it is there. */
async function opened (p, s) {
  // The toolbar went with the last window.
  await p.overlay(true)
  const b = await p.at('overlay', `tool-${widget(config(s), IN)?.wmId}`)
  if (!b) throw new NotReached(`Settings has no button on the toolbar: ${names(p)}`)
  await p.click(middle(b))
  if (!await p.wait(() => up(p), 10000, 10)) throw new NotReached("Settings didn't open")
}
/** A page by its name on the left, which has to be in view. */
async function toPage (p, name) {
  const b = p.places('overlay', 'words').find(a => a[0] === name && a[1][0] < side(p, 'main')[0])?.[1]
  if (!b) throw new NotReached(`${name} isn't in view: ${names(p)}`)
  await p.click(middle(b))
  return p.wait(() => p.place('overlay', `page ${name}`, 'words'), 1000, 10)
}
/** Off or on by its switch, and saved. */
async function animations (p, finds, s, on) {
  await page(p, 'Look & icon row')
  const ok = await turn(p, of('Animations'), on) && await saved(files(p, s), c => (c.animations ?? true) === on)
  await sleep(OVER)
  return finds.check(`Animations goes ${on ? 'on' : 'off'}, and is saved`, ok, String(config(s)?.animations))
}
const movement = part('movement', 150, "Settings comes into place while a click works at once: a page is picked while the window is still on its way. In PoE 1 the page of a tab (Drop weights, on the page of Market & flips) slides in. With Animations off all of it is there in the first picture.", `Each movement is made ${SLOWER} times as long for the pictures. That Windows' own switch for animations does the same, and what else moves (notes, menus, folds): those are tested without Windows.`, async (p, finds, ctx, s) => {
  glides.set(p, OVER)
  // Opened once by way of All tools, if it has no button yet.
  await page(p, 'Price check')
  await sleep(OVER)
  const round = async on => {
    await shutSettings(p)
    await sleep(OVER)
    const how = on ? 'on' : 'off'
    const window = await moves(p, `opens-${how}`, () => opened(p, s), () => win(p))
    finds.check(on ? 'the window comes into place, and then stands still' : 'off, the window is there at once', (on ? window.way > MOVED : window.way < SAME) && window.after < SAME, told(window))
    await shutSettings(p)
    await sleep(OVER)
    await opened(p, s)
    const opens = Date.now()
    const picked = await toPage(p, 'Hotkeys'), took = Date.now() - opens
    // Its rise alone is 120 ms of a player's.
    finds.check(on ? 'a click works while it is still on its way' : 'off, a click works too', picked && (!on || took < 120 * SLOWER), picked ? `the page was there after ${took} ms` : 'no page came')
    await sleep(OVER)
    const comes = await moves(p, `page-${how}`, () => toPage(p, 'Price check'), () => side(p, 'main'))
    finds.check(`${on ? '' : 'off, '}a page of Settings is there at once, as today's`, comes.way < SAME && comes.after < SAME, told(comes))
    // Flips, whose drop weights are in tabs, is a tool of PoE 1.
    if (ctx.game !== 1) return
    await page(p, 'Market & flips')
    // Added first, where the settings don't have it yet.
    if (on && await onPage(p, 'Add Flips')) { await p.click(middle(p.place('overlay', 'add-woke-scarab-flip'))); await p.wait(() => !p.place('overlay', 'add-woke-scarab-flip'), 3000) }
    if (!await onPage(p, 'Drop weights')) throw new NotReached(`no drop weights: ${names(p)}`)
    const tabs = () => p.places('overlay').filter(a => a[0].startsWith('tab-') && a[0] !== 'tab-list' && within(side(p, 'main'), a[1]))
    if (tabs().length < 2) throw new NotReached(`the drop weights have no tabs: ${names(p)}`)
    const slides = await moves(p, `tab-${how}`, () => p.click(middle(tabs().at(on ? 1 : 0)[1])), () => side(p, 'main'))
    // The weights are a small part of the page: about 1 % of it changes.
    finds.check(on ? 'the page of a tab slides in, and then stands still' : 'off, the page of a tab is there at once', (on ? slides.way > MOVED / 2 : slides.way < SAME) && slides.after < SAME, told(slides))
  }
  await round(true)
  if (await animations(p, finds, s, false)) await round(false)
  await animations(p, finds, s, true)
  await shutSettings(p)
  await p.overlay(false)
})
const scrolling = part('smooth-scrolling', 180, 'The wheel and Page Down glide to where they end, on a page of Settings; with Animations off they are there in the first picture.', `Each glide is made ${SLOWER} times as long for the pictures. The middle button: the test has no such button.`, async (p, finds, ctx, s) => {
  glides.set(p, OVER)
  const round = async on => {
    await page(p, 'Price check')
    await sleep(OVER)
    const main = () => side(p, 'main'), [x, y, , h] = main(), how = on ? 'on' : 'off'
    // Its edge: nothing there takes the wheel or lights up. Clicked, as Page Down is for what was clicked in last.
    await p.click([Math.round(x + 6), Math.round(y + h / 2)])
    await sleep(300)
    let was = await p.shot(`before-${how}`)
    for (const [what, line, name] of [['the wheel', 'wheel -240', 'wheel'], ['the wheel back up', 'wheel 240', 'back'], ['Page Down', 'key PageDown', 'page-down']]) {
      const m = await moves(p, `${name}-${how}`, () => p.act(line), main), far = m.last.changed(was, main()).share
      if (!finds.check(`${on ? '' : 'off, '}${what} scrolls`, far > MOVED, pct(far))) return
      finds.check(on ? `${what} glides there, and then it stands still` : `off, ${what} is there at once`, (on ? m.way > MOVED : m.way < SAME) && m.after < SAME, told(m))
      was = m.last
    }
  }
  await round(true)
  if (await animations(p, finds, s, false)) await round(false)
  await animations(p, finds, s, true)
  await shutSettings(p)
  await p.overlay(false)
})
/** The app's own count of a whole minute, from now on: the one under way isn't one. */
async function wholeMinute (p, s) {
  const lines = () => s.log.filter(l => l.includes('app: wakes in ')), from = lines().length
  if (!await p.wait(() => lines().length >= from + 2, 185000, 500)) throw new NotReached("the app didn't write what woke it")
  const r = read(lines().at(-1))
  if (!r) throw new NotReached(`its line reads otherwise: ${lines().at(-1)}`)
  return { ...r, frames: Object.entries(r.counts).reduce((n, [what, k]) => n + (what.startsWith('frame drawn') ? k : 0), 0) }
}
const rests = part('movement/rests', 480, 'With a window open and nothing moving, no more is drawn in a minute after the window, a page and the wheel moved than before the wheel did, and with nothing open nothing is.', 'What it costs while something moves.', async (p, finds, ctx, s) => {
  await page(p, 'Price check')
  const [x, y, , h] = side(p, 'main')
  await p.act(`move ${Math.round(x + 6)} ${Math.round(y + h / 2)}`)
  const before = await wholeMinute(p, s)
  const was = await p.shot('before-wheel')
  for (const by of [-120, -120, -120, 120, -120]) { await p.act(`wheel ${by}`); await sleep(120) }
  await p.key('PageDown')
  await sleep(600)
  const far = (await p.shot('after-wheel')).changed(was, side(p, 'main')).share
  if (!finds.check('the page scrolls', far > MOVED, pct(far))) return
  const after = await wholeMinute(p, s), say = r => `${r.frames} frames, ${r.ms} ms, by cycles ${r.cycles}`
  finds.check('nothing more is drawn once it stands still', after.frames <= before.frames && after.frames < 10, `${say(before)}, then ${say(after)}: ${Object.entries(after.counts).map(([what, n]) => `${what} ${n}`).join(', ')}`)
  await shutSettings(p)
  await p.overlay(false)
  await p.act('move 5 5')
  const shutNow = await wholeMinute(p, s)
  finds.check('and nothing with all shut', shutNow.frames === 0, say(shutNow))
})

/** The app has the Chaos Orb's picture already, as a player's has: nothing asks the game's site for it. */
export function chaos (ctx, kept) {
  const lines = fs.readFileSync(path.join(ctx.repo, 'renderer/public/data', ctx.game === 2 ? 'poe2' : '', 'en/items.ndjson'), 'utf8').split('\n')
  const at = new URL(JSON.parse(lines.find(l => l.startsWith('{"name":"Chaos Orb",'))).icon).pathname
  let hash = 0xcbf29ce484222325n
  for (const b of Buffer.from(at)) hash = BigInt.asUintN(64, (hash ^ BigInt(b)) * 0x100000001b3n)
  const one = 'gen/image/WzI1LDE0LHsiZiI6IjJESXRlbXMvQ3VycmVuY3kvQ3VycmVuY3lSZXJvbGxSYXJlIiwic2NhbGUiOjF9XQ/46a2347805/CurrencyRerollRare.png'
  fs.mkdirSync(path.join(kept, 'pictures'), { recursive: true })
  fs.copyFileSync(path.join(ctx.repo, 'testing/fixtures/icons', one), path.join(kept, 'pictures', `${hash.toString(16).padStart(16, '0')}-${at.split('/').at(-1)}`))
}
const hands = part('mouse-pointers/held', 150, 'With Ctrl held the mouse is a lens over a mod line of the price check, at once and only there; a number box keeps its own. In Craft the currency in your hand is the mouse, over the whole window, until you put it down.', 'How they look: a picture of the screen has no pointer in it.', async (p, finds, ctx) => {
  const z = ctx.screen.dpi / 96, move = at => p.act(`move ${at.map(Math.round).join(' ')}`)
  const shows = async (what, want) => {
    let now = ''
    const ok = await p.wait(async () => want.test(now = await p.act('pointer')), 1500)
    finds.check(what, !!ok, `Windows shows "${now}", wanted ${want}`)
  }
  const lens = new RegExp(`^a lens ${Math.round(32 * z)}$`), gold = new RegExp(`^gold ${Math.round(32 * z)}$`), orb = /^an orb \d+$/
  await p.item(ITEMS[ctx.game].ring)
  await p.key('Ctrl+D')
  if (!await p.wait(() => windowUp(p) && p.places('overlay').some(a => /^row-\d+$/.test(a[0])), 8000)) throw new NotReached(`no price check with mods: ${names(p)}`)
  await sleep(500)
  const lines = p.places('overlay').filter(a => /^row-\d+$/.test(a[0])), [name, [x, y, w, h]] = lines[0], words = [x + w / 2, y + Math.min(h / 2, 14 * z)]
  await move(words)
  await shows(`gold over a mod line (${name})`, gold)
  await p.act('down Ctrl')
  try {
    await shows('a lens as soon as Ctrl is down, the mouse still', lens)
    await move([x + 6 * z, words[1]])
    await shows("and at the line's start", lens)
    const box = p.places('overlay').find(a => /^min-\d+$/.test(a[0]))
    if (box) { await move(middle(box[1])); await shows('two ways across on a number box', new RegExp(`^across ${Math.round(32 * z)}$`)) }
    await move(middle(p.place('overlay', 'close')))
    await shows('gold on the cross of the window', gold)
    await move(words)
    await shows('the lens again', lens)
  } finally { await p.act('up Ctrl') }
  await shows('gold again once it is let go', gold)
  await shut(p)

  await p.overlay(false)
  await p.item(ITEMS[ctx.game].ring)
  await p.key('Alt+C')
  const craft = () => p.place('overlay', 'woke-craft'), of = n => craft() && p.inside('overlay', craft(), n)
  if (!await p.wait(() => of('orb-chaos'), 10000)) throw new NotReached(`no Chaos Orb in Craft: ${names(p)}`)
  await sleep(500)
  await p.click(middle(of('orb-chaos')))
  await p.wait(() => of('picked'), 3000)
  await sleep(500)
  await shows('the Chaos Orb is the mouse', orb)
  const side = +(await p.act('pointer')).split(' ').at(-1)
  finds.check('as big as today', Math.abs(side - 48 * z) < 2, `${side} pixels at ${Math.round(z * 100)} %`)
  await move(middle(of('card')))
  await shows('over the item', orb)
  const [cx, cy, cw] = craft()
  await move([cx + cw * 0.3, cy + 12 * z])
  await shows("and on the window's title bar", orb)
  await p.key('Escape')
  // A key hides the mouse until it moves.
  await move([cx + cw * 0.3 + 4, cy + 12 * z])
  await shows('Escape puts it down', /^(dark|gold) /)
  finds.check('and Craft stays open', !!craft(), names(p))
  await p.overlay(false)
}, { covers: [] })

export default [
  {
    name: 'mouse-held', page: true, start: 60000, parts: [hands],
    open: start(ctx => ({ run: 'settings', title: `Woke mouse ${ctx.game}`, saved: true, change: c => { c.woke.hints = without }, before: kept => chaos(ctx, kept) }))
  },
  area('movement', [movement], { env: { WOKE_SLOW_MOVES: String(SLOWER) } }),
  area('smooth-scrolling', [scrolling], { env: { WOKE_SLOW_MOVES: String(SLOWER) } }),
  area('movement-rests', [rests], { env: { WOKE_WAKES: '1' } }),
  area('settings-circle', [circle], { env: { WOKE_FADE: String(FADE) } }),
  area('settings-log-elsewhere', [elsewhere]),
  {
    name: 'filter-older', page: true, start: 60000, parts: [older],
    open: start(ctx => ({ run: 'filter', title: `Woke filter ${ctx.game}`, page: false, saved: true, change: withFilter, before: kept => fs.mkdirSync(gameFolder(kept, ctx.game), { recursive: true }) }))
  }
]
