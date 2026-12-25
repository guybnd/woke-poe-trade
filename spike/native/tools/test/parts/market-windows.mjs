// Market with its alerts and saved prices, and the small price tools of PoE 1 (Flips, Stacked decks,
// Disenchant), drawn by the app itself. Every place comes from what the app says of itself
// (`dock where`, `overlay where`). The prices are saved answers. How to write one: ../WRITING-PARTS.md.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { sleep } from '../session.mjs'
import { flipPrices, price } from './made-prices.mjs'
import { config } from './settings-page.mjs'
import { wants } from './windows.mjs'

const show = v => JSON.stringify(v), O = 'overlay'
export const MARKET = 'woke-market-tracker', DECKS = 'woke-stacked-decks', FLIPS = 'woke-scarab-flip', DUST = 'woke-disenchant', SETTINGS = 'settings'
const HOME = { 1: ['HideoutLuxurious', 'Luxurious Hideout', 60], 2: ['HideoutFelled', 'Felled Hideout', 65] }
/** One of each game's saved prices, far over an alert at half a divine. */
const DEAR = { 1: { type: 'DivinationCard', name: 'The Doctor', variant: '' }, 2: { type: 'Runes', name: "Aldur's Legacy", variant: '' } }
let seeds = 61000

// ---- where things are ----

const within = ([x, y], b) => !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]
/** Areas, or words, whose middle is in a box, from the top down. */
const inBox = (p, box, kind = 'areas') => p.places(O, kind).filter(a => within(middle(a[1]), box)).toSorted((a, b) => a[1][1] - b[1][1] || a[1][0] - b[1][0])
const wordsIn = (p, box) => inBox(p, box, 'words').map(a => a[0])
const names = (p, box) => [...new Set(box ? inBox(p, box).map(a => a[0]) : p.places(O).map(a => a[0]))].slice(0, 60).join(', ') || 'nothing'
const to = (p, at, how = 'move') => p.act(`${how} ${middle(at).map(Math.round).join(' ')}`)
/** The lines of a list, each with where it is and what stands in it. */
const lines = (p, box, name) => inBox(p, box).filter(a => name.test(a[0])).map(([id, at]) => ({ id, at, words: wordsIn(p, at) }))
/** From left to right: a price in divines stands some pixels higher than the name before it. */
/** One cut off at the list's end has no name to read: its price, higher up, would pass for one. */
const whole = all => all.filter((r, i) => i < all.length - 1 || !i || r.at[3] >= Math.min(...all.slice(0, -1).map(o => o.at[3])))
const rows = (p, type) => whole(lines(p, p.place(O, type), /^row-\d+$/)).map(r => ({ ...r, words: p.places(O, 'words').filter(a => within(middle(a[1]), r.at)).toSorted((a, b) => a[1][0] - b[1][0]).map(a => a[0]) }))
const cards = (p, box = p.place(O, DECKS)) => lines(p, box, /^card-/).map(l => ({ ...l, name: l.id.slice(5) }))

