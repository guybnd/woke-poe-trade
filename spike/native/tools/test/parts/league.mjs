// A league picked in Settings: the price check, its prices and its trade link, and the loot filter follow it.
// How to write one: ../WRITING-PARTS.md. Tried over a made-up app in ../league.test.mjs, and its steps in Settings
// over the real window in ../fake/settings.mjs.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part } from '../player.mjs'
import { sleep } from '../session.mjs'
import { enter, gameFolder, saved as savedFilter, whole, withFilter } from './loot-filter.mjs'
import { area, cardUp, check, config, files, mustCheck, names, of, page, press, rows, said as told, saved, search, seen, shut, widget, windowUp, within, without } from './settings-page.mjs'
import { mustCard } from './toolbar.mjs'

const O = 'overlay'
/** Of the leagues in testing/fixtures: the one to begin with, one with other prices, one poe.ninja has nothing of. */
export const LEAGUES = { 1: ['Testleague', 'Standard', 'Hardcore Testleague'], 2: ['Forbidden Rites', 'Standard', 'HC Forbidden Rites'] }
const PRIVATE = ['Woke one (PL11111)', 'Woke two (PL22222)']
export const leagueIn = (c, game) => (game === 2 ? c?.woke?.poe2?.leagueId : c?.leagueId)
const put = (file, what) => { fs.mkdirSync(path.dirname(file), { recursive: true }); fs.writeFileSync(file, what) }

/** In the second league a divine is worth another number of chaos. The third has a folder with nothing in it. */
function prices (web, game) {
  const [, other, none] = LEAGUES[game].map(l => path.join(web, 'leagues', encodeURIComponent(l)))
  fs.mkdirSync(none, { recursive: true })
  const read = f => JSON.parse(fs.readFileSync(path.join(web, f), 'utf8'))
  if (game === 1) {
    const all = read('native/overviews.json')
    all.currencyOverviews.flatMap(o => o.lines).find(l => l.name === 'Divine Orb').chaos /= 2
    return put(path.join(other, 'native/overviews.json'), JSON.stringify(all))
  }
  fs.cpSync(path.join(web, 'poe2-ninja'), path.join(other, 'poe2-ninja'), { recursive: true })
  const coins = read('poe2-ninja/Currency.json')
  coins.core.rates.chaos *= 2
  coins.lines.find(l => l.id === 'chaos').primaryValue /= 2
  put(path.join(other, 'poe2-ninja/Currency.json'), JSON.stringify(coins))
}

/** A league of the list, by its name on the Settings page. */
export const pick = (p, id) => press(p, of('League'), id)
/** One that isn't listed, typed. `chip`: what its button says now. */
export async function typeLeague (p, id, chip = 'Private') {
  const box = b => p.places(O).find(a => a[0] === 'box My League (PL12345)' && within(b, a[1]))?.[1]
  const row = await seen(p, of('League'))
  if (!box(row)) await press(p, of('League'), chip)
  const at = await p.wait(async () => box(await seen(p, of('League'))), 3000)
  if (!at) throw new NotReached(`no box for a private league: ${names(p)}`)
  await p.click(middle(at))
  await p.key('Ctrl+A')
  await p.act(`type ${id}`)
  await p.key('Enter')
}

