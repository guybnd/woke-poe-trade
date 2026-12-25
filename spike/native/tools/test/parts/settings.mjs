// The Settings pages: what is picked there is saved, holds over a restart, and the price check, the
// toolbar and the hotkeys follow it. The pages are asked through the tools' page, the rest by its
// places. How to write one: ../WRITING-PARTS.md.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part } from '../player.mjs'
import { sleep } from '../session.mjs'
import { gameFolder, withFilter } from './loot-filter.mjs'
import desktop from './desktop.mjs'
import filterFolder from './filter-folder.mjs'
import takeOver from './import.mjs'
import { wants } from './windows.mjs'
import { IN, ITEMS, TOP, area, check, config, files, hold, isOn, listed, looks, mustCheck, names, of, page, pct, press, row, rows, said, saved, search, seen, show, shut, slide, text, tickAlways, turn, widget, windowUp, without } from './settings-page.mjs'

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
  await press(p, '.w-apt-choice', 'Exact value')
  finds.check('the exact range is saved', await saved(f, c => widget(c, 'price-check').searchStatRange === 0), show(widget(config(s), 'price-check')?.searchStatRange))
  await press(p, '.w-apt-choice', 'Last character name')
  finds.check('the seller name is saved', await saved(f, c => widget(c, 'price-check').showSeller === 'ign'), show(widget(config(s), 'price-check')?.showSeller))
  await press(p, '.w-apt-choice', 'Divine Orb')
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
  const FIRST = `${of('poe.ninja price first')}`, CARD = `${of('Instant price card')}`, AUTO = '.w-apt-choice'
  finds.check("with all on, currency comes on the small card", await check(p, ctx, 'money') === 'card', names(p))
  await p.keep('all-on-card')
  await mustCheck(p, ctx, 'itself')
  finds.check('and what is sold by its name is searched by itself', await listed(p), names(p))
  const had = names(p)
  await p.keep('all-on-window')

  await page(p, 'Price check')
  await press(p, AUTO, 'Ctrl + D')
  finds.check('the search by itself is saved as off', await saved(f, c => widget(c, 'price-check').lockedInitialSearch === false), show(pc().lockedInitialSearch))
  await mustCheck(p, ctx, 'itself')
  const button = await p.at('overlay', 'search')
  finds.check('without it that waits for Search', button && !await listed(p, 2500), names(p))
  finds.check('and its window is all there', p.place('overlay', 'filters') && p.place('overlay', 'league'), names(p))
  await p.keep('no-search')
  if (button) { await p.tap('overlay', 'search'); finds.check('Search still searches', await listed(p), names(p)) }

  await page(p, 'Price check')
  await press(p, AUTO, 'Ctrl + D')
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
  await seen(p, 'input.w-16')
  await p.js(`(() => { const e = [...${TOP}.querySelectorAll('input.w-16')].at(-1); e.scrollIntoView({ block: 'center' }); e.focus(); e.select() })()`)
  await p.act('type 5')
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
  const was = await isOn(p, `${of('Put back what was on the clipboard')} .w-toggle`)
  if (was === null) throw new NotReached('the clipboard switch is not on the page')
  finds.check('a switch is clicked', await turn(p, `${of('Put back what was on the clipboard')} .w-toggle`, !was))
  await sleep(1000)
  const q = await ctx.again({ crash: true })
  finds.check('the file is whole after the app was ended', config(s), fs.existsSync(at) ? `${fs.statSync(at).size} bytes` : 'no file')
  finds.check('with the change in it', config(s)?.restoreClipboard === !was, show(config(s)?.restoreClipboard))
  await page(q, 'Look & icon row')
  finds.check('and on the page', await isOn(q, `${of('Put back what was on the clipboard')} .w-toggle`) === !was)
  finds.check('nothing was reset: setup counts as done, and the widgets are there', config(s)?.woke?.setupDone === true && (config(s)?.widgets.length ?? 0) > 10, `${config(s)?.widgets.length} widgets`)
  await sleep(1500)

  // Another program may read it, but nobody can write it or put another in its place.
  let held = null, text = ''
  const SW = `${of('Put back what was on the clipboard')} .w-toggle`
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
  const LATER = `${of('Say when the overlay is ready')} .w-toggle`, other = await isOn(r, LATER)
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
const LOOK = 'Look & icon row'
const looking = part('look-settings', 280, 'UI size, text size, dense rows, panel opacity, own colours, the other window art and the unit of prices each change the price check over the game, and the looks hold after a restart.', '', async (p, finds, ctx, s) => {
  const f = files(p, s), kept = (key, is) => p.wait(() => is(looks(s)[key]), 5000, 150)
  const share = (a, b) => b.picture.changed(a.picture, a.filters).share
  const plain = await look(p, ctx, 'before')

  await page(p, LOOK)
  const size = await slide(p, '#woke-ui-size', 125)
  finds.check('UI size goes to about 125 %, and is kept', Math.abs(size - 125) <= 5 && await kept('woke.uiSize', v => +v === size), `${size}, ${show(looks(s))}`)
  const big = await look(p, ctx, 'size')
  finds.check('the price check is that much wider', big.wide > plain.wide * 1.12, `${plain.wide}, then ${big.wide}`)
  await page(p, LOOK)
  const back = await slide(p, '#woke-ui-size', 100)
  if (!await p.js(`!!${TOP}.querySelector('#woke-text-scale')`)) await press(p, '#woke-size-fine-tune')
  const words = await slide(p, '#woke-text-scale', 140)
  finds.check('text size goes to about 140 %, and is kept', words >= 130 && await kept('woke.textScale', v => +v === words), `${words}, UI size ${back}`)
  const texts = await look(p, ctx, 'text')
  finds.check('the mods of the price check are taller', plain.tall > 0 && texts.tall > plain.tall * 1.1, `${plain.tall}, then ${texts.tall}`)
  await page(p, LOOK)
  await slide(p, '#woke-text-scale', 100)

  await press(p, `${of('Row density')} button`, 'Compact')
  finds.check('dense rows are kept', await kept('woke.density', v => v === 'compact'), show(looks(s)))
  await look(p, ctx, 'dense')
  await page(p, LOOK)
  await press(p, `${of('Row density')} button`, 'Comfortable')

  const thin = await slide(p, '#woke-panel-opacity', 40)
  finds.check('the opacity is kept', thin < 60 && await kept('woke.panelOpacity', v => +v === thin), `${thin}, ${show(looks(s))}`)
  const through = await look(p, ctx, 'opacity')
  finds.check('the price check is see-through', share(plain, through) > 0.2, `${pct(share(plain, through))} of it changed`)
  await page(p, LOOK)
  await slide(p, '#woke-panel-opacity', 100)

  const art = ctx.game === 1 ? 'poe2' : 'poe1', key = ctx.game === 1 ? 'woke.uiArt' : 'woke.uiArt.poe2'
  await press(p, 'label.w-slot', art === 'poe2' ? 'PoE 2' : 'PoE 1')
  finds.check('the other window art is kept', await kept(key, v => v === art), show(looks(s)))
  const frame = await look(p, ctx, 'art')
  finds.check('the price check has another frame', share(plain, frame) > 0.03 || frame.picture.changed(plain.picture, [plain.filters[0] - 20, plain.filters[1] - 90, plain.filters[2] + 40, 90]).share > 0.1, `${pct(share(plain, frame))} of it changed`)

  await page(p, LOOK)
  finds.check('own colours go on', await turn(p, `${of('Own colours for the app')} .w-toggle`, true) && await kept('woke.appColors', v => !!v), show(looks(s)))
  await p.keep('colours-page')
  await page(p, 'Game & league')
  await press(p, `${of('Prices in')} button`, ctx.game === 1 ? 'ivine' : 'haos')
  const unit = ctx.game === 1 ? 'div' : 'chaos'
  finds.check('the unit of prices is saved', await saved(f, c => c.woke.priceUnit?.[`poe${ctx.game}`] === unit), show(config(s)?.woke.priceUnit))
  await look(p, ctx, 'unit')
  await check(p, ctx, 'money')
  await p.keep('unit-card')
  await shut(p)

  const now = show(looks(s))
  await sleep(1500)
  const q = await ctx.again(), later = await look(q, ctx, 'restarted')
  finds.check('the looks are the same after a restart', show(looks(s)) === now, `${now}, then ${show(looks(s))}`)
  const same = later.picture.changed(frame.picture, frame.filters).share
  finds.check('and the price check has that frame again', Math.abs(later.wide - frame.wide) <= 2 && same < 0.25, `${pct(same)} is another`)
  finds.unproven('a person has to see in the pictures that no text is cut off, and that the dense rows, the colours and the unit look right')
})