/** As a player does: All tools, its name, Enter. */
async function open (p, type, name) {
  await p.overlay(true)
  // One that was left open comes a moment after the overlay.
  if (!await p.wait(() => p.place(O, type), 700)) {
    await p.tap(O, 'all-tools')
    if (!await p.at(O, 'popup')) throw new NotReached(`All tools didn't open. There: ${names(p)}`)
    await p.act(`type ${name}`)
    await sleep(350)
    await p.key('Enter')
  }
  const up = await p.at(O, type, 10000)
  await sleep(400)
  return !!up
}
async function must (p, type, name) { if (!await open(p, type, name)) throw new NotReached(`${name} didn't open. There: ${names(p)}`) }
/** Something in a box by its name; waits for it. */
/** Where a named place is once it stands still: a window that has just come up may still move or grow. */
const spot = async (p, box, name, ms = 3000) => {
  const find = () => { const b = box(); return b && p.inside(O, b, name) }
  let at = await p.wait(find, ms)
  for (let n = 0; at && n < 12; n++) {
    const was = String(at)
    await sleep(150)
    at = find() ?? at
    if (String(at) === was) break
  }
  return at
}
async function press (p, type, name, how = 'click') {
  const box = typeof type === 'function' ? type : () => p.place(O, type), at = await spot(p, box, name)
  if (!at) throw new NotReached(`no ${name} there: ${names(p, box())}`)
  await to(p, at, how)
  await sleep(300)
  return at
}
async function shut (p, type) { await press(p, type, 'close'); await p.act('move 5 5'); return p.gone(O, type) }
async function write (p, type, name, what) { await press(p, type, name); await p.key('Ctrl+A'); await p.act(`type ${what}`); await sleep(400) }
const icon = (p, id) => p.place('dock', `icon ${id}`)
/** A tool's card over the game, with the mouse on its icon. */
async function card (p, id) {
  if (!await p.wait(() => icon(p, id), 10000)) throw new NotReached(`no ${id} icon. There: ${p.places('dock').map(a => a[0]).join(', ') || 'nothing'}`)
  // The row is in the middle: each icon that comes moves the others.
  await sleep(500)
  await to(p, icon(p, id))
  const up = await p.wait(() => p.place('dock', `card ${id}`), 3000)
  await sleep(400)
  return up && p.place('dock', `card ${id}`)
}
const keptOf = (s, type) => config(s)?.widgets.find(w => w.wmType === type)
const kept = async (p, s, type, f) => !!await p.wait(() => { try { const w = keptOf(s, type); return !!w && !!f(w) } catch { return false } }, 7000, 150)
const enter = (ctx, s) => { const [id, name, level] = HOME[ctx.game]; s.lines(`Generating level ${level} area "${id}" with seed ${++seeds}`, ctx.game === 2 ? `[SCENE] Set Source [${name}]` : `: You have entered ${name}.`) }
/** All names of the saved answers. */
function answers (ctx) {
  const at = path.join(ctx.repo, 'testing/fixtures'), read = f => JSON.parse(fs.readFileSync(path.join(at, f), 'utf8'))
  if (ctx.game === 1) { const d = read('native/overviews.json'); return new Set([...d.currencyOverviews, ...d.itemOverviews].flatMap(o => o.lines.map(l => l.name))) }
  return new Set(fs.readdirSync(path.join(at, 'poe2-ninja')).flatMap(f => { const d = read(`poe2-ninja/${f}`); return [...d.items ?? [], ...d.core?.items ?? [], ...d.lines ?? []].map(i => i.name).filter(Boolean) }))
}
const byName = up => l => l.every((n, i) => !i || (up ? 1 : -1) * l[i - 1].localeCompare(n, 'en') <= 0)

/** For the parts of other windows the app draws itself. */
export { answers, card, inBox, kept, keptOf, must, names, press, shut, spot, to, wordsIn, write }

// ---- Market ----

