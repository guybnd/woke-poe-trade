// The Campaign guide, the Run timer and the Labyrinth, drawn by the app itself: their icons and cards over the
// game, their windows, their keys, and what of them goes through the Settings page and the search. Every place
// comes from what the app says of itself. The guide, the timer and the lab without a page are also played on a
// made-up app, fake/campaign.mjs. How to write one: ../WRITING-PARTS.md.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { cross } from '../png.mjs'
import { sleep } from '../session.mjs'
import { button, config, isOn, of as setting, page, text as pageText, turn, widget, without } from './settings-page.mjs'
import { wants } from './windows.mjs'
import { openSearch, searchRow, searchSays } from './ctrl-space.mjs'

const show = v => JSON.stringify(v)
export const GUIDE = 'woke-campaign', TIMER = 'woke-run-timer', LAB = 'woke-lab'
/** The first zones of each game, `[area, name, level]`. */
const ZONES = {
  1: [['1_1_1', 'The Twilight Strand', 1], ['1_1_2', 'The Coast', 2], ['1_1_3', 'The Mud Flats', 4]],
  2: [['G1_1', 'The Riverbank', 1], ['G1_2', 'Clearfell', 2], ['G1_4', 'The Grelwood', 4]]
}
const WHO = { 1: 'WokeTester (Witch)', 2: 'WokeTester (Sorceress)' }
const PAGE = 'Campaign & run timer'
/** Nobody has these by default, and the app itself presses none. */
const KEYS = { card: 'Ctrl+Alt+K', next: 'Ctrl+Alt+O', prev: 'Ctrl+Alt+I', pause: 'Ctrl+Alt+U', splits: 'Ctrl+Alt+Z', lab: 'Ctrl+Alt+L' }
const set = k => k.replaceAll('+', ' + ')
let seeds = 52000

// ---- where things are ----

const names = p => [...new Set([...p.places('dock'), ...p.places('overlay')].map(a => a[0]))].slice(0, 60).join(', ') || 'nothing'
const meet = (a, b) => { const c = cross(a, b); return c[2] > 0 && c[3] > 0 }
const within = (p, box, name, kind = 'areas') => (box ? p.places('overlay', kind).filter(a => (name instanceof RegExp ? name.test(a[0]) : a[0] === name) && meet(a[1], box)) : [])
const spoken = (p, box) => within(p, box, /./, 'words').map(a => a[0])
const card = (p, id) => p.place('dock', `card ${id}`)
/** The number of the step you're on: the top one of a card, which stands under those that are done. */
export const step = (p, box = card(p, 'campaign')) => { const all = within(p, box, /^step-\d+$/).sort((a, b) => a[1][1] - b[1][1]); return all.length ? +all[0][0].slice(5) : null }
/** A time of the form 1:02 or 1:02:03 among words, in seconds. */
const seconds = words => { const m = words.map(w => /^(?:(\d+):)?(\d+):(\d\d)$/.exec(w)).find(Boolean); return m ? (+(m[1] ?? 0)) * 3600 + +m[2] * 60 + +m[3] : null }

