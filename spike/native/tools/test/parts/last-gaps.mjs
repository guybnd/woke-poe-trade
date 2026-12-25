// What the other parts of three rows leave out: the circle on the checked item and the window's fade, a filter
// the game still runs an older version of, and "Log keys" over another program. How to write one: ../WRITING-PARTS.md.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { sleep } from '../session.mjs'
import { CARD, STRICTER, enter, gameFolder, once, saved as savedFilter, sent, shut as shutFilter, stepOf, strict, whole, withFilter, word } from './loot-filter.mjs'
import { ITEMS, area, config, files, isOn, names, of, page, pct, press, saved, seen, shut, turn, widget, windowUp } from './settings-page.mjs'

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

export default [
  area('settings-circle', [circle], { env: { WOKE_FADE: String(FADE) } }),
  area('settings-log-elsewhere', [elsewhere]),
  {
    name: 'filter-older', page: true, start: 60000, parts: [older],
    open: start(ctx => ({ run: 'filter', title: `Woke filter ${ctx.game}`, page: false, saved: true, change: withFilter, before: kept => fs.mkdirSync(gameFolder(kept, ctx.game), { recursive: true }) }))
  }
]