const market = part('market', 150, "Market has the saved answers' prices, sorts them both ways and finds one by its name, with its tooltip. One watched by its menu is counted on its tab. An alert typed for it is kept, Escape keeps what was. Both are there after a restart, and Undo brings back one that was taken off.", 'Only the first list of prices is read. How the map and the graphs look is in the pictures.', async (p, finds, ctx, s) => {
  const list = (q = p) => rows(q, MARKET), first = q => list(q).map(r => r.words[0] ?? '')
  const mine = w => (ctx.game === 2 ? w.poe2?.watchlist : w.watchlist) ?? []
  await must(p, MARKET, 'market')
  if (!finds.check('it has prices', await p.wait(() => list().length > 3, 9000), names(p, p.place(O, MARKET)))) return
  const saved = answers(ctx), known = first(p).filter(n => saved.has(n))
  finds.check("its names are the saved answers'", known.length > list().length * 0.8, `${known.length} of ${list().length}: ${show(first(p).slice(0, 5))}`)
  finds.check('each with its price', list().filter(r => r.words.slice(1).some(w => /\d/.test(w))).length > list().length * 0.8, show(list().slice(0, 4).map(r => r.words)))
  await p.keep('market-prices')

  await press(p, MARKET, 'sort-name')
  const once = first(p)
  await press(p, MARKET, 'sort-name')
  const twice = first(p)
  finds.check('a click on Name sorts by it, a second the other way round', once.length > 3 && (byName(true)(once) ? byName(false)(twice) : byName(false)(once) && byName(true)(twice)), `${show(once.slice(0, 4))}, ${show(twice.slice(0, 4))}`)

  const want = twice.find(n => n.length > 6 && !/^(Divine|Exalted|Chaos) Orb$/.test(n))
  if (!want) throw new NotReached(`no name to look for among ${show(twice)}`)
  await write(p, MARKET, 'filter', want)
  finds.check('the filter leaves what has those words', await p.wait(() => list().length > 0 && list().length < twice.length && first(p).every(n => n.toLowerCase().includes(want.toLowerCase())), 3000), `${want}: ${show(first(p).slice(0, 5))}`)
  const row = () => list().find(r => r.words[0] === want)
  if (!row()) throw new NotReached(`${want} isn't in the list any more: ${show(first(p))}`)
  const had = p.places(O, 'words').filter(a => a[0] === want).length
  await to(p, row().at)
  finds.check("its tooltip is the item's", await p.wait(() => p.places(O, 'words').filter(a => a[0] === want).length > had, 3000), want)
  await p.keep('market-tooltip')

  await to(p, row().at, 'right')
  const menu = () => p.place(O, 'item-menu')
  if (!finds.check('a right click on it has Watch in its menu', await spot(p, menu, 'Watch'), menu() ? names(p, menu()) : 'no menu')) return
  await press(p, menu, 'Watch')
  finds.check('that puts it on the watchlist', await kept(p, s, MARKET, w => mine(w).some(e => e.name === want)), show(mine(keptOf(s, MARKET) ?? {})))

  await press(p, MARKET, 'tab-Watchlist')
  const watched = (q = p) => lines(q, q.place(O, MARKET), /^row-\d+$/).find(r => r.words.includes(want))
  if (!finds.check('its tab has it', await p.wait(() => watched(), 4000), show(list().map(r => r.words)))) return
  const at = async (side, what, end) => {
    if (!p.inside(O, p.place(O, MARKET), 'editor')) await press(p, () => watched()?.at, 'alerts')
    await write(p, MARKET, side, what)
    await p.key(end)
    await sleep(400)
  }
  const limit = (field, w = keptOf(s, MARKET)) => mine(w ?? {}).find(e => e.name === want)?.[field] ?? null
  await at('above', '99999', 'Enter')
  finds.check('an alert typed for it is kept', await kept(p, s, MARKET, w => limit('aboveDiv', w) > 0), show(mine(keptOf(s, MARKET) ?? {})))
  finds.check('and stands on its row', await p.wait(() => watched()?.words.some(w => /^≥ 99[.,]?999$/.test(w)), 3000), show(watched()?.words))
  await at('below', '1', 'Escape')
  await sleep(2500)
  finds.check('Escape keeps none', limit('belowDiv') === null, String(limit('belowDiv')))
  await p.keep('market-watchlist')
  finds.check('the window shuts', await shut(p, MARKET))
  await p.overlay(false)
  await sleep(1500)

  const p2 = await ctx.again()
  await must(p2, MARKET, 'market')
  await press(p2, MARKET, 'tab-Watchlist')
  finds.check('after a restart it is still there, with its alert', await p2.wait(() => watched(p2)?.words.some(w => /^≥ 99[.,]?999$/.test(w)), 8000), show(rows(p2, MARKET).map(r => r.words)))
  await press(p2, () => watched(p2)?.at, 'star')
  finds.check('a click on its star takes it off', await p2.wait(() => p2.place(O, MARKET) && !watched(p2), 3000))
  await p2.tap(O, 'note-undo')
  finds.check('and Undo brings it back with its alert', await p2.wait(() => watched(p2)?.words.some(w => /^≥ 99[.,]?999$/.test(w)), 3000), show(rows(p2, MARKET).map(r => r.words)))
  await press(p2, MARKET, 'tab-Map')
  finds.check('Map has its tiles', await p2.wait(() => inBox(p2, p2.place(O, MARKET)).filter(a => /^tile-\d+$/.test(a[0])).length > 2, 5000), names(p2, p2.place(O, MARKET)))
  await sleep(500)
  await p2.keep('market-map')
  await shut(p2, MARKET)
}, { covers: ['market'] })

