// The Settings pages: what is picked there is saved, holds over a restart, and the price check, the
// toolbar and the hotkeys follow it. All of it is worked by its places. How to write one: ../WRITING-PARTS.md.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part } from '../player.mjs'
import { sleep } from '../session.mjs'
import { gameFolder, withFilter } from './loot-filter.mjs'
import { shutOwn, must } from './campaign.mjs'
import { MAP, MOD, find, rate, ratingOf, rowOf } from './map-mods.mjs'
import desktop from './desktop.mjs'
import filterFolder from './filter-folder.mjs'
import last from './last-gaps.mjs'
import takeOver from './import.mjs'
import league from './league.mjs'
import { MARKET } from './market-windows.mjs'
import oldSettings from './old-settings.mjs'
import { wants } from './windows.mjs'
import { ITEMS, area, button, check, config, files, hold, isOn, listed, looks, mustCheck, names, of, page, pct, press, row, rows, said, saved, search, seen, show, shut, shutSettings, slide, text, tickAlways, turn, up, valueOf, widget, windowUp, within, without, write } from './settings-page.mjs'

// ---- the parts ----

const priceCheck = part('price-check-settings', 170, "Range, seller names, the listings' currency, and an Always and a Never tick: the price check follows each, they are saved, and it is the same after a restart.", 'That the trade site is asked in that currency: the answers are saved ones. How the columns look is in the pictures.', async (p, finds, ctx, s) => {
  const f = files(p, s)
  // One with a mod that isn't ticked by itself and isn't counted in a total either.
  const item = ctx.game === 1 ? 'belt' : 'ring'
  await mustCheck(p, ctx, item)
  if (!await search(p)) throw new NotReached(`no listings came: ${names(p)}`)
  const seller = q => !!q.place('overlay', 'Seller', 'words'), first = rows(p), ticked = first.filter(r => r.on && p.place('overlay', `min-${r.id}`))
  // A mod that is counted in a total stays off on purpose.
  const never = ticked[0], always = first.find(r => !r.on && /maximum Mana|total to Strength|Rarity of Items/i.test(r.text))
  if (!never || !always) throw new NotReached(`no mod to always and one to never tick: ${said(first)}`)
  const number = `min-${never.id}`, box = p.place('overlay', number)
  finds.check('at first the listings have a price and no seller names', p.place('overlay', 'Price', 'words') && !seller(p), names(p))
  await p.keep('check-before')
  const before = box && await p.shot('range-before')

  await page(p, 'Price check')
  await press(p, of('Fill stat values'), 'Exact value')
  finds.check('the exact range is saved', await saved(f, c => widget(c, 'price-check').searchStatRange === 0), show(widget(config(s), 'price-check')?.searchStatRange))
  await press(p, of('Show seller'), 'Last character name')
  finds.check('the seller name is saved', await saved(f, c => widget(c, 'price-check').showSeller === 'ign'), show(widget(config(s), 'price-check')?.showSeller))
  await press(p, of('Currency'), 'Divine Orb')
  const coin = c => (ctx.game === 2 ? c.woke.poe2?.defaultCurrency : widget(c, 'price-check').defaultCurrency)
  finds.check('the currency is saved', await saved(f, c => coin(c) === 'divine'), show(coin(config(s) ?? { widgets: [{ wmType: 'price-check' }], woke: {} })))
  await p.keep('settings-page')

  await mustCheck(p, ctx, item)
  finds.check('listings come', await search(p), names(p))
  finds.check('each has its seller now', await p.wait(() => seller(p), 2000), p.places('overlay', 'words').map(a => a[0]).slice(-12).join(' | '))
  const now = row(p, never.text), there = now && p.place('overlay', `min-${now.id}`)
  if (finds.check('the ticked mod still has its number', before && there, said(rows(p)))) {
    const came = (await p.shot('range-after')).changed(before, there)
    finds.check('its number is another one with the exact range', came.all > 50 && came.share > 0.02, `${pct(came.share)} of its box`)
  }
  await tickAlways(p, now ?? never, 'Never')
  const other = row(p, always.text)
  if (!other) throw new NotReached(`${always.text} went: ${said(rows(p))}`)
  await tickAlways(p, other, 'Always')
  finds.check('both ticks are saved', await saved(f, c => { const v = Object.values(widget(c, 'price-check').wokeTickPrefs ?? {}); return v.includes('on') && v.includes('off') }), show(widget(config(s), 'price-check')?.wokeTickPrefs))
  const right = async (q, when) => {
    await mustCheck(q, ctx, item)
    await search(q)
    const [a, n] = [row(q, always.text), row(q, never.text)]
    finds.check(`${when}: the Always mod is ticked`, a?.on === true, said(rows(q)))
    finds.check(`${when}: the Never mod isn't`, n?.on === false, said(rows(q)))
    finds.check(`${when}: the sellers are there`, await q.wait(() => seller(q), 3000))
  }
  await right(p, 'the next check')
  await p.keep('check-after')
  await shut(p)
  const text = show(widget(config(s), 'price-check'))
  const q = await ctx.again()
  await right(q, 'after a restart')
  await q.keep('check-restarted')
  await shut(q)
  finds.check('and the saved settings are the same', show(widget(config(s), 'price-check')) === text)
})