const motion = part('look-settings/motion', 200, 'With Animations off a price check and the filter don\'t move: two pictures 200 ms apart are the same. Panel size 160 % is kept.', "Windows' own Animation effects aren't switched off: that is a setting of this PC. The colours on the icons over the game, and a note's size, are for a person to see.", async (p, finds, ctx, s) => {
  const f = files(p, s)
  await page(p, LOOK)
  finds.check('Animations go off', await turn(p, `${of('Animations')} .w-toggle`, false) && await saved(f, c => c.animations === false), show(config(s)?.animations))
  await turn(p, `${of('Own colours for the app')} .w-toggle`, true)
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
  await p.keep('icons-in-own-colours')
  await p.key('Alt+Shift+F')
  if (!await p.at('overlay', 'loot-filter', 8000) || !await p.at('overlay', 'how', 8000)) throw new NotReached(`the filter's window didn't open: ${names(p)}`)
  await sleep(1500)
  await p.act('move 5 5')
  await sleep(500)
  await still('filter', p.place('overlay', 'loot-filter'))
  await p.tap('overlay', 'close')
  await p.gone('overlay', 'loot-filter')

  await page(p, LOOK)
  if (!await p.js(`!!${TOP}.querySelector('#woke-ui-scale')`)) await press(p, '#woke-size-fine-tune')
  await turn(p, `${of('Match the game window')} .w-toggle`, false)
  const scale = await slide(p, '#woke-ui-scale', 160)
  finds.check('Panel size goes to 160 %, and is kept', scale >= 150 && await p.wait(() => +looks(s)['woke.uiScale'] === scale, 5000), `${scale}, ${show(looks(s))}`)
  await p.keep('panels-160')
  finds.unproven("the icons' colours and a note's size at 160 % are for a person to see")
})