const league = part('league-choice/settings', 480, "A league picked in Settings is saved and is the one of poe.ninja's prices, of the search and of the Trade button's link; the last check comes back by its key as it was, its ticks, a typed number, its listings and the league it searches in, until another is picked in its own menu; the loot filter is written with its prices. With no prices yet, the Loot filter icon says which league the filter is of and offers a rebuild. A private one typed there and then another are followed too, also after a restart.", 'The trade site itself: the answers are saved ones, and a link is only written down.', async (p, finds, ctx, s) => {
  const f = files(p, s), { game } = ctx, [first, other, none] = LEAGUES[game]
  const kept = path.join(s.kept, 'loot', `poe${game}`, 'settings.json')
  const filterOf = () => { try { return JSON.parse(fs.readFileSync(kept, 'utf8')).savedPricesLeague ?? '' } catch { return '' } }
  const lines = q => q.session.log, since = (q, from, re) => lines(q).slice(from).filter(l => re.test(l)).map(l => { try { return decodeURIComponent(l) } catch { return l } })
  /** The league a trade address of either game is in. */
  const inIt = (l, id) => new RegExp(`/trade2?/search/(poe2/)?${id.replace(/[()]/g, '\\$&')}([/?\\s]|$)`).test(l ?? '')
  /** The number of chaos on the small card of a divine. */
  const worth = q => { const b = q.place(O, 'instant-price'); return b && q.places(O, 'words').find(w => within(b, w[1]) && /^price [\d.]+$/.test(w[0]))?.[0] }
  const link = async (q, id, when) => {
    const from = lines(q).length, at = q.place(O, 'trade')
    // Its key brings a check back pinned: over the game that has the mouse only once it rests there.
    if (at) { await q.act(`move ${middle(at).map(Math.round).join(' ')}`); await sleep(900) }
    await q.tap(O, 'trade')
    const said = await q.wait(() => since(q, from, /not opened, this start calls no real site/).at(-1), 3000)
    finds.check(`${when}: the Trade button's link is of ${id}`, inIt(said, id), said ?? 'no link')
  }
  /** What the player made of a check: ticks and numbers, how many listings, who is asked and in which league. */
  const made = q => {
    const say = b => q.places(O, 'words').filter(w => within(b, w[1])).map(w => w[0]).join(' ')
    const some = re => q.places(O).filter(a => re.test(a[0])), who = q.place(O, 'who')
    return { ticks: told(rows(q)), numbers: some(/^(min|max)-\d+$/).map(([n, b]) => `${n}=${say(b)}`).join(' '), listings: q.place(O, 'count') ? say(q.place(O, 'count')) : '', who: who ? say(who) : '' }
  }
  /** Ticks the first mod that isn't, and types its least number. */
  const edit = async q => {
    const free = () => rows(q).find(r => !r.on)
    // The check may have ticked them all by itself.
    if (!free() && rows(q).length) { await q.tap(O, `words-${rows(q).at(-1).id}`); await q.wait(free, 2000) }
    const r = free()
    if (!r) throw new NotReached(`no mod to tick: ${names(q)}`)
    await q.tap(O, `words-${r.id}`)
    const box = await q.wait(() => q.place(O, `min-${r.id}`), 3000)
    if (!box) throw new NotReached(`${r.text} was clicked and has no box for a number`)
    await q.click(middle(box))
    await q.key('Ctrl+A')
    await q.act('type 1')
    await sleep(300)
    if (!finds.check(`the least of "${r.text}" is typed`, made(q).numbers.includes(`min-${r.id}=1`), made(q).numbers)) throw new NotReached('no number was typed')
  }
  /** A check of the ring: what it asks the trade site, and its link. */
  const checked = async (q, id, when, before) => {
    const from = lines(q).length
    await mustCheck(q, ctx, 'ring')
    await before?.(q)
    if (!await search(q)) throw new NotReached(`${when}: no listings came: ${names(q)}`)
    const asked = since(q, from, /app: asked: \S+\/api\/trade2?\/search\//).at(-1)
    finds.check(`${when}: it is the league searched`, inIt(asked, id), asked ?? 'nothing was asked')
    await link(q, id, when)
  }
  const settle = async (q, id, act) => {
    await page(q, 'Game & league')
    const from = lines(q).length
    await act()
    finds.check(`${id} is saved`, await saved(f, c => leagueIn(c, game) === id), leagueIn(config(s), game))
    finds.check(`and the app goes on in ${id}`, await q.wait(() => since(q, from, /app: league: /).some(l => l.endsWith(`league: ${id}`)), 4000))
    return from
  }

  const file = await savedFilter(p, ctx, s)
  if (!await p.wait(() => filterOf() === first, 15000, 200)) throw new NotReached(`the first save has prices of "${filterOf()}", not of ${first}`)
  await check(p, ctx, 'money')
  const was = await p.wait(() => worth(p), 8000)
  if (!was) throw new NotReached(`no price of a divine at first: ${names(p)}`)
  await checked(p, first, 'at first', edit)
  await sleep(500)
  const mine = made(p), then = lines(p).length
  if (!mine.listings || !mine.who) throw new NotReached(`the check has no listings to keep: ${JSON.stringify(mine)}`)
  finds.check('at first it names no league beside who is asked', !mine.who.includes(','), mine.who)
  await p.keep('mine')
  await shut(p)

  const wrote = fs.statSync(file).mtimeMs, from = await settle(p, other, () => pick(p, other))
  await p.keep('settings')
  const asks = await p.wait(() => { const l = since(p, from, /app: asked: poe\.ninja\S*[?&]league=/); return l.length && l }, 8000) || []
  finds.check(`poe.ninja is asked for ${other}`, asks.length && asks.every(l => l.includes(`league=${other}&`)), asks.at(-1) ?? 'not asked')
  // The answers are saved ones, so its prices are in after this.
  await sleep(3000)
  await shut(p)
  // The keys are the game's to give again once it is in front.
  await sleep(400)
  await p.key('Ctrl+P')
  if (finds.check('its key brings the last check back', await p.wait(() => windowUp(p), 4000), names(p))) {
    await sleep(500)
    const named = p.places(O, 'words').find(w => w[0].startsWith('league '))?.[0]
    finds.check('it names the league now picked', named === `league ${other}`, String(named))
    const now = made(p)
    finds.check('its ticks are as they were', now.ticks === mine.ticks, `${mine.ticks} became ${now.ticks}`)
    finds.check('and the typed number', now.numbers === mine.numbers, `${mine.numbers} became ${now.numbers}`)
    finds.check('and its listings', now.listings === mine.listings, `${mine.listings} became ${now.listings}`)
    finds.check('beside who is asked it names the league it searches in', now.who === `${mine.who}, ${first}`, now.who)
    await link(p, first, 'brought back')
    await sleep(3000)
    const by = since(p, then, /app: asked: \S+\/api\/trade2?\/search\//)
    finds.check('nothing was searched by itself', !by.length, by.join(' | '))
    await p.keep('brought-back')
    const from = lines(p).length
    await p.act(`move ${middle(p.place(O, 'who') ?? [0, 0, 0, 0]).map(Math.round).join(' ')}`)
    const there = await p.wait(() => { const b = p.place(O, 'online-menu'); return b && p.places(O, 'words').find(w => w[0] === other && within(b, w[1]))?.[1] }, 4000)
    if (finds.check('its menu has the league now picked', there, names(p))) {
      await p.click(middle(there))
      const asked = await p.wait(() => since(p, from, /app: asked: \S+\/api\/trade2?\/search\//).at(-1), 6000)
      finds.check('picked there, that is searched', inIt(asked, other), asked || 'nothing was asked')
      await p.act('move 5 5')
      await sleep(700)
      const last = made(p)
      finds.check('with the same ticks and number', last.ticks === mine.ticks && last.numbers === mine.numbers, `${last.ticks}, ${last.numbers}`)
      finds.check('and no other league is named any more', last.who === mine.who, last.who)
      await link(p, other, 'after its menu')
      await p.keep('its-menu')
    }
    await p.key('Ctrl+P')
  }
  await check(p, ctx, 'money')
  finds.check('a divine has the price of that league', cardUp(p) && await p.wait(() => worth(p) && worth(p) !== was, 8000), `${was}, now ${worth(p)}`)
  await p.keep('price')
  await checked(p, other, 'after the pick')
  await shut(p)
  finds.check('the loot filter has the prices of that league', await p.wait(() => filterOf() === other, 45000, 200), filterOf())
  finds.check('and is written anew', await p.wait(() => fs.statSync(file).mtimeMs > wrote && whole(file), 10000, 200))

  // One poe.ninja has no prices of: the filter stays as it is, and its icon says so.
  await settle(p, none, () => pick(p, none))
  await checked(p, none, 'without prices')
  await shut(p)
  enter(ctx, s, 'map', 83)
  await p.overlay(true)
  /** What the icon's card says of leagues, once it says `id`. */
  const card = async (q, id, ms) => {
    const box = await mustCard(q, 'loot-filter'), now = () => q.places(O, 'words').filter(w => within(q.place('dock', 'card loot-filter') ?? box, w[1])).map(w => w[0]).filter(t => /prices are for/.test(t))
    await q.wait(() => now().some(t => t.includes(`the app is on ${id} now`)), ms)
    return now().join(' | ')
  }
  // Said 30 s after the filter was opened, as in today's app.
  const says = await card(p, none, 45000)
  finds.check("the Loot filter icon says the filter is of the league before", says.includes(`for ${other}, and the app is on ${none} now`), says || 'nothing of leagues')
  finds.check('and offers a rebuild', p.place(O, 'rebuild'), names(p))
  finds.check('the filter in the game is as it was', filterOf() === other, filterOf())
  await p.keep('icon')
  await p.act('move 5 5')

  await settle(p, PRIVATE[0], () => typeLeague(p, PRIVATE[0]))
  await settle(p, PRIVATE[1], () => typeLeague(p, PRIVATE[1], PRIVATE[0]))
  await checked(p, PRIVATE[1], 'in a private league')
  await shut(p)
  await p.overlay(true)
  const next = await card(p, PRIVATE[1], 8000)
  finds.check('from one private league to another the icon follows', next.includes(`the app is on ${PRIVATE[1]} now`), next || 'nothing of leagues')
  await p.act('move 5 5')
  await p.overlay(false)

  const q = await ctx.again()
  finds.check('after a restart it is still the one picked', leagueIn(config(s), game) === PRIVATE[1], leagueIn(config(s), game))
  await checked(q, PRIVATE[1], 'after a restart')
  await shut(q)
}, { covers: [] })

export default [area('settings-league', [league], {
  page: false,
  saved: prices,
  change: (c, game) => {
    c.woke.hints = without
    withFilter(c)
    Object.assign(widget(c, 'price-check'), { wokePinKey: 'Ctrl + P', builtinBrowser: false })
    if (game === 2) c.woke.poe2 = { ...c.woke.poe2, leagueId: LEAGUES[2][0] }; else c.leagueId = LEAGUES[1][0]
  },
  before: kept => { for (const g of [1, 2]) fs.mkdirSync(gameFolder(kept, g), { recursive: true }) }
})]