const switches = part('price-check-switches', 150, "Off, one at a time: the search by itself, poe.ninja's price first and the small card. Each takes only its own part away, and back on it is as before.", 'What the extra wait for the trade site does: only that it is saved. No search on the real site.', async (p, finds, ctx, s) => {
  const f = files(p, s), pc = () => widget(config(s), 'price-check') ?? {}
  const FIRST = of('poe.ninja price first'), CARD = of('Instant price card'), AUTO = of('Search at once', 'When pressing Ctrl + D')
  finds.check("with all on, currency comes on the small card", await check(p, ctx, 'money') === 'card', names(p))
  await p.keep('all-on-card')
  await mustCheck(p, ctx, 'itself')
  finds.check('and what is sold by its name is searched by itself', await listed(p), names(p))
  const had = names(p)
  await p.keep('all-on-window')

  await page(p, 'Price check')
  await press(p, AUTO)
  finds.check('the search by itself is saved as off', await saved(f, c => widget(c, 'price-check').lockedInitialSearch === false), show(pc().lockedInitialSearch))
  await mustCheck(p, ctx, 'itself')
  const button = await p.at('overlay', 'search')
  finds.check('without it that waits for Search', button && !await listed(p, 2500), names(p))
  finds.check('and its window is all there', p.place('overlay', 'filters') && p.place('overlay', 'league'), names(p))
  await p.keep('no-search')
  if (button) { await p.tap('overlay', 'search'); finds.check('Search still searches', await listed(p), names(p)) }

  await page(p, 'Price check')
  await press(p, AUTO)
  finds.check('it is saved as on again', await saved(f, c => widget(c, 'price-check').lockedInitialSearch === true))
  finds.check('the small card goes off', await turn(p, CARD, false) && await saved(f, c => widget(c, 'price-check').wokeNinjaInstant === false), show(pc().wokeNinjaInstant))
  finds.check('then currency comes in the window', await check(p, ctx, 'money') === 'window', names(p))
  finds.check('and is not searched by itself', !await listed(p, 2500), names(p))
  await p.keep('no-card')

  await page(p, 'Price check')
  finds.check("poe.ninja's price first goes off", await turn(p, FIRST, false) && await saved(f, c => widget(c, 'price-check').wokeNinjaFirst === false), show(pc().wokeNinjaFirst))
  finds.check('with it off the small card has no switch', await p.wait(async () => await isOn(p, CARD) === null, 1500))
  finds.check('then currency comes in the window too', await check(p, ctx, 'money') === 'window', names(p))
  await sleep(1500)
  await p.keep('no-ninja-first')

  await page(p, 'Price check')
  await turn(p, FIRST, true)
  await turn(p, CARD, true)
  await write(p, of('Extra time to prevent spurious Rate limiting'), '5')
  finds.check('the extra wait is saved', await saved(f, c => widget(c, 'price-check').apiLatencySeconds === 5), show(pc().apiLatencySeconds))
  finds.check('all on again, currency is on the small card', await check(p, ctx, 'money') === 'card', names(p))
  await mustCheck(p, ctx, 'itself')
  finds.check('and it is searched by itself again', await listed(p), `${names(p)}; at first ${had}`)
  finds.unproven('each switch did its part; that the rest of the panel is unchanged is for a person to see in the pictures')
})

const pinned = part('price-check-pinned', 60, 'The mouse resting on a pinned price check has its clicks there and the game keeps the keyboard; a box to type in gets it once clicked, until the mouse leaves; unpinned there it goes with the mouse.', null, async (p, finds, ctx) => {
  // The clock and its like: where nothing of ours is.
  const beside = () => p.act(`move ${Math.round(ctx.screen.w * 0.5)} ${ctx.screen.h - 40}`)
  const keeps = async what => {
    await p.got()
    await p.key('Q')
    const got = await p.got()
    finds.check(`${what}: the game is in front and gets a key`, await p.front() && /\bQ\b/.test(got), got)
    finds.check(`${what}: and no click`, !got.includes('click'), got)
  }
  await mustCheck(p, ctx, 'ring')
  await p.key('Ctrl+P')
  await beside()
  await p.overlay(false)
  if (!windowUp(p)) throw new NotReached(`the pinned check went: ${names(p)}`)
  await p.act(`move ${middle(p.place('overlay', 'name')).map(Math.round).join(' ')}`)
  await sleep(900)
  await keeps('the mouse rests on it')
  await p.tap('overlay', 'league')
  finds.check('a click there is its own: the list of leagues opens', await p.at('overlay', 'league-menu'), names(p))
  await keeps('after that click')
  await p.keep('leagues')
  await p.tap('overlay', 'league')
  await p.gone('overlay', 'league-menu', 1500)
  const box = p.places('overlay').find(a => /^min-/.test(a[0]))
  if (!box) throw new NotReached(`no number to type in: ${names(p)}`)
  await p.click(middle(box[1]))
  finds.check('a box to type in gets the keyboard', await p.wait(async () => !await p.front(), 2000))
  await beside()
  finds.check('and the game has it again when the mouse leaves', await p.wait(() => p.front(), 2000))
  finds.check('the window stays', windowUp(p), names(p))
  await p.act(`move ${middle(p.place('overlay', 'name')).map(Math.round).join(' ')}`)
  await sleep(900)
  await p.tap('overlay', 'pin')
  await sleep(500)
  finds.check('unpinned by a click it is there as long as the mouse is', windowUp(p), names(p))
  await beside()
  finds.check('and goes with it', await p.wait(() => !windowUp(p), 2000), names(p))
  finds.check('with the game in front', await p.front())
}, { covers: [] })