const need = async (p, id, ms = 12000) => { if (!await p.at('dock', `icon ${id}`, ms)) throw new NotReached(`no ${id} icon: ${names(p)}`); await sleep(700) }
const away = async p => { await p.act('move 5 5'); return p.wait(() => !p.places('dock').some(a => /^(card|menu) /.test(a[0])), 3000) }
/** Rests on an icon until its card is there. */
async function rest (p, id) {
  await need(p, id)
  await p.act(`move ${middle(p.place('dock', `icon ${id}`)).map(Math.round).join(' ')}`)
  const up = await p.wait(() => card(p, id), 3000)
  await sleep(400)
  return up && card(p, id)
}
async function mustRest (p, id) { const c = await rest(p, id); if (!c) throw new NotReached(`the ${id} card didn't open: ${names(p)}`); return c }
/** A click on something of a card or a window. */
async function press (p, name, box, how = 'click') {
  const b = await p.wait(() => within(p, box(), name)[0]?.[1], 3000)
  if (!b) throw new NotReached(`no ${name} in it: ${within(p, box(), /./).map(a => a[0]).join(', ') || names(p)}`)
  await p.act(`${how} ${middle(b).map(Math.round).join(' ')}`)
  await sleep(300)
}
/** A tool's own window, opened as a player does. */
export async function open (p, type, name) {
  await p.overlay(true)
  // One that was left open comes a moment after the overlay.
  if (!await p.wait(() => p.place('overlay', type), 700)) {
    await p.allTools()
    await p.act(`type ${name}`)
    await sleep(350)
    await p.key('Enter')
  }
  const up = await p.at('overlay', type, 8000)
  await sleep(600)
  return up && p.place('overlay', type)
}
export async function must (p, type, name) { const w = await open(p, type, name); if (!w) throw new NotReached(`${name} didn't open: ${names(p)}`); return w }
/** The window's own cross. */
export async function shutOwn (p, type) {
  await press(p, 'close', () => p.place('overlay', type))
  return p.gone('overlay', type)
}
/** A key with the game in front: how often the app heard it, and what the game got. */
async function key (p, k, ms = 700) {
  if (!await p.overlay(false)) throw new NotReached('the game is not in front')
  await p.got()
  p.mark()
  await p.key(k)
  const heard = !!await p.wait(() => p.said(`hotkey ${set(k)}`), 2000)
  await sleep(ms)
  return { heard, got: await p.got() }
}

// ---- what the game says ----

const log = (s, ctx) => {
  const lines = (...said) => ctx.logged(s.kept, ctx.game, said)
  const enter = ([id, name, level]) => lines(`Generating level ${level} area "${id}" with seed ${++seeds}`, ctx.game === 2 ? `[SCENE] Set Source [${name}]` : `: You have entered ${name}.`)
  return { enter, zone: n => enter(ZONES[ctx.game][n]), level: n => lines(`: ${WHO[ctx.game]} is now level ${n}`), name: n => ZONES[ctx.game][n][1] }
}
/** A new character out of the first zone, so that a run goes. */
async function begin (p, game) {
  game.zone(0); await sleep(900)
  game.level(2); await sleep(500)
  game.zone(1); await sleep(900)
}
const mine = (id, seconds, shows, not, run, more = {}) => part(id, seconds, shows, not, (p, finds, ctx, s) => run(p, finds, log(s, ctx), ctx, s), { covers: [], ...more })

// ---- the guide over the game ----