const alert = part('market-alert', 75, 'With no tool opened since the start, the prices are saved to look back in, and one past its alert is told: in your hideout Market has its icon, whose card names it.', "Windows' own note of it: whether that shows is Windows' to say.", async (p, finds, ctx, s) => {
  const it = DEAR[ctx.game], mine = w => (ctx.game === 2 ? w.poe2 : w).watchlist[0]
  finds.check('the alert is past, by the settings file', await kept(p, s, MARKET, w => mine(w).alertState === 'above'), show(keptOf(s, MARKET)))
  const root = path.join(s.kept, `woke-market${ctx.game === 2 ? '-poe2' : ''}`)
  const files = () => { try { return fs.readdirSync(root, { recursive: true }).map(f => f.replaceAll('\\', '/')).filter(f => /snapshots\/\d+\.json$/.test(f)) } catch { return [] } }
  if (finds.check('the prices are saved', await p.wait(() => files().length > 0, 8000), root)) {
    const has = fs.readFileSync(path.join(root, files()[0]), 'utf8')
    finds.check('with that one among them', has.includes(show(it.name)), files()[0])
  }
  finds.check('no icon of Market before you are home', !icon(p, 'market'))
  enter(ctx, s)
  const box = await card(p, 'market')
  if (!finds.check('at home its icon opens a card', box)) return
  finds.check('which names it', await p.wait(() => wordsIn(p, box).includes(it.name), 3000), wordsIn(p, box).join(', '))
  finds.check('the game is still in front', await p.front())
  await p.keep('market-alert')
  await p.act('move 5 5')
  // Looked at, it stays as long as the price is past the alert.
  finds.check('the icon stays while the price is past it', await p.gone('dock', 'card market') && !!icon(p, 'market'))
}, { covers: [] })

// ---- Stacked decks ----

const drawn = n => `: Card drawn from the deck: <divination>{${n}}`
const decks = part('stacked-decks', 130, "The session's cards with the saved prices, the dearest first. A price of your own moves its card, Escape keeps the old one, and one left out stops counting till Undo. All hold after the window was shut and after a restart.", 'The past sessions.', async (p, finds, ctx, s) => {
  s.lines(drawn('The Doctor'), drawn('Rain of Chaos'), drawn('The Nurse'))
  await must(p, DECKS, 'stacked decks')
  const at = (n, q = p) => cards(q).findIndex(c => c.name === n), all = (q = p) => show(cards(q).map(c => c.words))
  const box = q => () => q.place(O, DECKS)
  if (!finds.check('the cards are there', await p.wait(() => at('The Doctor') >= 0, 8000), names(p, box(p)()))) return
  finds.check('The Doctor has its price, and comes first', at('The Doctor') === 0 && cards(p)[0].words.some(w => /\d/.test(w)), all())
  await p.keep('decks')
  if (at('Rain of Chaos') < 0) await press(p, DECKS, 'cheap')
  if (!await p.wait(() => at('Rain of Chaos') >= 0, 3000)) throw new NotReached(`no Rain of Chaos: ${names(p, box(p)())}`)
  const price = () => keptOf(s, DECKS)?.session?.edits?.['Rain of Chaos']?.each ?? null
  const type = async (n, end) => {
    await press(p, () => cards(p)[at('Rain of Chaos')]?.at, 'price')
    if (!await spot(p, box(p), 'price-box')) return false
    await p.key('Ctrl+A')
    await p.act(`type ${n}`)
    await p.key(end)
    return p.wait(() => !p.inside(O, box(p)(), 'price-box'), 2000)
  }
  if (!finds.check('a click on its price opens a box', await type(7, 'Escape'))) return
  await sleep(2500)
  finds.check('Escape keeps the old price', price() === null && at('Rain of Chaos') > 0, `${price()}; ${all()}`)
  await type(90000, 'Enter')
  finds.check('with a price of yours it comes first', await p.wait(() => at('Rain of Chaos') === 0, 3000), all())
  finds.check('and the settings file has it', await kept(p, s, DECKS, () => price() === 90000), String(price()))
  // Its buttons come with the mouse on the row.
  await to(p, cards(p)[at('The Doctor')].at)
  await press(p, () => cards(p)[at('The Doctor')]?.at, 'leave')
  const out = () => keptOf(s, DECKS)?.session?.edits?.['The Doctor']?.out === true
  finds.check('The Doctor can be left out', await p.wait(out, 7000), show(keptOf(s, DECKS)?.session?.edits))
  await p.tap(O, 'note-undo')
  finds.check('and Undo has it count again', await p.wait(() => !out(), 7000), show(keptOf(s, DECKS)?.session?.edits))
  finds.check('the window shuts', await shut(p, DECKS))
  await must(p, DECKS, 'stacked decks')
  finds.check('opened again it is the same', await p.wait(() => at('Rain of Chaos') === 0 && at('The Doctor') > 0, 4000), all())
  await shut(p, DECKS)
  const p2 = await ctx.again()
  await must(p2, DECKS, 'stacked decks')
  finds.check('and after a restart', await p2.wait(() => at('Rain of Chaos', p2) === 0 && at('The Doctor', p2) > 0, 8000), all(p2))
  await shut(p2, DECKS)
}, { covers: ['stacked-decks'] })