const file = part('settings-file', 170, 'A setting changed a second before the app is ended is there after, the file is whole each time, and a start while another program holds the file has the settings, resets nothing and saves again once it is let go.', 'A PC that loses its power.', async (p, finds, ctx, s) => {
  const at = path.join(s.kept, 'apt-data/config.json')
  await page(p, 'Look & icon row')
  const SW = of('Put back what was on the clipboard'), was = await isOn(p, SW)
  if (was === null) throw new NotReached('the clipboard switch is not on the page')
  finds.check('a switch is clicked', await turn(p, SW, !was))
  await sleep(1000)
  const q = await ctx.again({ crash: true })
  finds.check('the file is whole after the app was ended', config(s), fs.existsSync(at) ? `${fs.statSync(at).size} bytes` : 'no file')
  finds.check('with the change in it', config(s)?.restoreClipboard === !was, show(config(s)?.restoreClipboard))
  await page(q, 'Look & icon row')
  finds.check('and on the page', await isOn(q, SW) === !was)
  finds.check('nothing was reset: setup counts as done, and the widgets are there', config(s)?.woke?.setupDone === true && (config(s)?.widgets.length ?? 0) > 10, `${config(s)?.widgets.length} widgets`)
  await sleep(1500)

  // Another program may read it, but nobody can write it or put another in its place.
  let held = null, text = ''
  let r
  try {
    r = await ctx.again({ before: () => { text = fs.readFileSync(at, 'utf8'); held = hold(at, 90) } })
    await page(r, 'Look & icon row')
    finds.check('held by another program, it starts with the settings', await isOn(r, SW) === !was)
    await turn(r, SW, was)
    await sleep(2500)
    finds.check('what is changed now is not in the file yet, which is as it was', fs.readFileSync(at, 'utf8') === text, `${text.length} characters, then ${fs.statSync(at).size}`)
  } finally { held?.kill() }
  await sleep(1000)
  finds.check('let go, it saves by itself what was changed meanwhile', await saved(files(r, s), c => c.restoreClipboard === was), show(config(s)?.restoreClipboard))
  const LATER = of('Say when the overlay is ready'), other = await isOn(r, LATER)
  await turn(r, LATER, !other)
  finds.check('let go, the next change saves both', await saved(files(r, s), c => c.restoreClipboard === was && c.showAttachNotification === !other), show([config(s)?.restoreClipboard, config(s)?.showAttachNotification]))
  const broken = fs.readdirSync(path.dirname(at)).filter(n => n.includes('broken'))
  finds.check('and none was put aside as damaged', !broken.length, broken.join(', '))
  await sleep(1000)
  // Its own `before` would hold the file again.
  const last = await ctx.again({ before: () => {} })
  await page(last, 'Look & icon row')
  finds.check('the start after has both, with no reset', await isOn(last, SW) === was && await isOn(last, LATER) === !other && config(s)?.woke?.setupDone === true)
})

/** What the price check measures now, and pictures of it and of the toolbar with the overlay open. */
async function look (p, ctx, name) {
  await mustCheck(p, ctx, 'belt')
  await search(p)
  await p.act('move 5 5')
  await sleep(500)
  const picture = await p.shot(`check-${name}`), filters = p.place('overlay', 'filters'), one = rows(p).filter(r => !r.on).map(r => r.box[3])
  await shut(p)
  await p.overlay(true)
  await sleep(700)
  await p.keep(`toolbar-${name}`)
  return { picture, filters, wide: filters[2], tall: one.length ? Math.min(...one) : 0 }
}
const LOOK = 'Look & icon row', SIZE = of('UI size')
/** The sizes of each part are folded for a new player. */
async function fineTune (p) { if (await valueOf(p, of('Text size')) === null) await button(p, 'Fine-tune each part') }
/** How tall a line of Market's table is: "Row density" is for the tables of the tools, and the price check has none. */
async function marketLine (p, name) {
  await must(p, MARKET, 'market')
  // The last may be cut off by the list's end.
  const all = () => p.places('overlay').filter(a => /^row-\d+$/.test(a[0]) && within(p.place('overlay', MARKET) ?? [0, 0, 0, 0], a[1])).sort((a, b) => a[1][1] - b[1][1]).slice(0, -1).map(a => a[1][3])
  if (!await p.wait(() => all().length > 2, 9000)) throw new NotReached(`Market has no rows to measure: ${names(p)}`)
  await p.keep(`market-${name}`)
  const tall = Math.min(...all())
  await shutOwn(p, MARKET)
  return tall
}
const looking = part('look-settings', 340, "UI size, text size, panel opacity, the other window art and the unit of prices each change the price check over the game, dense rows make the lines of Market's table lower, own colours are kept, and the looks hold after a restart.", '', async (p, finds, ctx, s) => {
  const f = files(p, s), kept = (key, is) => p.wait(() => is(looks(s)[key]), 5000, 150)
  const share = (a, b) => b.picture.changed(a.picture, a.filters).share
  const plain = await look(p, ctx, 'before')

  await page(p, LOOK)
  const size = await slide(p, SIZE, 125)
  finds.check('UI size goes to about 125 %, and is kept', Math.abs(size - 125) <= 5 && await kept('woke.uiSize', v => +v === size), `${size}, ${show(looks(s))}`)
  const big = await look(p, ctx, 'size')
  finds.check('the price check is that much wider', big.wide > plain.wide * 1.12, `${plain.wide}, then ${big.wide}`)
  await page(p, LOOK)
  const back = await slide(p, SIZE, 100)
  await fineTune(p)
  const words = await slide(p, of('Text size'), 140)
  finds.check('text size goes to about 140 %, and is kept', words >= 130 && await kept('woke.textScale', v => +v === words), `${words}, UI size ${back}`)
  const texts = await look(p, ctx, 'text')
  finds.check('the mods of the price check are taller', plain.tall > 0 && texts.tall > plain.tall * 1.1, `${plain.tall}, then ${texts.tall}`)
  await page(p, LOOK)
  await slide(p, of('Text size'), 100)

  await shutSettings(p)
  const usual = await marketLine(p, 'usual')
  await page(p, LOOK)
  await press(p, of('Row density'), 'Compact')
  finds.check('dense rows are kept', await kept('woke.density', v => v === 'compact'), show(looks(s)))
  await shutSettings(p)
  const dense = await marketLine(p, 'dense')
  // 24 in place of 28.
  finds.check("the lines of Market's table are that much lower", Math.abs(dense / usual - 24 / 28) < 0.05, `${usual}, then ${dense}`)
  await page(p, LOOK)
  await press(p, of('Row density'), 'Comfortable')

  const thin = await slide(p, of('Panel opacity'), 40)
  finds.check('the opacity is kept', thin < 60 && await kept('woke.panelOpacity', v => +v === thin), `${thin}, ${show(looks(s))}`)
  const through = await look(p, ctx, 'opacity')
  finds.check('the price check is see-through', share(plain, through) > 0.2, `${pct(share(plain, through))} of it changed`)
  await page(p, LOOK)
  await slide(p, of('Panel opacity'), 100)

  const art = ctx.game === 1 ? 'poe2' : 'poe1', key = ctx.game === 1 ? 'woke.uiArt' : 'woke.uiArt.poe2'
  await press(p, of('theme'), art === 'poe2' ? 'PoE 2' : 'PoE 1')
  finds.check('the other window art is kept', await kept(key, v => v === art), show(looks(s)))
  const frame = await look(p, ctx, 'art')
  finds.check('the price check has another frame', share(plain, frame) > 0.03 || frame.picture.changed(plain.picture, [plain.filters[0] - 20, plain.filters[1] - 90, plain.filters[2] + 40, 90]).share > 0.1, `${pct(share(plain, frame))} of it changed`)

  await page(p, LOOK)
  finds.check('own colours go on', await turn(p, of('Own colours for the app'), true) && await kept('woke.appColors', v => !!v), show(looks(s)))
  await p.keep('colours-page')
  await page(p, 'Game & league')
  await press(p, of('Prices in'), ctx.game === 1 ? 'Divines' : 'Chaos')
  const unit = ctx.game === 1 ? 'div' : 'chaos'
  finds.check('the unit of prices is saved', await saved(f, c => c.woke.priceUnit?.[`poe${ctx.game}`] === unit), show(config(s)?.woke.priceUnit))
  const last = await look(p, ctx, 'unit')
  await check(p, ctx, 'money')
  await p.keep('unit-card')
  await shut(p)

  const now = show(looks(s))
  await sleep(1500)
  const q = await ctx.again(), later = await look(q, ctx, 'restarted')
  finds.check('the looks are the same after a restart', show(looks(s)) === now, `${now}, then ${show(looks(s))}`)
  // As it was last: the unit can make a line of it wrap.
  const same = later.picture.changed(last.picture, last.filters).share
  finds.check('and the price check has that frame again', Math.abs(later.wide - last.wide) <= 2 && same < 0.25, `${pct(same)} is another`)
  finds.unproven('a person has to see in the pictures that no text is cut off, and that the dense rows, the colours and the unit look right')
})