/** The waiting field and what a field says now. */
const LABEL = '[data-hotkey-label="Price check"]', field = p => p.js(`${TOP}?.querySelector(${show(LABEL)})?.querySelector('button[title="Click, then press a key"], [data-takes-hotkey="all"]')?.innerText.replace(/\\s+/g, ' ').trim() ?? null`)
const newKey = part('picking-a-new-hotkey', 120, "The price check's field takes Ctrl + Alt + J, which then checks and the old key doesn't; Escape in a waiting field changes nothing and leaves Settings open.", '', async (p, finds, ctx, s) => {
  const f = files(p, s), wait = () => p.js(`!!${TOP}?.querySelector('[data-takes-hotkey="all"]')`)
  const CELL = `${LABEL} button[title="Click, then press a key"]`
  await page(p, 'Hotkeys')
  const old = await field(p)
  if (!/Ctrl.*D/.test(old ?? '')) throw new NotReached(`the price check's field says ${old}`)
  await press(p, CELL)
  if (!finds.check('a click on the field waits for a key', await p.wait(wait, 1500))) return
  await p.key('Escape')
  finds.check('Escape ends that', await p.wait(async () => !await wait(), 1500))
  finds.check('the field is as it was', await field(p) === old, await field(p))
  finds.check('and Settings stays open', await p.shows(IN) && !await p.front())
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
  const SWITCH = 'Record all key presses', KEYS = ['F8', 'Home', 'End']
  const on = () => p.js(`[...${TOP}.querySelectorAll('.w-apt-choice')].find(e => e.textContent.includes(${show(SWITCH)}))?.classList.contains('on') ?? null`)
  const inFile = () => fs.readdirSync(s.kept).filter(n => n.startsWith('native-log')).map(n => fs.readFileSync(path.join(s.kept, n), 'utf8')).join('\n')
  const inPage = () => p.js(`${TOP}.querySelector('main pre')?.textContent ?? ''`)
  const count = (t, k) => t.split('\n').filter(l => l.includes(`key ${k} down`)).length
  await page(p, 'Troubleshooting')
  finds.check('the page shows the log', (await inPage()).length > 200, `${(await inPage()).length} characters`)
  await press(p, '.w-apt-choice', SWITCH)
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
  await press(p, '.w-apt-choice', SWITCH)
  finds.check('the switch goes off', await p.wait(async () => await on() === false, 1500))
  await sleep(600)
  await p.overlay(false)
  await p.got()
  for (const k of KEYS) { await p.key(k); await sleep(150) }
  finds.check('the game still gets those keys', /Home|End|F8/.test(await p.got()))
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
  const ADV = 'main button[role="switch"]'
  finds.check('Advanced opens the numbers', await turn(p, ADV, true))
  // The first sample comes 15 s after the start.
  const now = () => p.js(`${TOP}.querySelector('main').innerText.match(/Now: ([\\d.]+)% CPU, ([\\d.]+) MB/)?.slice(1).map(Number) ?? null`)
  const [cpu, mb] = await p.wait(now, 25000, 500) || []
  finds.check('memory is a number over 0', mb > 0, `${mb} MB`)
  finds.check('and CPU one from 0 up', cpu >= 0, `${cpu} %`)
  const all = await text(p), cells = await p.js(`[...${TOP}.querySelectorAll('main table td')].map(e => e.textContent.trim())`)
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
    const sw = `button[role="switch"][aria-label="${tool}"]`
    finds.check(`${tool} goes off`, await turn(p, sw, false) && await saved(f, c => (c.woke.off ?? []).includes(id)), show(config(s)?.woke.off))
    finds.check(`${tool} off: ${name} is gone`, !await shows(item, name, 2500), names(p))
    await p.keep(`${id}-off`)
    await page(p, 'All modules')
    finds.check(`${tool} goes on again`, await turn(p, sw, true) && await saved(f, c => !(c.woke.off ?? []).includes(id)), show(config(s)?.woke.off))
    finds.check(`${tool} on again: ${name} is back`, await shows(item, name, 6000), names(p))
  }
  await shut(p)
})