const onCard = part('stacked-decks-price', 90, "A card's price on the Stacked decks card over the game: Escape keeps the old one, Enter saves yours, and the game has the keyboard back after both.", '', async (p, finds, ctx, s) => {
  s.lines(drawn('The Doctor'), drawn('Rain of Chaos'))
  if (!finds.check('its card opens under the mouse', await card(p, 'stacked-decks'))) return
  const at = () => p.place(O, 'price The Doctor'), says = () => at() && wordsIn(p, at())[0]
  if (!await p.wait(says, 5000)) throw new NotReached(`no price of The Doctor on the card: ${names(p)}`)
  const old = says()
  // Yours, in chaos. The card shows it in divines, so its words don't say what was saved.
  const saved = () => keptOf(s, DECKS)?.session?.edits?.['The Doctor']?.each ?? null
  await p.got()
  for (const end of ['Escape', 'Enter']) {
    if (!at()) throw new NotReached(`no price of The Doctor on the card for ${end}`)
    await p.click(middle(at()))
    finds.check(`a click on the price opens a box for ${end}`, await p.at(O, 'price-box'))
    finds.check(`and it has the keyboard for ${end}`, await p.wait(async () => !await p.front(), 2500))
    await p.key('Ctrl+A')
    await p.act('type 777')
    await p.key(end)
    finds.check(`${end} ends it, and the game has the keyboard`, await p.wait(() => p.front(), 2500) && await p.gone(O, 'price-box'))
    const right = () => saved() === (end === 'Escape' ? null : 777)
    // Settings are written a moment later: for Escape, time for a wrong one to get there.
    if (end === 'Escape') await sleep(3000); else await p.wait(right, 6000, 200)
    await p.act('move 5 5'); await sleep(700); await card(p, 'stacked-decks'); await p.wait(says, 2000)
    finds.check(end === 'Escape' ? 'Escape keeps the old price' : 'Enter saves yours', right() && (end === 'Enter' ? says() !== old : says() === old), `saved ${saved()}; on the card ${old}, now ${says()}`)
  }
  await p.keep('deck-card')
  await p.act('move 5 5')
  const got = await p.got()
  finds.check('the game got no key and no click', !got, got)
})