/** What's new put away by its menu: how tall the Undo of the note is then. Ctrl + Z brings the icon back. */
async function noteTall (p, name) {
  const NEWS = 'icon whats-new'
  await p.overlay(true)
  if (!await p.at('dock', NEWS, 6000)) throw new NotReached("no icon of What's new to put away")
  await sleep(600)
  await p.act(`right ${middle(p.place('dock', NEWS)).map(Math.round).join(' ')}`)
  if (!await p.at('overlay', 'dismiss-0', 3000)) throw new NotReached(`its menu has nothing to put it away: ${names(p)}`)
  await sleep(300)
  await p.tap('overlay', 'dismiss-0')
  if (!await p.at('overlay', 'button undo', 3000)) throw new NotReached(`no note with an Undo came: ${names(p)}`)
  await sleep(300)
  const box = p.place('overlay', 'button undo')
  await p.keep(name)
  await p.key('Ctrl+Z')
  if (!box || !await p.at('dock', NEWS, 3000)) throw new NotReached('the note went before it was measured, or its icon stayed away')
  return box[3]
}
const motion = part('look-settings/motion', 260, 'With Animations off a price check and the filter don\'t move: two pictures 200 ms apart are the same. The icons over the game wear a colour of your own. Panel size 160 % is kept, and a note grows with it.', "Windows' own Animation effects aren't switched off: that is a setting of this PC. How the colours and the big note look is for a person to see.", async (p, finds, ctx, s) => {
  const f = files(p, s)
  await p.overlay(false)
  if (!await p.at('dock', 'icon net-worth', 10000)) throw new NotReached('no icon of Net worth to look at')
  await p.act('move 5 5')
  await sleep(600)
  const plain = await p.shot('icons-plain')
  await page(p, LOOK)
  finds.check('Animations go off', await turn(p, of('Animations'), false) && await saved(f, c => c.animations === false), show(config(s)?.animations))
  await turn(p, of('Own colours for the app'), true)
  // The first, Gold, looks as without any.
  await press(p, of('Presets'), 'Azure')
  finds.check('Azure is kept', await p.wait(() => (looks(s)['woke.appColors'] ?? '').includes('#4aa8f0'), 5000), show(looks(s)))
  await mustCheck(p, ctx, 'belt')
  await search(p)
  await p.act('move 5 5')
  await sleep(600)
  const still = async (name, box) => {
    const a = await p.shot(`${name}-1`)
    await sleep(200)
    const c = (await p.shot(`${name}-2`)).changed(a, box)
    finds.check(`${name}: nothing moves`, c.all > 5000 && c.share < 0.002, `${pct(c.share)} of ${c.all} pixels`)
  }
  await still('price-check', p.place('overlay', 'filters'))
  await shut(p)
  await sleep(600)
  await p.keep('icons-in-own-colours')
  const worn = (await p.shot('icons-azure')).changed(plain, p.place('dock', 'icon net-worth'))
  finds.check('the icons over the game wear it', worn.share > 0.02, `${pct(worn.share)} of the icon is another`)
  await p.key('Alt+Shift+F')
  if (!await p.at('overlay', 'loot-filter', 8000) || !await p.at('overlay', 'how', 8000)) throw new NotReached(`the filter's window didn't open: ${names(p)}`)
  await sleep(1500)
  await p.act('move 5 5')
  await sleep(500)
  await still('filter', p.place('overlay', 'loot-filter'))
  await p.tap('overlay', 'close')
  await p.gone('overlay', 'loot-filter')

  await page(p, LOOK)
  await fineTune(p)
  await turn(p, of('Match the game window'), false)
  const usual = await slide(p, of('Panel size'), 100)
  await shutSettings(p)
  const small = await noteTall(p, 'panels-100')
  await page(p, LOOK)
  const scale = await slide(p, of('Panel size'), 160)
  finds.check('Panel size goes to 160 %, and is kept', scale >= 150 && await p.wait(() => +looks(s)['woke.uiScale'] === scale, 5000), `${scale}, ${show(looks(s))}`)
  await shutSettings(p)
  const big = await noteTall(p, 'panels-160')
  finds.check('a note is that much bigger', Math.abs(big / small - scale / usual) < 0.15, `${small} at ${usual} %, then ${big} at ${scale} %`)
  finds.unproven("how the icons' colours and the big note look is for a person to see")
})