const zoneIs = (p, name, box = () => card(p, 'campaign')) => p.wait(() => spoken(p, box()).includes(name), 5000)
const guide = [
  mine('campaign-guide', 120, "Campaign's icon comes in the first zone, with the run's time and your level beside it; its card opens under the mouse with the zone and your steps, and held open by a click its buttons move the step on and back.", 'That each step is right for its zone: the pictures, and the tests of the route.', async (p, finds, game) => {
    await begin(p, game)
    if (!finds.check('the icon comes', await p.at('dock', 'icon campaign', 12000), names(p))) return
    const beside = () => p.places('overlay', 'words').map(a => a[0])
    finds.check('your level stands beside it', await p.wait(() => beside().some(w => /^Lv 2\b/.test(w)), 5000), beside().join(' | '))
    const first = await p.wait(() => seconds(beside()), 4000)
    finds.check("and the run's time goes on there", first !== null && await p.wait(() => seconds(beside()) > first, 4000), `${first} s, then ${seconds(beside())} s`)
    await p.keep('icon')
    const c = await rest(p, 'campaign')
    if (!finds.check('its card opens under the mouse', c, names(p))) return
    finds.check('it names the zone', await zoneIs(p, game.name(1)), spoken(p, c).join(' | '))
    finds.check('it has the step you are on', step(p) !== null, names(p))
    finds.check('the game stays in front', await p.front())
    await p.keep('card')
    finds.check('it shuts after', await away(p), names(p))

    await p.overlay(true)
    await sleep(400)
    await p.tap('dock', 'icon campaign')
    if (!finds.check('a click holds it, with its buttons', await p.wait(() => within(p, card(p, 'campaign'), 'on').length, 3000), names(p))) return
    await p.keep('card-held')
    const was = step(p)
    await press(p, 'on', () => card(p, 'campaign'))
    finds.check('Step done moves it on by one', was !== null && await p.wait(() => step(p) === was + 1, 3000), `${was}, then ${step(p)}`)
    await p.keep('card-step-done')
    await press(p, 'back', () => card(p, 'campaign'))
    finds.check('Step back moves it back', await p.wait(() => step(p) === was, 3000), `${was + 1}, then ${step(p)}`)
    await p.tap('dock', 'icon campaign')
    finds.check('another click lets go of it', await away(p), names(p))
    await p.overlay(false)
  }),
  mine('campaign-pinned', 100, 'The card pinned from its icon stays while you play, and follows you into the next zone.', 'Moving, fading and the click that goes through: that is in pins, the same for every card.', async (p, finds, game) => {
    await begin(p, game)
    await need(p, 'campaign')
    const pin = () => p.place('dock', 'pin campaign')
    await p.act(`right ${middle(p.place('dock', 'icon campaign')).map(Math.round).join(' ')}`)
    if (!await p.at('dock', 'menu campaign')) throw new NotReached(`no menu on its icon: ${names(p)}`)
    await press(p, 'pin-card', () => p.place('dock', 'menu campaign'))
    if (!finds.check('the card is pinned', await p.wait(pin, 3000), names(p))) return
    await away(p)
    finds.check('it names the zone', await zoneIs(p, game.name(1), pin), spoken(p, pin()).join(' | '))
    game.zone(2)
    // What the app said of the log it follows: a card that stands still may have lost it.
    finds.check('in the next zone it names that one', await zoneIs(p, game.name(2), pin), [...spoken(p, pin()), ...p.session.log.filter(l => l.includes('[game log]'))].join(' | '))
    finds.check('the game stays in front', await p.front())
    await p.keep('pinned')
    await p.overlay(true)
    await p.act(`move ${middle(pin()).map(Math.round).join(' ')}`)
    await press(p, 'pin-close', pin)
    finds.check('unpinned it goes', await p.wait(() => !pin(), 3000), names(p))
    await p.overlay(false)
  }),
  mine('campaign-step-keys', 90, "The keys for step done and step back move the guide with its card shut, and the wheel over the icon does the same. The game gets none of it.", 'With the card held by its own key: that is in tool-hotkeys.', async (p, finds, game) => {
    await begin(p, game)
    const now = async () => { await mustRest(p, 'campaign'); const n = step(p); await away(p); return n }
    const was = await now()
    if (was === null) throw new NotReached(`no step on the card: ${names(p)}`)
    const on = await key(p, KEYS.next), then = await now()
    finds.check('step done moves it on by one', on.heard && !on.got && then === was + 1, `heard: ${on.heard}, the game got "${on.got}", step ${was}, then ${then}`)
    const back = await key(p, KEYS.prev), again = await now()
    finds.check('step back moves it back', back.heard && !back.got && again === was, `heard: ${back.heard}, the game got "${back.got}", step ${then}, then ${again}`)
    await mustRest(p, 'campaign')
    await p.got()
    await p.act('wheel -120')
    finds.check('the wheel down moves it on', await p.wait(() => step(p) === was + 1, 3000), `${was}, then ${step(p)}`)
    // Two notches within 120 ms count as one step.
    await sleep(250)
    await p.act('wheel 120')
    finds.check('the wheel up moves it back', await p.wait(() => step(p) === was, 3000), `${was + 1}, then ${step(p)}`)
    const got = await p.got()
    finds.check('the game got none of it', !got, got)
    await away(p)
  })
]

// ---- the run timer ----