const MAP = 'woke-map-mods', RED = (r, g, b) => r > 170 && g < 135 && b < 125 && r - g > 70
const oneSet = part('map-and-item-strips/one-set', 150, "A mod rated Bad in Map mods is Bad on the price check's strip, a click there that changes it changes the window, and both keep it over a restart.", '', async (p, finds, ctx, s) => {
  const find = ctx.game === 1 ? 'temporal chains' : 'penetrates', mod = ctx.game === 1 ? 'Temporal Chains' : 'Penetrat'
  const inside = `document.querySelector('#overlay-window > [data-wm-type="${MAP}"]')`
  const list = async q => {
    await q.overlay(true)
    if (!await q.wait(() => q.shows(MAP), 1000)) await q.must(MAP, 'map mods')
    if (!await q.wait(() => q.js(`!!${inside}?.querySelector('input[placeholder]')`), 8000)) throw new NotReached('Map mods has no box to search in')
    await q.press('input[placeholder]', MAP)
    await q.key('Ctrl+A')
    await q.act(`type ${find}`)
    await sleep(900)
  }
  /** The chip of the mod's row says deadly (Bad), warn (Care), good (Want) or ok. */
  const CHIP = `[...${inside}.querySelectorAll('[data-map-rate]')].find(e => new RegExp(${show(mod)}, 'i').test(e.parentElement.textContent))`
  const rating = q => q.js(`${CHIP}?.dataset.mapRate ?? null`)
  const chips = q => q.places('overlay').filter(a => /^rate-\d+$/.test(a[0]))
  const bad = async (q, name) => { await q.act('move 5 5'); await sleep(400); const pic = await q.shot(name); return chips(q).filter(a => pic.share(a[1], RED).share > 0.04) }
  const strip = async q => {
    await mustCheck(q, ctx, 'map')
    if (!chips(q).length && q.place('overlay', 'map-head')) await q.tap('overlay', 'map-head')
    await sleep(400)
  }
  await strip(p)
  const none = await bad(p, 'strip-before')
  finds.check('before, no mod is Bad on the strip', !none.length, `${none.length} of ${chips(p).length}`)
  await shut(p)
  await list(p)
  const was = await rating(p)
  if (was === null) throw new NotReached(`Map mods lists no mod with "${mod}"`)
  if (was !== 'ok') throw new NotReached(`the mod is rated ${was} already on a new player's`)
  const spot = await p.js(`(() => { const r = ${CHIP}.getBoundingClientRect(), z = devicePixelRatio; return [r.x * z, r.y * z, r.width * z, r.height * z] })()`)
  await p.click(middle(spot))
  const first = await p.wait(async () => { const r = await rating(p); return r !== 'ok' && r }, 2000) || 'ok'
  if (!finds.check('a click in Map mods rates it Bad', first === 'deadly', first)) return
  await p.keep('window-bad')
  await sleep(800)
  await strip(p)
  const one = await bad(p, 'strip-bad')
  if (!finds.check('the strip has one Bad mod', one.length === 1, `${one.length} of ${chips(p).length}`)) return
  await p.click(middle(one[0][1]))
  await sleep(700)
  finds.check('a click on it there changes it', !(await bad(p, 'strip-next')).length)
  await shut(p)
  await list(p)
  const next = await rating(p)
  finds.check('and the window has the new rating', next !== null && next !== first && next !== 'ok', `${first}, then ${next}`)
  await sleep(1500)
  const q = await ctx.again()
  await list(q)
  finds.check('after a restart too', await rating(q) === next, `${next}, then ${await rating(q)}`)
  await strip(q)
  finds.check('and the strip has it as well', chips(q).length > 0 && !(await bad(q, 'strip-restarted')).length, names(q))
  await q.keep('strip-restarted-look')
  await shut(q)
})