const newKey = part('picking-a-new-hotkey', 120, "The price check's field takes Ctrl + Alt + J, which then checks and the old key doesn't; Escape in a waiting field changes nothing and leaves Settings open.", '', async (p, finds, ctx, s) => {
  const f = files(p, s), CELL = of('Price check'), field = q => valueOf(q, CELL)
  const wait = async () => { const cell = await seen(p, CELL); return p.places('overlay', 'words').some(w => within(cell, w[1]) && w[0].startsWith('Press a key')) }
  await page(p, 'Hotkeys')
  const old = await field(p)
  if (!/Ctrl.*D/.test(old ?? '')) throw new NotReached(`the price check's field says ${old}`)
  await press(p, CELL)
  if (!finds.check('a click on the field waits for a key', await p.wait(wait, 1500))) return
  await p.key('Escape')
  finds.check('Escape ends that', await p.wait(async () => !await wait(), 1500))
  finds.check('the field is as it was', await field(p) === old, await field(p))
  finds.check('and Settings stays open', up(p) && !await p.front())
  await press(p, CELL)
  await p.wait(wait, 1500)
  await p.key('Ctrl+Alt+J')
  finds.check('it takes the new key', await p.wait(async () => /Ctrl.*Alt.*J/.test(await field(p) ?? ''), 1500), await field(p))
  finds.check('and saves it', await saved(f, c => widget(c, 'price-check').hotkeyLocked === 'Ctrl + Alt + J'), show(widget(config(s), 'price-check')?.hotkeyLocked))
  await p.keep('new-key')
  await sleep(500)
  finds.check('the new key checks an item', await check(p, ctx, 'ring', 'Ctrl+Alt+J') === 'window' && p.said('check: copied'), names(p))
  finds.check('the old key does nothing', await check(p, ctx, 'ring', 'Ctrl+D') === null && !p.said('check: copied'), names(p))
  await page(p, 'Hotkeys')
  await press(p, CELL)
  await p.wait(wait, 1500)
  await p.key('Ctrl+D')
  finds.check('the old key put back is saved', await saved(f, c => widget(c, 'price-check').hotkeyLocked === 'Ctrl + D'), await field(p))
  finds.check('and checks again', await check(p, ctx, 'ring', 'Ctrl+D') === 'window', names(p))
  await shut(p)
})

const appLog = part('app-log', 60, 'With the key switch on, F8, Home and End pressed in the game are on the page and in native-log.txt; off again, no more.', 'Keys that type are only ever called "a key", in both: their names are never written.', async (p, finds, ctx, s) => {
  const SWITCH = of('Record all key presses'), KEYS = ['F8', 'Home', 'End']
  const on = () => isOn(p, SWITCH)
  const inFile = () => fs.readdirSync(s.kept).filter(n => n.startsWith('native-log')).map(n => fs.readFileSync(path.join(s.kept, n), 'utf8')).join('\n')
  const inPage = async () => { await seen(p, of('Log')); return /^text ([^]*)/m.exec(p.places('overlay', 'words').find(w => w[0].startsWith('text '))?.[0] ?? '')?.[1] ?? '' }
  const count = (t, k) => t.split('\n').filter(l => l.includes(`key ${k} down`)).length
  await page(p, 'Troubleshooting')
  finds.check('the page shows the log', (await inPage()).length > 200, `${(await inPage()).length} characters`)
  await press(p, SWITCH)
  if (!finds.check('the switch goes on', await p.wait(on, 1500))) return
  await sleep(600)
  await p.overlay(false)
  for (const k of KEYS) { await p.key(k); await sleep(150) }
  await sleep(500)
  await page(p, 'Troubleshooting')
  const [there, kept] = [await inPage(), inFile()]
  for (const k of KEYS) {
    finds.check(`${k} is on the page once`, count(there, k) === 1, String(count(there, k)))
    finds.check(`${k} is in the file once`, count(kept, k) === 1, String(count(kept, k)))
  }
  await p.keep('log')
  await press(p, SWITCH)
  finds.check('the switch goes off', await p.wait(async () => await on() === false, 1500))
  await sleep(600)
  await p.overlay(false)
  await p.got()
  for (const k of KEYS) { await p.key(k); await sleep(150) }
  const got = await p.got()
  // It says F8 by its number's letter, w.
  finds.check('the game still gets those keys', /\bw Home End/.test(got), got)
  await sleep(500)
  await page(p, 'Troubleshooting')
  const later = await inPage()
  finds.check('no more of them on the page', KEYS.every(k => count(later, k) === 1), KEYS.map(k => `${k} ${count(later, k)}`).join(', '))
  finds.check('nor in the file', count(inFile(), 'F8') === 1, String(count(inFile(), 'F8')))
})

const performance = part('performance-page', 60, 'The page has the times of this start and the memory and CPU of the app as numbers over 0.', 'Whether they are right.', async (p, finds, ctx) => {
  await check(p, ctx, 'ring')
  await shut(p)
  await page(p, 'Performance')
  const ADV = of('Advanced'), NUMBERS = of('This session')
  finds.check('Advanced opens the numbers', await turn(p, ADV, true))
  // The first sample comes 15 s after the start.
  const report = () => p.places('overlay', 'words').find(w => w[0].startsWith('text '))?.[0] ?? ''
  await seen(p, NUMBERS)
  const now = () => /now ([\d.]+)%, ([\d.]+) MB/.exec(report())?.slice(1).map(Number) ?? null
  const [cpu, mb] = await p.wait(now, 25000, 500) || []
  finds.check('memory is a number over 0', mb > 0, `${mb} MB`)
  finds.check('and CPU one from 0 up', cpu >= 0, `${cpu} %`)
  const all = report(), cells = all.split(/\n|: | \/ /)
  finds.check('nothing is NaN or undefined', !/NaN|undefined|Infinity/.test(all), /.*(NaN|undefined|Infinity).*/.exec(all)?.[0])
  finds.check('the times are there, over 0', cells.filter(c => parseFloat(c) > 0).length > 5, cells.slice(0, 40).join(' | '))
  finds.check('the price check just done is one of them', cells.some(c => c.includes('price check ready')), cells.slice(0, 60).join(' | '))
  await p.keep('performance')
  await turn(p, ADV, false)
})