const hit = part('big-card-sound', 75, "A big card's sound is heard, once, and its popup shows for some seconds, with no tool opened since the start.", 'What the popup says: that is in the picture. What the app gives to Windows, not the speakers.', async (p, finds, ctx, s) => {
  if (await p.act('sound 300') === 'none') throw new NotReached('this PC has nothing to play sound on')
  /** Whether something of the app is heard within that time, and how loud. */
  const hears = async ms => { for (const end = Date.now() + ms; Date.now() < end;) { const n = +await p.act('sound 200') || 0; if (n > 2) return n } return 0 }
  const none = await p.shot('big-card-none'), { w, h } = none, box = [Math.round(w * 0.3), Math.round(h * 0.15), Math.round(w * 0.4), Math.round(h * 0.35)]
  s.lines(drawn('Rain of Chaos'))
  if (!await p.wait(() => icon(p, 'stacked-decks'), 10000)) throw new NotReached('no Stacked decks icon after a card in the log')
  finds.check('a cheap card is not heard', !await hears(1500))
  finds.check('and has no popup', (await p.shot('big-card-cheap')).changed(none, box).share < 0.002)
  s.lines(drawn('The Doctor'))
  finds.check('The Doctor is heard', await hears(5000))
  const up = (await p.shot('big-card')).changed(none, box)
  finds.check('its popup shows', up.share > 0.01, `${up.yes} pixels changed`)
  await sleep(1500)
  const more = await hears(4000)
  finds.check('it is heard no second time', !more, `${more} of 1000`)
  await sleep(3000)
  finds.check('and the popup goes', (await p.shot('big-card-after')).changed(none, box).share < 0.002)
}, { covers: [] })

// ---- Flips and Disenchant ----

const small = part('flips-and-disenchant', 130, "Flips has its families, each with what the saved prices give, and keeps the family picked. Disenchant ranks the saved uniques, its filter leaves one, and a tick is counted, taken back and brought back by Undo. What was picked is there after the window was shut and after a restart.", 'What the numbers say: the same sums are compared with today\'s in the unit tests.', async (p, finds, ctx, s) => {
  const flips = () => p.place(O, FLIPS)
  await must(p, FLIPS, 'flips')
  const tabs = () => inBox(p, flips()).filter(a => a[0].startsWith('tab-')).map(a => a[0])
  if (!finds.check('Flips has its families', await p.wait(() => tabs().length > 3, 5000), names(p, flips()))) return
  for (const t of tabs()) {
    await press(p, FLIPS, t)
    // Its prices, or in words that poe.ninja has none: never a skeleton that stays.
    // Essences and Fossils have prices in the saved answers too: there it has rows, or finds none worth it.
    const priced = /fossil|essence/i.test(t)
    finds.check(`Flips, ${t.slice(4)}: ${priced ? 'it has its list' : 'it shows something'}`, await p.wait(() => inBox(p, flips()).some(a => (priced ? /^(row-\d+$|odds$|none-)/ : /^(row-\d+|odds$|no-|none-)/).test(a[0])), 6000), names(p, flips()))
  }
  await p.keep('flips')
  const last = tabs().at(-1), picked = () => show(['family', 'method', 'tab', 'recipe', 'reroll'].map(k => keptOf(s, FLIPS)?.[k] ?? null))
  await press(p, FLIPS, tabs()[0]); await sleep(1500)
  const was = picked(), seen = names(p, flips())
  await press(p, FLIPS, last)
  finds.check('the family picked is kept', await p.wait(() => picked() !== was, 7000), picked())
  const other = names(p, flips())
  finds.check('and shows another list', other !== seen, other)
  finds.check('Flips shuts', await shut(p, FLIPS))
  await must(p, FLIPS, 'flips')
  finds.check('and opens on it again', await p.wait(() => names(p, flips()) === other, 4000), names(p, flips()))
  await shut(p, FLIPS)

  const dust = (q = p) => rows(q, DUST), saved = answers(ctx)
  await must(p, DUST, 'disenchant')
  if (!finds.check('Disenchant has its uniques', await p.wait(() => dust().length > 3, 9000), names(p, p.place(O, DUST)))) return
  finds.check("they are the saved answers', with a price", dust().every(r => saved.has(r.words[0]) && r.words.slice(1).some(w => /\d/.test(w))), show(dust().slice(0, 4).map(r => r.words)))
  await p.keep('disenchant')
  const had = dust().length, want = dust()[1].words[0]
  await press(p, () => dust().find(r => r.words[0] === want)?.at, 'bought')
  const ticked = () => keptOf(s, DUST)?.bought ?? {}
  finds.check('a tick is counted', await spot(p, () => p.place(O, DUST), 'clear-ticked') && await p.wait(() => Object.keys(ticked()).length === 1, 7000), show(ticked()))
  await press(p, DUST, 'clear-ticked')
  finds.check('Clear takes it back', await p.wait(() => !p.inside(O, p.place(O, DUST), 'clear-ticked'), 3000))
  await p.tap(O, 'note-undo')
  finds.check('and Undo brings it back', await spot(p, () => p.place(O, DUST), 'clear-ticked'))
  await write(p, DUST, 'box Unique or base', want)
  finds.check('its filter leaves that one', await p.wait(() => dust().length > 0 && dust().length < had && dust().every(r => r.words[0].includes(want)), 3000), show(dust().map(r => r.words[0])))
  finds.check('Disenchant shuts', await shut(p, DUST))
  await p.overlay(false)
  await sleep(1500)
  const p2 = await ctx.again()
  await must(p2, DUST, 'disenchant')
  finds.check('after a restart the tick is there', await spot(p2, () => p2.place(O, DUST), 'clear-ticked', 9000), names(p2, p2.place(O, DUST)))
  await shut(p2, DUST)
}, { covers: [] })

