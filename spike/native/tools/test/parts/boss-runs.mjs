// Boss runs, drawn by the app itself: its window with old kills, prices and chances of your own, its icon and card in
// a boss's arena, and what is kept over a restart. Every place comes from what the app says of itself. All parts are
// also played on a made-up app, fake/boss-runs.mjs. How to write one: ../WRITING-PARTS.md.
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { cross } from '../png.mjs'
import { sleep } from '../session.mjs'
import { config, widget, without } from './settings-page.mjs'
import { wants } from './windows.mjs'

const show = v => JSON.stringify(v)
export const RUNS = 'woke-boss-runs'
/** A boss of each game, one of its drops, and its arena as the log has it. */
export const BOSS = {
  1: { id: 'uber-exarch', name: 'Uber Searing Exarch', drop: 'The Celestial Brace', arena: ['MapWorldsPrimordialBoss3', 'Absence of Patience and Wisdom', 85], home: ['HideoutLuxurious', 'Luxurious Hideout', 60] },
  2: { id: 'poe2-xesht', name: 'Xesht, We That Are One', drop: 'Hand of Wisdom and Action', arena: ['BreachDomain_01', 'Twisted Domain', 82], home: ['HideoutFelled', 'Felled Hideout', 65] }
}
/** As an older version left it: no time, no level, and only what was ticked. */
const OLD = game => ({ selected: BOSS[game].id, kills: { [BOSS[game].id]: [{ drops: [{ name: BOSS[game].drop }] }] } })
let seeds = 61000

// ---- where things are ----

const names = p => [...new Set([...p.places('dock'), ...p.places('overlay')].map(a => a[0]))].slice(0, 60).join(', ') || 'nothing'
const meet = (a, b) => { const c = cross(a, b); return c[2] > 0 && c[3] > 0 }
const within = (p, box, name, kind = 'areas') => (box ? p.places('overlay', kind).filter(a => (name instanceof RegExp ? name.test(a[0]) : a[0] === name) && meet(a[1], box)) : [])
const win = p => p.place('overlay', RUNS)
const card = p => p.place('dock', 'card boss-runs')
const drop = (p, game) => within(p, win(p), `drop-${BOSS[game].drop}`)[0]?.[1] ?? null
const at = b => middle(b).map(Math.round).join(' ')
/** A click on something of the window or the card. */
async function press (p, name, box, how = 'click') {
  const b = await p.wait(() => within(p, box(), name)[0]?.[1], 3000)
  if (!b) throw new NotReached(`no ${name} in it: ${within(p, box(), /./).map(a => a[0]).slice(0, 60).join(', ') || names(p)}`)
  await p.act(`${how} ${at(b)}`)
  await sleep(300)
}
/** A line of the menu that is open, a window's or an icon's. */
async function line (p, words) {
  const b = await p.wait(() => p.place('overlay', words, 'words') ?? p.place('dock', words, 'words'), 3000)
  if (!b) throw new NotReached(`no "${words}" in a menu: ${[...p.places('dock', 'words'), ...p.places('overlay', 'words')].map(a => a[0]).slice(-15).join(' | ')}`)
  await p.click(middle(b))
  await sleep(300)
}
/** The window, opened as a player does. */
async function open (p) {
  await p.overlay(true)
  // One that was left open comes a moment after the overlay.
  if (!await p.wait(() => win(p), 700)) {
    await p.allTools()
    await p.act('type boss runs')
    await sleep(350)
    await p.key('Enter')
  }
  const up = await p.at('overlay', RUNS, 8000)
  await sleep(700)
  return up && win(p)
}
async function must (p) { if (!await open(p)) throw new NotReached(`Boss runs didn't open: ${names(p)}`) }
async function shut (p) { await press(p, 'close', () => win(p)); return p.gone('overlay', RUNS) }

// ---- what it keeps ----

const own = (s, game) => { const w = widget(config(s), RUNS); return (game === 2 ? w?.poe2 : w) ?? {} }
const kills = (s, game) => own(s, game).kills?.[BOSS[game].id] ?? []
const kept = (p, f) => p.wait(() => { try { return !!f() } catch { return false } }, 7000, 150)
const unit = (s, game) => config(s)?.woke?.priceUnit?.[`poe${game}`] ?? null