const off = part('tool-hotkeys/switched-off', 170, "Switched off on All modules, a tool's part of the price check is gone, and back when it's on: the Craft button in both games; Stacked decks' chip and the Nightmare strip in PoE 1.", '', async (p, finds, ctx, s) => {
  const f = files(p, s)
  const tools = [['Craft', 'craft', 'ring', 'craft'], ...(ctx.game === 1 ? [['Stacked decks', 'stacked-decks', 'items/currency-stacked-deck.txt', 'deck'], ['Boss runs', 'boss-runs', 'items/map-nightmare-330.txt', 'nightmare-fold']] : [])]
  const shows = async (item, name, ms) => { if (!await check(p, ctx, item)) throw new NotReached(`${item} gave no price check`); return !!await p.at('overlay', name, ms) }
  for (const [tool, id, item, name] of tools) {
    finds.check(`${tool} on: ${name} is there`, await shows(item, name, 6000), names(p))
    await p.keep(`${id}-on`)
    await page(p, 'All modules')
    const sw = of(tool)
    finds.check(`${tool} goes off`, await turn(p, sw, false) && await saved(f, c => (c.woke.off ?? []).includes(id)), show(config(s)?.woke.off))
    finds.check(`${tool} off: ${name} is gone`, !await shows(item, name, 2500), names(p))
    await p.keep(`${id}-off`)
    await page(p, 'All modules')
    finds.check(`${tool} goes on again`, await turn(p, sw, true) && await saved(f, c => !(c.woke.off ?? []).includes(id)), show(config(s)?.woke.off))
    finds.check(`${tool} on again: ${name} is back`, await shows(item, name, 6000), names(p))
  }
  await shut(p)
})

const RED = (r, g, b) => r > 170 && g < 135 && b < 125 && r - g > 70
const oneSet = part('map-and-item-strips/one-set', 150, "A mod rated Bad in Map mods has a red edge in the price check's box, its right-click menu there changes the rating in the window too, and both keep it over a restart.", '', async (p, finds, ctx, s) => {
  const mod = MOD[ctx.game]
  const list = async q => { await must(q, MAP, 'map mods'); await find(q, mod.type) }
  const now = () => ratingOf(s, ctx.game)
  const chips = q => q.places('overlay').filter(a => /^rate-\d+$/.test(a[0]))
  // The box has a row for each of the map's mods, with its rating as the colour of the row's left edge.
  const mods = q => q.places('overlay').filter(a => /^(map|must|never)-mod-\d+$/.test(a[0]))
  // A row's place begins inside its edge, which is 3 wide: this is the middle of that.
  const z = ctx.screen.dpi / 96, edge = ([x, y, , h]) => [x - Math.round(2 * z), y + 3, Math.round(z), h - 6]
  const bad = async (q, name, inWindow = false) => {
    await q.act('move 5 5'); await sleep(400)
    const pic = await q.shot(name), row = inWindow ? rowOf(q, mod.words) : null
    if (inWindow && row === null) throw new NotReached(`Map mods lists no mod with "${mod.type}"`)
    if (!inWindow) {
      // Each has an edge, brown where it isn't rated: without one this looks at the wrong place.
      const bare = mods(q).filter(([, b]) => pic.share(edge(b), (r, g, b) => r + g + b > 150).share < 0.6)
      if (bare.length) throw new NotReached(`no edge is seen on ${bare.map(a => a[0]).join(', ')}`)
      return mods(q).filter(([, b]) => pic.share(edge(b), RED).share > 0.6)
    }
    return chips(q).filter(a => a[0] === `rate-${row}` && pic.share(a[1], RED).share > 0.04)
  }
  const strip = async q => {
    await mustCheck(q, ctx, 'map')
    if (!await q.wait(() => mods(q).length, 3000)) throw new NotReached(`the box lists no mods: ${names(q)}`)
    await sleep(400)
  }
  await strip(p)
  const none = await bad(p, 'strip-before')
  finds.check('before, no mod is Bad on the strip', !none.length, `${none.length} of ${mods(p).length}`)
  await shut(p)
  const free = now()
  if (free !== 'ok') throw new NotReached(`the mod is rated ${free} already on a new player's`)
  await list(p)
  await rate(p, mod.words)
  await p.wait(() => now() !== 'ok', 4000)
  const first = now()
  if (!finds.check('a click in Map mods rates it Bad', first === 'deadly', first)) return
  await p.keep('window-bad')
  await shutOwn(p, MAP)
  await strip(p)
  const one = await bad(p, 'strip-bad')
  if (!finds.check('the strip has one Bad mod', one.length === 1, `${one.length} of ${mods(p).length}`)) return
  await p.act(`right ${middle(one[0][1]).map(Math.round).join(' ')}`)
  // Unwanted, Care, Wanted, Not rated: the third.
  if (!finds.check('a right-click on it opens its ratings', await p.at('overlay', 'map-menu-2', 3000), names(p))) return
  await p.tap('overlay', 'map-menu-2')
  await sleep(700)
  finds.check('Wanted there takes the red off', !(await bad(p, 'strip-next')).length)
  await p.wait(() => now() !== first, 4000)
  const next = now()
  await shut(p)
  finds.check('and is saved as another rating', next !== first && next !== 'ok', `${first}, then ${next}`)
  await list(p)
  finds.check('the window has no Bad on it either', !(await bad(p, 'window-next', true)).length, names(p))
  await shutOwn(p, MAP)
  await sleep(1500)
  const q = await ctx.again()
  finds.check('after a restart too', now() === next, `${next}, then ${now()}`)
  await strip(q)
  finds.check('and the strip has it as well', mods(q).length > 0 && !(await bad(q, 'strip-restarted')).length, names(q))
  await q.keep('strip-restarted-look')
  await shut(q)
})