const ACTS = { 1: 10, 2: 6 }, PACE = 1_700_000
/** Runs a player has: a best one, a slower one, and one quit in act 2. */
const PAST = game => {
  // PoE 2's runs of Early Access never count as the best: these begin after it (EARLY_RAN in crates/campaign/src/runs.rs).
  const at = Math.max(Date.now() - 10 * 86_400_000, 1_797_015_600_000 - 86_400_000 + 3_600_000)
  const run = (n, name, acts, pace) => ({
    id: at + n * 86_400_000, startedAt: at + n * 86_400_000, elapsedMs: acts * pace, runningSince: null, act: Math.min(acts, ACTS[game]), zone: '', zoneSinceMs: 0, charName: name, className: game === 1 ? 'Witch' : 'Sorceress', level: acts * 6,
    splits: Array.from({ length: acts }, (_, i) => ({ act: i + 1, totalMs: (i + 1) * pace, level: (i + 1) * 6, townMs: (i + 1) * 60_000, afkMs: 0, bothMs: 0 })), marks: [], finished: acts === ACTS[game], endedAt: at + n * 86_400_000 + acts * pace, townMs: acts * 60_000, afkMs: 0, bothMs: 0
  })
  return [run(3, 'QuitEarly', 1, PACE + 90_000), run(2, 'SlowerRun', ACTS[game], PACE + 60_000), run(1, 'BestRun', ACTS[game], PACE)]
}
const timerOf = (s, game) => { const w = widget(config(s), TIMER); return game === 2 ? w?.poe2 : w }
const win = p => p.place('overlay', TIMER)
const total = p => { const b = within(p, win(p), 'total')[0]?.[1]; return b ? seconds(within(p, b, /./, 'words').map(a => a[0])) : null }
const timer = [
  mine('run-timer-by-hand', 90, "With no run going the window's button starts one: the clock goes, and has gone on after you played a while with the overlay shut. Ended in its first minute, that run is not kept.", '', async (p, finds, game, ctx, s) => {
    await must(p, TIMER, 'run timer')
    await press(p, 'start', () => win(p))
    await p.act('move 5 5')
    const first = await p.wait(() => (within(p, win(p), 'pause').length ? total(p) : null), 4000)
    finds.check('the clock goes', first !== null && await p.wait(() => total(p) > first, 4000), `${first} s, then ${total(p)} s`)
    const shown = total(p)
    await p.overlay(false)
    await sleep(2500)
    await p.overlay(true)
    // Read at once: a clock that only starts now would get there too.
    await sleep(300)
    const later = total(p)
    finds.check('it has gone on while you played', shown !== null && later >= shown + 2, `${shown} s, then ${later} s`)
    await press(p, 'end', () => win(p))
    finds.check('ended, one can be started again', await p.wait(() => within(p, win(p), 'start').length, 4000), names(p))
    await sleep(1500)
    finds.check('and so short a run is not kept', timerOf(s, ctx.game)?.history?.length === PAST(ctx.game).length, `${timerOf(s, ctx.game)?.history?.length} past runs`)
    await shutOwn(p, TIMER)
    await p.overlay(false)
  }),
  mine('run-timer-window', 200, "The Run timer's window opens from All tools: Splits with the clock going and every act, Timeline of the run, Past runs with the best one marked. Town time can be left out, a past run opened, removed and brought back, and the window opens again as it was.", 'That the times are right: the tests hold them against today\'s app. The runs in it are made up.', async (p, finds, game, ctx, s) => {
    await begin(p, game)
    await must(p, TIMER, 'run timer')
    await p.act('move 5 5')
    const first = await p.wait(() => total(p), 4000)
    finds.check('Splits: the clock goes on', first !== null && await p.wait(() => total(p) > first, 4000), `${first} s, then ${total(p)} s`)
    // The later ones can be further down than the window is tall.
    finds.check('the acts have their rows', [0, 1, 2].every(n => within(p, win(p), `act-${n}`).length), names(p))
    await p.keep('splits')
    const skips = () => !!timerOf(s, ctx.game)?.skipTown, was = skips()
    await press(p, 'town', () => win(p))
    finds.check('a click on Town & hideout leaves that time out', await p.wait(() => skips() === !was, 6000, 200), `skipTown ${skips()}, was ${was}`)
    await press(p, 'town', () => win(p))
    finds.check('and another counts it again', await p.wait(() => skips() === was, 6000, 200))

    await press(p, 'tab-Timeline', () => win(p))
    finds.check("Timeline shows the run's, by zones or steps", await p.wait(() => within(p, win(p), 'view').length, 5000), names(p))
    finds.check('and Splits is gone', !within(p, win(p), 'total').length, names(p))
    await p.act('move 5 5'); await sleep(500)
    await p.keep('timeline')

    await press(p, 'tab-Past runs', () => win(p))
    const kept = timerOf(s, ctx.game)?.history ?? [], id = n => `run-${kept.find(r => r.charName === n)?.id}`
    finds.check('Past runs lists the two that were finished', await p.wait(() => ['BestRun', 'SlowerRun'].every(n => within(p, win(p), id(n)).length), 4000), names(p))
    const seal = within(p, win(p), 'best')[0]?.[1], row = within(p, win(p), id('BestRun'))[0]?.[1]
    finds.check('the best one is marked, and no other', within(p, win(p), 'best').length === 1 && !!row && !!seal && meet(seal, row), `${show(seal)}, its row ${show(row)}`)
    await press(p, 'quits', () => win(p))
    finds.check('those quit early unfold', await p.wait(() => within(p, win(p), id('QuitEarly')).length, 3000), names(p))
    await p.act('move 5 5'); await sleep(400)
    await p.keep('past-runs')

    await press(p, id('SlowerRun'), () => win(p))
    finds.check('a click opens that run', await p.wait(() => within(p, win(p), 'back').length, 4000), names(p))
    await sleep(900)
    await p.keep('past-run')
    await press(p, 'back', () => win(p))
    finds.check('Runs goes back to the list', await p.wait(() => within(p, win(p), id('SlowerRun')).length, 3000), names(p))

    const slower = id('SlowerRun')
    await press(p, slower, () => win(p), 'right')
    const remove = await p.wait(() => p.place('overlay', 'Remove', 'words'), 3000)
    if (!remove) throw new NotReached(`a right click on it opened no menu: ${names(p)}`)
    await p.click(middle(remove))
    finds.check('Remove takes it off the list', await p.wait(() => !within(p, win(p), slower).length, 4000), names(p))
    await p.tap('overlay', 'note-undo')
    finds.check('Undo brings it back', await p.wait(() => within(p, win(p), slower).length, 4000), names(p))

    finds.check('its cross shuts the window', await shutOwn(p, TIMER), names(p))
    finds.check('it opens again', await open(p, TIMER, 'run timer'), names(p))
    if (win(p)) await shutOwn(p, TIMER)
    await p.overlay(false)
  }),
  mine('run-timer-pause', 100, "The run timer's key pauses the run with the game in front and sets it going again, and its other key opens the window on Splits.", '', async (p, finds, game) => {
    await begin(p, game)
    const paused = async () => { await mustRest(p, 'campaign'); return within(p, card(p, 'campaign'), 'paused').length > 0 }
    if (await paused()) throw new NotReached('the run is paused already')
    await away(p)
    const off = await key(p, KEYS.pause)
    finds.check('the key pauses it', off.heard && !off.got && await paused(), `heard: ${off.heard}, the game got "${off.got}". ${names(p)}`)
    const time = () => { const b = within(p, card(p, 'campaign'), 'run-times')[0]?.[1]; return b ? seconds(within(p, b, /./, 'words').map(a => a[0])) : null }
    const first = time()
    await sleep(2300)
    finds.check('and its clock stands still', first !== null && time() === first, `${first} s, then ${time()} s`)
    await p.keep('paused')
    await away(p)
    const on = await key(p, KEYS.pause)
    finds.check('the key again sets it going', on.heard && !on.got && !await paused() && await p.wait(() => time() > first, 4000), `heard: ${on.heard}, ${first} s, then ${time()} s`)
    await away(p)
    const open = await key(p, KEYS.splits, 300)
    finds.check('the other key opens its window on Splits', open.heard && !open.got && await p.wait(() => win(p) && within(p, win(p), 'total').length, 6000), `heard: ${open.heard}. ${names(p)}`)
    if (win(p)) finds.check('and it shuts', await shutOwn(p, TIMER), names(p))
    await p.overlay(false)
  })
]