const toWeights = part('flips-weights', 45, "Weights in Flips opens the settings on Market's page, with the drop weights in view.", 'That a changed weight changes the odds: that is in the unit tests.', async (p, finds) => {
  await must(p, FLIPS, 'flips')
  const flips = () => p.place(O, FLIPS), essences = () => inBox(p, flips()).find(a => /^tab-essence/i.test(a[0]))
  if (!await p.wait(essences, 5000)) throw new NotReached(`no Essences in Flips: ${names(p, flips())}`)
  await press(p, FLIPS, essences()[0])
  const family = wordsIn(p, essences()[1])[0] ?? 'Essences'
  await press(p, FLIPS, 'weights')
  const own = () => p.place(O, SETTINGS)
  finds.check('it opens the settings', await p.wait(own, 10000), names(p))
  // The table's first column is named after what the open tab has: "Essence".
  const seen = () => own() && (w => w.includes('Drop weights') && w.includes(family.replace(/s$/, '')))(wordsIn(p, own()))
  finds.check('with the drop weights in view', await p.wait(seen, 4000, 150), own() ? show(wordsIn(p, own()).slice(0, 40)) : names(p))
  await p.keep('flips-weights')
  if (own()) finds.check('the settings shut', await shut(p, SETTINGS))
  await p.overlay(true)
  if (flips()) await shut(p, FLIPS)
}, { covers: [] })

// ---- the starts ----

/** All of them as a player has had them a while. */
export const settings = (c, game) => {
  wants(c, MARKET, { view: 'prices', period: '24h', minChaos: 5, typeFilter: '', watchlist: [], poe2: { watchlist: [], minChaos: 5, typeFilter: '' } })
  if (game === 1) { wants(c, DECKS, { hitPopup: false, hitSound: false }); wants(c, FLIPS, { tab: 'buy', sellDiscount: 0, reroll: false, hideUntraded: true }); wants(c, DUST, { mode: 'per-chaos', goldChaosPer10k: 5, minDust: 0, maxGold: null, maxChaos: null, hideThin: false, tradeIlvl: 84, bought: {} }) }
}
const past = (c, game) => {
  settings(c, game)
  const own = { watchlist: [{ ...DEAR[game], aboveDiv: 0.5, belowDiv: null }] }
  wants(c, MARKET, game === 2 ? { poe2: { ...own, minChaos: 5, typeFilter: '' } } : own)
}
const open_ = (change, saved = true) => async ctx => {
  const s = await start(ctx => ({ run: 'tools', title: `Woke market ${ctx.game}`, saved, page: false, change: c => change(c, ctx.game) }))(ctx)
  s.lines = (...said) => ctx.logged(s.kept, ctx.game, said)
  return s
}
export default [
  { name: 'market-window', page: true, start: 60000, open: open_(settings), parts: [market] },
  { name: 'market-alert', page: true, start: 60000, open: open_(past), parts: [alert] },
  { name: 'price-tools', page: true, games: [1], start: 60000, open: open_(settings, web => price(web, flipPrices())), parts: [decks, small, toWeights, onCard] },
  { name: 'big-card', page: true, games: [1], start: 60000, open: open_(c => { settings(c, 1); wants(c, DECKS, { hitDiv: 1, hitPopup: true, hitSound: true }) }), parts: [hit] }
]