const SCAN = of('Start in maps')
const essence = part('essence-scan/settings-words', 45, 'Settings say that the scan uses about 40 MB, as native does, and not the 430 of today\'s app.', 'What it really uses.', async (p, finds) => {
  await page(p, 'Essence scan')
  // Its words are the help of a row, which a new player has only once the tool is added.
  if (await valueOf(p, SCAN) === null) await button(p, 'Add Essence scan')
  if (!await p.wait(async () => await valueOf(p, SCAN) !== null, 4000, 300)) throw new NotReached(`no row of the scan: ${text(p)}`)
  const row = await seen(p, SCAN), help = p.places('overlay').find(a => within(row, a[1]) && a[0].endsWith('-hint'))
  if (!help) throw new NotReached('its row has no help')
  await p.act(`move ${middle(help[1]).map(Math.round).join(' ')}`)
  const line = await p.wait(() => p.places('overlay', 'words').find(w => /MB more memory/.test(w[0]))?.[0], 3000)
  finds.check('the page says about 40 MB', /about 40 MB/.test(line ?? ''), line ?? 'no such line')
}, { games: [1] })

const TIPS = of('Tips')
const tour = p => p.place('overlay', 'tour')
const tips = part('tips-and-tours', 200, "With Tips off the third price check has no tour and the filter opens without one; on again both come, and after a restart what wasn't seen yet still does.", "The short lines at the foot of a window, and those of the tools' own pages, are for the pictures. A button's own tooltip isn't one of the Tips and always shows.", async (p, finds, ctx, s) => {
  const f = files(p, s)
  const filter = async q => {
    await shut(q)
    await q.key('Alt+Shift+F')
    if (!await q.at('overlay', 'how', 9000)) throw new NotReached(`the filter's window didn't open: ${names(q)}`)
    await sleep(1800)
    return !!tour(q)
  }
  const leave = async q => { await q.key('Escape'); if (!await q.gone('overlay', 'loot-filter', 1500)) await q.tap('overlay', 'close'); await q.gone('overlay', 'loot-filter'); await q.overlay(false) }
  await page(p, LOOK)
  finds.check('Tips go off', await turn(p, TIPS, false) && await saved(f, c => c.woke.hints?.off === true), show(config(s)?.woke.hints))
  for (let i = 1; i <= 4; i++) { await mustCheck(p, ctx, 'ring'); finds.check(`off: check ${i} has no tour`, !await p.at('overlay', 'tour', 700)) }
  await p.keep('off-check')
  finds.check('off: the filter has no tour', !await filter(p))
  await p.keep('off-filter')
  await leave(p)
  const q = await ctx.again()
  await page(q, LOOK)
  finds.check('off holds over a restart', await isOn(q, TIPS) === false)
  finds.check('Tips go on', await turn(q, TIPS, true) && await saved(files(q, s), c => c.woke.hints?.off !== true), show(config(s)?.woke.hints))
  const came = []
  for (let i = 1; i <= 4 && !came.length; i++) { await mustCheck(q, ctx, 'ring'); if (await q.at('overlay', 'tour', 1200)) came.push(i) }
  finds.check('on: the tour comes with the third check', came[0] === 3, `check ${came[0] ?? 'none of 4'}`)
  await q.keep('on-check')
  if (came.length) { await q.tap('overlay', 'tour-got'); finds.check('Got it ends it', await q.gone('overlay', 'tour')) }
  const last = await ctx.again()
  await mustCheck(last, ctx, 'ring')
  finds.check('after a restart it does not come again', !await last.at('overlay', 'tour', 1000))
  finds.check("the filter's own, not seen yet, does", await filter(last), names(last))
  await last.keep('on-filter')
  await leave(last)
})

const inMap = part('tips-and-tours/map', 120, "In a map three price checks show no tour; in a hideout the next one does.", 'The area is a line in the game\'s log, not a real one. The short tips at the foot of a window are in the pictures.', async (p, finds, ctx, s) => {
  const AREA = { 1: [['MapWorldsStrand', 'Strand', 83], ['HideoutLuxurious', 'Luxurious Hideout', 60]], 2: [['MapHiddenGrotto', 'Hidden Grotto', 79], ['HideoutFelled', 'Felled Hideout', 65]] }[ctx.game]
  const enter = async ([id, name, level], n) => { ctx.logged(s.kept, ctx.game, [`Generating level ${level} area "${id}" with seed ${4000 + n}`, ctx.game === 2 ? `[SCENE] Set Source [${name}]` : `: You have entered ${name}.`]); await sleep(2500) }
  // The key that shuts when the mouse leaves keeps the game in front: with the other one the overlay is open, and tips may show.
  const press = async () => {
    await shut(p)
    await p.item(ITEMS[ctx.game].ring)
    await p.key('Alt+K')
    if (!await p.wait(() => windowUp(p), 6000)) throw new NotReached(`no price check: ${names(p) || 'nothing is up'}`)
    await sleep(900)
    return !!tour(p)
  }
  await enter(AREA[0], 1)
  for (let i = 1; i <= 4; i++) finds.check(`in the map, check ${i} has no tour`, !await press())
  finds.check('and the game stays in front', await p.front())
  await p.keep('map')
  await enter(AREA[1], 2)
  finds.check('in the hideout it comes', await press() || !!await p.at('overlay', 'tour', 1500), names(p))
  await p.keep('hideout')
  await shut(p)
})

// ---- many changes at once ----