// ---- the lab ----

const PLAZA = ['Labyrinth_Airlock', "Aspirants' Plaza", 33], ROOM = ['3_Labyrinth_OH_straight', 'Estate Path', 68], HOME = ['HideoutLuxurious', 'Luxurious Hideout', 60]
const lab = [
  mine('lab', 150, "Its icon comes in Aspirants' Plaza and goes when you leave; the card has the four labs to pick from, and the first room says which one you're in. The window lists all four. With no answer from poelab both say so and offer to try again; the page opens in the browser.", 'The layout itself: that is in lab-picture, with --live.', async (p, finds, game) => {
    game.enter(HOME); await sleep(700)
    finds.check('no icon outside', !p.place('dock', 'icon lab'), names(p))
    game.enter(PLAZA)
    if (!finds.check('the icon comes in the plaza', await p.at('dock', 'icon lab', 12000), names(p))) return
    const c = await mustRest(p, 'lab')
    finds.check('its card has the four labs', within(p, c, /^lab-\d$/).length === 4, names(p))
    finds.check('it says that the layout did not come', await p.wait(() => within(p, card(p, 'lab'), 'again').length, 8000), names(p))
    await p.keep('card-no-layout')
    await away(p)
    game.enter(ROOM)
    await sleep(900)
    const head = await rest(p, 'lab')
    finds.check("in the first room it knows which lab you're in", await p.wait(() => spoken(p, card(p, 'lab')).includes('Merciless Labyrinth'), 5000), spoken(p, head).join(' | '))
    await away(p)
    game.enter(HOME)
    finds.check('back home the icon goes', await p.gone('dock', 'icon lab', 8000), names(p))

    await must(p, LAB, 'labyrinth')
    const w = () => p.place('overlay', LAB)
    finds.check('the window lists all four', ['normal', 'cruel', 'merciless', 'uber'].every(l => within(p, w(), l).length), names(p))
    await press(p, 'cruel', () => w())
    finds.check('a click asks for its layout, and neither the picture nor poelab\'s page comes, and it says so', await p.wait(() => within(p, w(), 'again').length, 30000), names(p))
    await p.act('move 5 5'); await sleep(300)
    await p.keep('window-no-layout')
    p.mark()
    await press(p, 'page', () => w())
    finds.check("the button beside it asks for poelab's page in the browser", await p.wait(() => p.said('not opened, this start calls no real site: https://www.poelab.com/'), 3000), 'no word of it in the log')
    finds.check('its cross shuts the window', await shutOwn(p, LAB), names(p))
    await p.overlay(false)
  }, { games: [1] })
]
/** poelab, and where the check of the browser that stands before its pages comes from. */
const POELAB = ['www.poelab.com', 'challenges.cloudflare.com']
const labLive = [
  mine('lab-picture', 120, "poelab's picture of the day: in the window, big after a click, and on the card in the plaza.", 'That it is the right one for today: the pictures. Early in the day poelab may still have the one of yesterday, and the app says so.', async (p, finds, game) => {
    await must(p, LAB, 'labyrinth')
    const w = () => p.place('overlay', LAB)
    await press(p, 'uber', () => w())
    // poelab may answer the app with a check of the browser: its page is in the window then, and the picture comes from there if it can.
    const state = () => within(p, w(), 'picture').length ? 'here' : within(p, w(), 'poelab').length ? 'page' : within(p, w(), 'again').length ? 'failed' : null
    let came = await p.wait(state, 40000, 200)
    if (came === 'page') came = await p.wait(() => state() !== 'page' && state(), 25000, 200) || state()
    if (!finds.check("the picture comes, or poelab's own page", came === 'here' || came === 'page', came === 'failed' ? `poelab gave neither: ${spoken(p, w()).join(' | ')}` : names(p))) return
    if (came === 'page') {
      await p.act('move 5 5'); await sleep(800)
      await p.keep('window-page')
      finds.check('with a button for the browser beside it', within(p, w(), 'site-out').length === 1, names(p))
      await shutOwn(p, LAB)
      await p.overlay(false)
      finds.unproven("the layout itself: the window had poelab's page and no picture from it. Look at the picture for whether that is its check of the browser, or the layout")
      return
    }
    await p.act('move 5 5'); await sleep(800)
    await p.keep('window')
    const small = await p.shot('small')
    await press(p, 'picture', () => w())
    await p.act('move 5 5'); await sleep(600)
    const big = await p.shot('big')
    finds.check('a click shows it at its real size', small.changed(big, w()).share > 0.05, `${Math.round(small.changed(big, w()).share * 100)} % of the window changed`)
    await p.keep('window-big')
    await press(p, 'picture', () => w())
    await shutOwn(p, LAB)
    await p.overlay(false)

    game.enter(PLAZA)
    await need(p, 'lab')
    const c = await mustRest(p, 'lab')
    const tall = await p.wait(() => { const b = card(p, 'lab'); return b && !within(p, b, 'again').length && b[3] > c[2] * 0.35 }, 30000, 200)
    finds.check('the card in the plaza has it too', tall, `${show(card(p, 'lab'))}. ${names(p)}`)
    await sleep(500)
    await p.keep('card')
    await away(p)
    game.enter(HOME)
    finds.check('back home the icon goes', await p.gone('dock', 'icon lab', 8000), names(p))
    finds.unproven("whether it is today's layout: look at the pictures")
  }, { games: [1], live: true, sites: POELAB })
]