const log = (s, ctx) => ({
  enter: ([id, name, level]) => ctx.logged(s.kept, ctx.game, [`Generating level ${level} area "${id}" with seed ${++seeds}`, ctx.game === 2 ? `[SCENE] Set Source [${name}]` : `: You have entered ${name}.`])
})
const mine = (id, seconds, shows, not, run) => part(id, seconds, shows, not, (p, finds, ctx, s) => run(p, finds, ctx.game, s, ctx), { covers: [] })

const parts = [
  mine('boss-runs-window', 150, "The window opens from All tools on the boss picked before, with its drops, and a kill saved by an older version is still in My kills. Shut by its cross it opens again on the same boss.", 'That the numbers are right: the tests hold them against today\'s app.', async (p, finds, game, s) => {
    if (!finds.check('it opens', await open(p), names(p))) return
    await p.act('move 5 5')
    finds.check("the picked boss's drops are there", await p.wait(() => drop(p, game), 5000), names(p))
    finds.check('with what a run brings', ['entry', 'loot', 'run-time'].every(n => within(p, win(p), n).length), names(p))
    await p.keep('drops')
    await press(p, 'tab-My kills', () => win(p))
    finds.check('the old kill is there', await p.wait(() => within(p, win(p), 'kill-0').length, 4000), names(p))
    await p.act('move 5 5'); await sleep(300)
    await p.keep('old-kill')
    await press(p, 'tab-Rates & sources', () => win(p))
    finds.check('its drops have their chances to change', await p.wait(() => within(p, win(p), `rate-${BOSS[game].drop}`).length, 4000), names(p))
    await p.act('move 5 5'); await sleep(300)
    await p.keep('rates')
    finds.check('the old kill is still saved', kills(s, game).length === 1 && kills(s, game)[0].drops?.[0]?.name === BOSS[game].drop, show(kills(s, game)))
    finds.check('its cross shuts it', await shut(p), names(p))
    finds.check('it opens again', await open(p), names(p))
    await press(p, 'tab-Drops', () => win(p))
    finds.check('on the same boss', await p.wait(() => drop(p, game), 4000), names(p))
    await shut(p)
    await p.overlay(false)
  }),
  mine('boss-runs-numbers', 200, 'A drop is left out and counted again by Undo; a price of your own is dropped by Escape, kept by Enter and taken back by its menu; the wheel steps the run time and a chance typed is kept. Each is in the settings.', '', async (p, finds, game, s) => {
    const { id, drop: name } = BOSS[game]
    await must(p)
    await press(p, 'tab-Drops', () => win(p))
    const row = () => drop(p, game)
    if (!await p.wait(row, 5000)) throw new NotReached(`no row of ${name}: ${names(p)}`)
    // Its buttons come up under the mouse.
    await p.act(`move ${at(row())}`)
    await press(p, 'leave', row)
    finds.check('left out, it is saved', await kept(p, () => own(s, game).dropToggles[id][name] === false), show(own(s, game).dropToggles))
    await p.act('move 5 5'); await sleep(300)
    await p.keep('left-out')
    await p.tap('overlay', 'note-undo')
    finds.check('Undo counts it again', await kept(p, () => !(name in (own(s, game).dropToggles[id] ?? {}))), show(own(s, game).dropToggles))

    const price = () => own(s, game).customPrices?.[name]
    await press(p, 'cost', row)
    if (!finds.check('a click on the price opens a box', await p.wait(() => within(p, win(p), 'price-box').length, 3000), names(p))) return
    await p.act('type 77')
    await p.key('Escape')
    finds.check('Escape shuts only the box', await p.wait(() => win(p) && !within(p, win(p), 'price-box').length, 3000) && !await p.front(), names(p))
    await sleep(1200)
    finds.check('and nothing of it is kept', price() === undefined, show(price()))
    await press(p, 'cost', row)
    await p.wait(() => within(p, win(p), 'price-box').length, 3000)
    await p.act('type 7')
    await p.key('Enter')
    finds.check('Enter keeps it', await kept(p, () => price() > 0), show(own(s, game).customPrices))
    await p.act('move 5 5'); await sleep(400)
    await p.keep('own-price')
    await press(p, row() ? `drop-${name}` : 'cost', () => win(p), 'right')
    await sleep(300)
    await p.keep('row-menu')
    await line(p, "Back to poe.ninja's price")
    finds.check("the menu goes back to poe.ninja's", await kept(p, () => price() === undefined), show(own(s, game).customPrices))

    const time = () => own(s, game).runSeconds?.[id], was = time()
    await p.act(`move ${at(within(p, win(p), 'run-time')[0]?.[1] ?? [0, 0, 0, 0])}`)
    await p.act('wheel -120')
    finds.check('the wheel steps the run time', await kept(p, () => time() > 0 && time() !== was), `${was}, then ${time()}`)
    await press(p, 'tab-Rates & sources', () => win(p))
    await press(p, 'rate', () => within(p, win(p), `rate-${name}`)[0]?.[1])
    await p.key('Ctrl+A')
    await p.act('type 12.5')
    await p.key('Enter')
    finds.check('a chance typed is kept', await kept(p, () => Math.abs(own(s, game).rates[id][name] - 0.125) < 1e-9), show(own(s, game).rates))
    await p.act('move 5 5'); await sleep(300)
    await p.keep('own-rate')
    await press(p, 'tab-Drops', () => win(p))
    await shut(p)
    await p.overlay(false)
  }),
  mine('boss-runs-price-unit', 90, "A right click on a price offers the units of the game, in the row's own menu and alone off a row, and a pick is saved for every window. Off a price the row's menu has none.", 'That every other window shows it too.', async (p, finds, game, s) => {
    await must(p)
    await press(p, 'tab-Drops', () => win(p))
    if (!await p.wait(() => drop(p, game), 5000)) throw new NotReached(`no drops: ${names(p)}`)
    const units = () => ['Exalted', 'Chaos', 'Divines'].filter(u => p.place('overlay', u))
    const all = game === 2 ? ['Exalted', 'Chaos', 'Divines'] : ['Chaos', 'Divines']
    const row = p.places('overlay').filter(a => /^drop-/.test(a[0]) && meet(a[1], win(p))).find(a => within(p, a[1], /\d/, 'words').length || within(p, a[1], 'cost').length)
    const b = row && within(p, row[1], 'cost')[0]?.[1]
    if (!b) throw new NotReached(`no price in a row: ${names(p)}`)
    await p.act(`right ${at(b)}`)
    finds.check("on a row's price: its units under the row's own lines", await p.wait(() => units().length, 3000) && show(units()) === show(all) && p.place('overlay', 'Leave out', 'words'), units().join(', ') || names(p))
    await p.keep('in-row')
    await press(p, 'Divines', () => p.place('overlay', 'Divines'))
    finds.check('Divines is saved', await kept(p, () => unit(s, game) === 'div'), show(unit(s, game)))
    await p.keep('divines')
    await p.key('Escape')
    finds.check('Escape shuts the menu alone', await p.wait(() => !units().length, 3000) && win(p) && !await p.front(), names(p))
    // On the chance, which is no price.
    await press(p, 'chance', () => row[1], 'right')
    finds.check("off a price the row's menu is without them", await p.wait(() => p.place('overlay', 'Leave out', 'words'), 3000) && !units().length, units().join(', ') || names(p))
    await p.key('Escape'); await sleep(300)
    await press(p, 'entry', () => win(p), 'right')
    finds.check('a price off a row has them alone', await p.wait(() => units().length, 3000) && show(units()) === show(all) && !p.place('overlay', 'Hide window', 'words'), units().join(', ') || names(p))
    await p.keep('alone')
    const first = game === 2 ? 'Exalted' : 'Chaos'
    await press(p, first, () => p.place('overlay', first))
    finds.check(`${first} is saved`, await kept(p, () => unit(s, game) === (game === 2 ? 'ex' : 'chaos')), show(unit(s, game)))
    await p.key('Escape'); await sleep(300)
    await shut(p)
    await p.overlay(false)
  }),
  mine('boss-runs-kills', 150, 'A kill with a ticked drop is saved after the old one, is removed by its menu and comes back with Undo, and after the app was shut and started both are there.', '', async (p, finds, game, s, ctx) => {
    const { drop: name } = BOSS[game], had = kills(s, game).length
    await must(p)
    await press(p, 'log-kill', () => win(p))
    await press(p, `got-${name}`, () => win(p))
    await p.act('move 5 5'); await sleep(300)
    await p.keep('form')
    await press(p, 'save-kill', () => win(p))
    const mine = () => { const l = kills(s, game); return l.length === had + 1 && l.at(-1).ts > Date.now() - 600_000 && l.at(-1).drops?.[0]?.name === name }
    if (!finds.check('the kill is saved, with its drop', await kept(p, mine), show(kills(s, game)))) return
    finds.check('and the old one stays as it was', kills(s, game)[0].drops?.[0]?.name === name && had === 1, show(kills(s, game)))
    await press(p, 'tab-My kills', () => win(p))
    const last = `kill-${had}`
    finds.check('both are in the list', await p.wait(() => within(p, win(p), last).length && within(p, win(p), 'kill-0').length, 4000), names(p))
    await p.act('move 5 5'); await sleep(300)
    await p.keep('kills')
    // Beside its drops, which have a menu of their own.
    await press(p, 'when', () => within(p, win(p), last)[0]?.[1], 'right')
    await line(p, 'Remove kill')
    finds.check('its menu removes it', await kept(p, () => kills(s, game).length === had), show(kills(s, game)))
    await p.tap('overlay', 'note-undo')
    finds.check('Undo brings it back', await kept(p, mine), show(kills(s, game)))
    await shut(p)

    const q = await ctx.again()
    finds.check('after a restart both are saved', kills(s, game).length === had + 1, show(kills(s, game)))
    await must(q)
    await press(q, 'tab-My kills', () => win(q))
    finds.check('and in the window', await q.wait(() => within(q, win(q), last).length && within(q, win(q), 'kill-0').length, 5000), names(q))
    await q.act('move 5 5'); await sleep(300)
    await q.keep('after-restart')
    await shut(q)
    await q.overlay(false)
  }),
  mine('boss-runs-arena', 150, "Its icon comes in a boss's arena and goes at home. The card under the mouse has that boss, its drops and your kills, and the game keeps the keyboard; the icon's menu opens the form for that boss.", 'The item\'s own menu on the card: that is in dock-cards.', async (p, finds, game, s, ctx) => {
    const { id, name, drop: what, arena, home } = BOSS[game], says = log(s, ctx), icon = () => p.place('dock', 'icon boss-runs')
    says.enter(home); await sleep(1500)
    finds.check('no icon at home', !icon(), names(p))
    says.enter(arena)
    if (!finds.check('the icon comes in the arena', await p.wait(icon, 12000), names(p))) return
    await sleep(800)
    await p.got()
    await p.act(`move ${at(icon())}`)
    if (!finds.check('its card opens under the mouse', await p.wait(() => card(p), 3000), names(p))) return
    await sleep(400)
    finds.check(`it has ${name}`, within(p, card(p), `here-${id}`).length, names(p))
    finds.check('with its drop', within(p, card(p), `here-${what}`).length, names(p))
    finds.check('and your own runs', within(p, card(p), 'average').length, names(p))
    const got = await p.got()
    finds.check('the game stays in front and gets nothing', await p.front() && !got, got)
    await p.keep('card')
    await p.act('move 5 5')
    finds.check('it shuts after', await p.wait(() => !card(p), 3000), names(p))

    await p.overlay(true); await sleep(400)
    await p.act(`right ${at(icon() ?? [0, 0, 0, 0])}`)
    if (!await p.at('dock', 'menu boss-runs')) throw new NotReached(`no menu on its icon: ${names(p)}`)
    await line(p, 'Log a kill')
    finds.check('Log a kill opens the form', await p.wait(() => within(p, win(p), 'save-kill').length, 8000), names(p))
    finds.check('of that boss', within(p, win(p), `got-${what}`).length && own(s, game).selected === id, `${own(s, game).selected}. ${names(p)}`)
    await p.act('move 5 5'); await sleep(300)
    await p.keep('form')
    const had = kills(s, game).length
    await press(p, 'cancel-kill', () => win(p))
    await sleep(1200)
    finds.check('Cancel saves nothing', kills(s, game).length === had, show(kills(s, game)))
    await shut(p)
    await p.overlay(false)
    says.enter(home)
    finds.check('back home the icon goes', await p.wait(() => !icon(), 8000), names(p))
  })
]

export default [{
  name: 'boss-runs', page: true, start: 60000, parts,
  open: start(ctx => ({
    run: 'tools', title: `Woke boss runs ${ctx.game}`, saved: true, page: false,
    change: c => { c.woke.hints = without; wants(c, RUNS, { wmTitle: 'Boss runs', ...(ctx.game === 2 ? { poe2: OLD(2) } : OLD(1)) }) }
  }))
}]