const LINES = ['Put back what was on the clipboard', 'Say when the overlay is ready'].map(l => of(l))
const MOVED = [['woke-regex-library', 'Regex library'], ['woke-pob-builds', 'PoB builds'], ['woke-boss-runs', 'Boss runs'], ['woke-market-tracker', 'Market']]
const NEAR = 40
const hurry = part('settings-in-a-hurry', 280, "Four tools opened, moved and shut one right after the other, three times over, with two switches of Settings between: every last place and switch is in the file, on the screen when each is opened again, and after a restart. So is a change made right before the app quits, and a tool stays shut that was shut.", "A window that this build draws itself: these are the page's. Two changes at the very same moment: that is tried in every order by crates/pages/tests and renderer/test/woke/native-unsaved.test.ts.", async (p, finds, ctx, s) => {
  const tools = MOVED.map(([type, name]) => ({ type, name }))
  /** Its title's bar and its cross. */
  const own = (q, t, name) => { const w = q.place('overlay', t.type); return w && q.inside('overlay', w, name) }
  const bar = (q, t) => own(q, t, 'title')
  // No waiting but for what a hand needs: the window, and that it moved.
  const open = async (q, t) => {
    await q.overlay(true)
    await q.allTools()
    await q.act(`type ${t.name.toLowerCase()}`)
    await sleep(150)
    await q.key('Enter')
    if (!await q.wait(() => bar(q, t), 10000, 30)) throw new NotReached(`${t.name} didn't open: ${q.tools()}, ${names(q)}`)
  }
  const shutIt = async (q, t) => {
    const b = own(q, t, 'close')
    if (!b) throw new NotReached(`${t.name} has no button to shut it`)
    await q.click(middle(b))
  }
  const spot = (i, n) => [140 + i * 60 + (n % 2) * 260, 70 + i * 40 + n * 60]
  const move = async (q, t, [x, y]) => {
    const was = bar(q, t), hold = [was[0] + 90, was[1] + Math.round(was[3] / 2)]
    // It may stand about there already.
    if (Math.hypot(x - was[0], y - was[1]) < NEAR * 3) x += NEAR * 5
    await q.act(`drag ${hold.join(' ')} ${x + 90} ${Math.round(y + was[3] / 2)}`)
    let last
    // The app tells its last place a moment after the hand has let go: its cross is clicked where that is.
    const now = await q.wait(() => { const b = bar(q, t), still = String(b) === last; last = String(b); return b && still && Math.hypot(b[0] - was[0], b[1] - was[1]) > NEAR ? b : null }, 1500, 40)
    if (!now) throw new NotReached(`${t.name} didn't move from ${was}`)
    t.before = was
    t.at = now
  }
  const on = {}, switches = async (q, want) => {
    await page(q, 'Look & icon row')
    for (const sw of LINES) { await turn(q, sw, want); on[sw] = want }
    await shutSettings(q)
  }
  for (let n = 0; n < 3; n++) {
    for (const [i, t] of tools.entries()) {
      await open(p, t)
      await move(p, t, spot(i, n))
      await shutIt(p, t)
      if (i === 1) await switches(p, n % 2 === 0)
    }
  }
  await p.overlay(false)
  await sleep(3000)

  const places = () => Object.fromEntries(tools.map(t => [t.name, widget(config(s), t.type)?.anchor]))
  const right = async (q, when) => {
    const c = config(s)
    finds.check(`${when}: both switches are in the file`, c?.restoreClipboard === on[LINES[0]] && c?.showAttachNotification === on[LINES[1]], show([c?.restoreClipboard, c?.showAttachNotification, on]))
    finds.check(`${when}: the tools are shut in the file`, c && tools.every(t => widget(c, t.type)?.wmWants === 'hide'), show(tools.map(t => [t.name, widget(c, t.type)?.wmWants])))
    await q.overlay(true)
    await sleep(700)
    const up = tools.map(t => t.type).filter(t => q.place('overlay', t))
    finds.check(`${when}: and on the screen`, !up.length, show(up))
    for (const t of tools) {
      await open(q, t)
      await sleep(400)
      const b = bar(q, t)
      finds.check(`${when}: ${t.name} is where it was put last`, b && Math.hypot(b[0] - t.at[0], b[1] - t.at[1]) < NEAR, `${b}, put at ${t.at}, before that at ${t.before}`)
      await shutIt(q, t)
    }
    await page(q, 'Look & icon row')
    for (const sw of LINES) finds.check(`${when}: ${sw} is as clicked`, await isOn(q, sw) === on[sw], show(await isOn(q, sw)))
    await shutSettings(q)
  }
  await right(p, 'after the hurry')
  await p.keep('after-the-hurry')
  // Changed and gone: nothing waits for the file here.
  const last = tools[0]
  await open(p, last)
  await move(p, last, [520, 330])
  await shutIt(p, last)
  const q = await ctx.again(), had = places()
  await right(q, 'after a restart')
  await q.overlay(false)
  await sleep(1500)
  finds.check('and looking at them changed no place in the file', show(places()) === show(had), `${show(had)}, then ${show(places())}`)
}, { covers: [] })

export default [
  area('settings-pages', [appLog, performance, essence, newKey]),
  area('settings-check', [priceCheck]),
  area('settings-pinned', [pinned], { change: c => { c.woke.hints = without; widget(c, 'price-check').wokePinKey = 'Ctrl + P' } }),
  // The answers are saved ones, so a check may search by itself.
  area('settings-switches', [switches], { env: { WOKE_NO_SEARCH: undefined } }),
  area('settings-tools', [off]),
  area('settings-maps', [oneSet]),
  area('settings-look', [looking]),
  area('settings-motion', [motion], { change: c => { c.woke.hints = without; withFilter(c) }, before: kept => { for (const g of [1, 2]) fs.mkdirSync(gameFolder(kept, g), { recursive: true }) } }),
  area('settings-tips', [tips], { change: withFilter, before: kept => { for (const g of [1, 2]) fs.mkdirSync(gameFolder(kept, g), { recursive: true }) } }),
  area('settings-tips-map', [inMap], { change: c => Object.assign(widget(c, 'price-check'), { hotkey: 'K', hotkeyHold: 'Alt' }) }),
  area('settings-file', [file]),
  area('settings-hurry', [hurry], { change: c => { c.woke.hints = without; for (const [type, wmTitle] of MOVED) wants(c, type, { wmTitle, anchor: undefined }) } }),
  ...league,
  ...takeOver,
  ...oldSettings,
  ...desktop,
  ...filterFolder,
  ...last
]