// ---- through the tools' page ----

const throughPage = [
  mine('run-timer-pause/search', 120, 'Ctrl + Space, "pause", Enter pauses the run and gives the game back; the same again sets it going.', '', async (p, finds, game) => {
    await begin(p, game)
    const paused = async () => { await mustRest(p, 'campaign'); const n = within(p, card(p, 'campaign'), 'paused').length > 0; await away(p); return n }
    if (await paused()) throw new NotReached('the run is paused already')
    for (const want of [true, false]) {
      const word = want ? 'pauses it' : 'sets it going again'
      await openSearch(p, 'pause or resume')
      if (!finds.check(`the search has it (${word})`, await p.wait(() => searchRow(p, /^Pause or resume the run timer/), 5000), searchSays(p).slice(0, 200))) return
      await sleep(400)
      if (want) await p.keep('search')
      await p.key('Enter')
      finds.check(`Enter gives the game back (${word})`, await p.wait(() => p.front(), 4000))
      await sleep(400)
      finds.check(`and ${word}`, await paused() === want, names(p))
    }
  }),
  mine('campaign-off-and-on', 150, 'Switched off on its page of the Settings, the guide\'s icon goes while you play on; switched on again it comes back, in the zone you are in by then.', '', async (p, finds, game, ctx, s) => {
    await begin(p, game)
    await need(p, 'campaign')
    await page(p, PAGE)
    const toggle = setting('Campaign')
    if (await isOn(p, toggle) !== true) throw new NotReached(`its switch isn't on: ${pageText(p).slice(0, 200)}`)
    finds.check('its switch goes off', await turn(p, toggle, false))
    finds.check('the icon goes', await p.gone('dock', 'icon campaign', 8000), names(p))
    await p.keep('switched-off')
    await p.overlay(false)
    game.zone(2)
    await sleep(2500)
    finds.check('it stays away in the next zone', !p.place('dock', 'icon campaign'), names(p))
    await page(p, PAGE)
    finds.check('its switch goes on', await turn(p, toggle, true))
    await p.overlay(false)
    if (!finds.check('the icon is back', await p.at('dock', 'icon campaign', 12000), names(p))) return
    await mustRest(p, 'campaign')
    finds.check('its card has the zone you went to meanwhile', await zoneIs(p, game.name(2)), spoken(p, card(p, 'campaign')).join(' | '))
    await p.keep('back-on')
    await away(p)
    game.zone(1)
    await mustRest(p, 'campaign')
    finds.check('and it follows you on', await zoneIs(p, game.name(1)), spoken(p, card(p, 'campaign')).join(' | '))
    await away(p)
  })
]
const added = [
  mine('campaign-added', 150, "A player who never had Campaign adds it on its page of the Settings: its icon comes, in the zone you're in already, opens no window over the game, and is there after a restart.", '', async (p, finds, game, ctx, s) => {
    if (widget(config(s), GUIDE)) throw new NotReached('Campaign is in the settings already')
    await begin(p, game)
    finds.check('there is no icon yet', !p.place('dock', 'icon campaign'), names(p))
    await page(p, PAGE)
    await p.keep('settings')
    await button(p, 'Add Campaign')
    finds.check('it is in the settings', await p.wait(() => !!widget(config(s), GUIDE), 8000, 200), show(config(s)?.widgets.map(w => w.wmType)))
    await sleep(1000)
    await p.keep('settings-added')
    await p.overlay(false)
    if (!finds.check('its icon comes', await p.at('dock', 'icon campaign', 12000), names(p))) return
    finds.check('the game stays in front', await p.front())
    await mustRest(p, 'campaign')
    finds.check("with the zone you're in", await zoneIs(p, game.name(1)), spoken(p, card(p, 'campaign')).join(' | '))
    await p.keep('card')
    await away(p)
    const after = await ctx.again()
    finds.check('it is there after a restart', await after.at('dock', 'icon campaign', 15000), names(after))
  })
]
const lost = [
  mine('campaign-wrong-log', 240, "With a wrong path to Client.txt the Toolkit's icon says so, in words for that game, and goes once the file is there.", 'Finding the log by itself with no path set: that needs the real game.', async (p, finds, game, ctx) => {
    const file = ctx.game === 1 ? config(p.session).clientLog : config(p.session).woke.poe2.clientLog
    if (fs.existsSync(file)) throw new NotReached(`${path.basename(file)} is there`)
    // The first look is half a minute after the page came up.
    if (!finds.check("the Toolkit's icon comes", await p.at('dock', 'icon toolkit', 60000), names(p))) return
    await mustRest(p, 'toolkit')
    const told = () => [...p.places('overlay', 'words'), ...p.places('dock', 'words')].filter(a => card(p, 'toolkit') && meet(a[1], card(p, 'toolkit'))).map(a => a[0]).join(' ')
    finds.check('its card says that Client.txt was not found', await p.wait(() => /Client\.txt( not|\s+isn't) found/.test(told()), 3000), told() || names(p))
    finds.check('and where to set it', /Settings › Game & league/.test(told()), told())
    await p.keep('toolkit')
    await away(p)
    fs.mkdirSync(path.dirname(file), { recursive: true })
    fs.writeFileSync(file, fs.readFileSync(path.join(p.session.kept, `Client${ctx.game}.txt`)))
    // Looked at again each minute.
    finds.check('with the file there the icon goes', await p.wait(() => !p.place('dock', 'icon toolkit'), 90000, 200), names(p))
  })
]

// ---- what the app starts with ----

const change = game => c => {
  c.woke.hints = without
  wants(c, GUIDE, { wmTitle: 'Campaign', pins: ['run', 'level'], hotkeyCard: set(KEYS.card), hotkeyNext: set(KEYS.next), hotkeyPrev: set(KEYS.prev) })
  const runs = { history: PAST(game) }
  wants(c, TIMER, { wmTitle: 'Run timer', hotkeyPause: set(KEYS.pause), hotkeySplits: set(KEYS.splits), ...(game === 2 ? { poe2: runs } : runs) })
  if (game === 1) wants(c, LAB, { wmTitle: 'Labyrinth', hotkeyOverlay: set(KEYS.lab), hotkeyExternal: null })
}
const area = (name, parts, more = {}, games = [1, 2]) => ({
  name, page: true, games, start: 60000, parts,
  open: start(ctx => { const { change: own = change, ...o } = typeof more === 'function' ? more(ctx) : more; return { run: 'tools', title: `Woke campaign ${ctx.game}`, saved: true, change: own(ctx.game), ...o } })
})
export default [
  area('campaign-guide', guide, { page: false }),
  area('campaign-timer', timer, { page: false }),
  area('campaign-lab', lab, { page: false }, [1]),
  // The app itself asks poelab, not the tools' page: it needs its own word that it may.
  area('campaign-lab-live', labLive, ctx => ({ page: false, env: ctx.live ? { WOKE_SAVED_REAL: POELAB.join() } : {} }), [1]),
  area('campaign-page', throughPage),
  area('campaign-new', added, { change: () => c => { c.woke.hints = without } }),
  area('campaign-no-log', lost, {
    change: game => c => {
      change(game)(c)
      const at = game === 1 ? c : c.woke.poe2
      at.clientLog = path.join(path.dirname(at.clientLog ?? ''), 'gone', 'Client.txt')
    }
  })
]