const essence = part('essence-scan/settings-words', 45, 'Settings say that the scan uses about 40 MB, as native does, and not the 430 of today\'s app.', 'What it really uses.', async (p, finds) => {
  await page(p, 'Essence scan')
  if (!/MB more memory/.test(await text(p))) await press(p, 'main button', 'Add ')
  await p.wait(async () => /MB more memory/.test(await text(p)), 3000)
  const line = /[^\n]*MB more memory[^\n]*/.exec(await text(p))?.[0]
  finds.check('the page says about 40 MB', /about 40 MB/.test(line ?? ''), line ?? 'no such line')
}, { games: [1] })

const TIPS = `${of('Tips')} .w-toggle`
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

const LINES = ['Put back what was on the clipboard', 'Say when the overlay is ready'].map(l => `${of(l)} .w-toggle`)
// More than are used: one that a build draws itself isn't on the page.
const MOVED = [['woke-regex-library', 'Regex library'], ['woke-pob-builds', 'PoB builds'], ['woke-boss-runs', 'Boss runs'], ['woke-market-tracker', 'Market'], ['woke-trade-searches', 'Trade searches'], ['woke-megalo', 'Jewel searcher']]
const BAR = '[data-widget-drag]', NEAR = 40
const hurry = part('settings-in-a-hurry', 280, "Four tools opened, moved and shut one right after the other, three times over, with two switches of Settings between: every last place and switch is in the file, on the screen when each is opened again, and after a restart. So is a change made right before the app quits, and a tool stays shut that was shut.", "A window that this build draws itself: these are the page's. Two changes at the very same moment: that is tried in every order by crates/pages/tests and renderer/test/woke/native-unsaved.test.ts.", async (p, finds, ctx, s) => {
  const tools = []
  for (const [type, name] of MOVED) {
    if (tools.length === 4) break
    if (await p.open(type, name)) tools.push({ type, name })
    await p.tidy()
  }
  if (tools.length < 3) throw new NotReached(`only ${tools.map(t => t.name).join(', ') || 'none'} of these is a window of the page here`)
  // No waiting but for what a hand needs: the window, and that it moved.
  const open = async (q, t) => {
    await q.overlay(true)
    await q.allTools()
    await q.act(`type ${t.name.toLowerCase()}`)
    await sleep(150)
    await q.key('Enter')
    if (!await q.wait(() => q.box(BAR, t.type), 10000, 30)) throw new NotReached(`${t.name} didn't open: ${await q.tools()}`)
  }
  const shutIt = async (q, t) => {
    const b = await q.box(`${BAR} button[aria-label="Hide"]`, t.type) ?? await q.box('button[aria-label="Hide"]', t.type) ?? await q.box('button[title="Close"]', t.type)
    if (!b) throw new NotReached(`${t.name} has no button to shut it`)
    await q.click(middle(b))
  }
  const spot = (i, n) => [140 + i * 60 + (n % 2) * 260, 70 + i * 40 + n * 60]
  const move = async (q, t, [x, y]) => {
    const was = await q.box(BAR, t.type), hold = [was[0] + 90, was[1] + Math.round(was[3] / 2)]
    // It may stand about there already.
    if (Math.hypot(x - was[0], y - was[1]) < NEAR * 3) x += NEAR * 5
    await q.act(`drag ${hold.join(' ')} ${x + 90} ${Math.round(y + was[3] / 2)}`)
    const now = await q.wait(async () => { const b = await q.box(BAR, t.type); return b && Math.hypot(b[0] - was[0], b[1] - was[1]) > NEAR ? b : null }, 1500, 30)
    if (!now) throw new NotReached(`${t.name} didn't move from ${was}`)
    t.before = was
    t.at = now
  }
  const on = {}, switches = async (q, want) => {
    await page(q, 'Look & icon row')
    for (const sw of LINES) { await turn(q, sw, want); on[sw] = want }
    await shutIt(q, { type: IN, name: 'Settings' })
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
    const up = await q.tools() ?? null
    finds.check(`${when}: and on the screen`, up && !tools.some(t => up.includes(t.type)), show(up))
    for (const t of tools) {
      await open(q, t)
      await sleep(400)
      const b = await q.box(BAR, t.type)
      finds.check(`${when}: ${t.name} is where it was put last`, b && Math.hypot(b[0] - t.at[0], b[1] - t.at[1]) < NEAR, `${b}, put at ${t.at}, before that at ${t.before}`)
      await shutIt(q, t)
    }
    await page(q, 'Look & icon row')
    for (const sw of LINES) finds.check(`${when}: ${sw} is as clicked`, await isOn(q, sw) === on[sw], show(await isOn(q, sw)))
    await shutIt(q, { type: IN, name: 'Settings' })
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
  ...takeOver,
  ...desktop,
  ...filterFolder
]
