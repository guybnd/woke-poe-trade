// The windows of the on-screen reads, drawn by the app itself: Essence scan, Expedition Solver with its scan area box,
// Soul cores and Wickerman. That a screen is read right, and how fast, is in reads.mjs. Every place comes from what the
// app says of itself. All parts are also played on a made-up app, fake/scan-results.mjs. How to write one: ../WRITING-PARTS.md.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { SCENES } from '../../reads/scenes.mjs'
import { middle, part, player, start } from '../player.mjs'
import { cross } from '../png.mjs'
import { sleep } from '../session.mjs'
import { picture, truth } from './over.mjs'
import { config, widget, without } from './settings-page.mjs'
import { wants } from './windows.mjs'

const show = v => JSON.stringify(v)
export const ESSENCE = 'woke-essence-scan', SOLVER = 'woke-runeshape-scan', CORES = 'woke-soul-cores', WICKER = 'woke-wickerman'
/** What stands on the pictures played here, as the window names it. */
export const READ = [['essence-real-25', 'Misery · Rage · Scorn'], ['essence-real-20', 'Doubt · Hatred · Greed']]
/** The skill whose imbued gems pay best in this made-up list, and one that doesn't. */
export const GEMS = { Fireball: 5000, Arc: 1 }
const NAMES = { [ESSENCE]: 'essence scan', [SOLVER]: 'expedition solver', [CORES]: 'soul cores', [WICKER]: 'wickerman' }

const names = p => [...new Set([...p.places('dock'), ...p.places('overlay')].map(a => a[0]))].slice(0, 60).join(', ') || 'nothing'
const meet = (a, b) => { const c = cross(a, b); return c[2] > 0 && c[3] > 0 }
const win = (p, type) => p.place('overlay', type)
/** What of that name is in the tool's window now. */
const within = (p, type, name) => { const w = win(p, type); return w ? p.places('overlay').filter(a => (name instanceof RegExp ? name.test(a[0]) : a[0] === name) && meet(a[1], w)) : [] }
const has = (p, type, name, ms = 4000) => p.wait(() => within(p, type, name).length, ms)
const lacks = (p, type, name, ms = 4000) => p.wait(() => win(p, type) && !within(p, type, name).length, ms)
async function press (p, type, name) {
  const b = await p.wait(() => within(p, type, name)[0]?.[1], 3000)
  if (!b) throw new NotReached(`no ${name} in the window: ${names(p)}`)
  await p.click(middle(b))
  await sleep(300)
}
/** The window, opened as a player does. */
async function open (p, type) {
  await p.overlay(true)
  // One that was left open comes a moment after the overlay.
  if (!await p.wait(() => win(p, type), 700)) {
    await p.allTools()
    await p.act(`type ${NAMES[type]}`)
    await sleep(350)
    await p.key('Enter')
  }
  const up = await p.at('overlay', type, 8000)
  await sleep(600)
  return up && win(p, type)
}
async function must (p, type) { if (!await open(p, type)) throw new NotReached(`${NAMES[type]} didn't open: ${names(p)}`) }
/** A picture for a person, with the mouse off it all. */
async function keep (p, name) { await p.act('move 5 5'); await sleep(400); await p.keep(name) }
async function undo (p) { await p.tap('overlay', 'note-undo'); await sleep(300) }
const saved = (p, s, type, f) => p.wait(() => { try { return !!f(widget(config(s), type)) } catch { return false } }, 7000, 150)
const own = (s, type) => widget(config(s), type)
const mine = (id, game, seconds, shows, not, run) => part(id, seconds, shows, not, (p, finds, ctx, s) => run(p, finds, s, ctx), { covers: [], games: [game] })

const essence = mine('scan-results-essence', 1, 120, 'A monolith read by the scan key is in the window with its essences, and its verdict; the next one comes on top, one read again counts once, Clear empties the list and Undo brings it back. The icon has the same on its card.', 'That prices are right: the tests hold them against today\'s app.', async (p, finds, s, ctx) => {
  const row = name => `verdict-${name}`
  const read = async ([png, name]) => {
    await p.overlay(false)
    const told = await p.act(`scene ${picture(ctx, png)}`)
    if (told.startsWith('none')) throw new NotReached(`the picture can't be the game: ${told.slice(6)}`)
    const { x, y } = truth(ctx, png).cursor
    await p.act(`move ${x} ${y}`)
    await sleep(2500)
    return name
  }
  await p.overlay(false)
  await p.got()
  await p.key('Alt+V')
  const first = await read(READ[0])
  finds.check('the scan leaves the game in front, and the key is not the game\'s', await p.front() && !(await p.got()).includes('V'))
  const icon = await p.wait(() => p.place('dock', 'icon essence-scan'), 5000)
  if (finds.check('its icon is there', icon, names(p))) {
    await p.act(`move ${middle(icon).map(Math.round).join(' ')}`)
    const card = await p.wait(() => p.place('dock', 'card essence-scan'), 3000)
    finds.check('its card has the monolith', card && await p.wait(() => p.places('overlay').some(a => a[0] === row(first) && meet(a[1], card)), 3000), names(p))
    await p.keep('card')
  }
  await must(p, ESSENCE)
  finds.check(`${first} is in the window`, await has(p, ESSENCE, row(first)), names(p))
  await keep(p, 'one')
  const second = await read(READ[1])
  await must(p, ESSENCE)
  const at = n => within(p, ESSENCE, row(n))[0]?.[1][1] ?? Infinity
  finds.check(`${second} came on top of it`, await has(p, ESSENCE, row(second)) && at(second) < at(first), `${at(second)} and ${at(first)}`)
  await read(READ[1])
  await must(p, ESSENCE)
  finds.check('read again it is there once', within(p, ESSENCE, /^verdict-/).length === 2, names(p))
  await keep(p, 'two')
  await press(p, ESSENCE, 'clear')
  finds.check('Clear empties the list', await lacks(p, ESSENCE, /^verdict-/), names(p))
  await undo(p)
  finds.check('Undo brings both back', await p.wait(() => within(p, ESSENCE, /^verdict-/).length === 2, 4000), names(p))
  await p.overlay(false)
  await p.key('Alt+V')
})

const solver = mine('scan-results-expedition', 2, 150, 'The runes you carry are in the window; one is left out by a click, the list is cleared and comes back with Undo, each time saved, and after a restart it is the same.', 'Naming a rune: no picture here leaves one unnamed. What Watch marks is in the reads. Whether "watching" looks right: its picture.', async (p, finds, s, ctx) => {
  const list = () => own(s, SOLVER).carried
  await must(p, SOLVER)
  finds.check('the carried runes are there', await has(p, SOLVER, 'rune-power') && within(p, SOLVER, 'rune-moon').length, names(p))
  await keep(p, 'carried')
  await press(p, SOLVER, 'rune-moon')
  finds.check('a click leaves one out', await saved(p, s, SOLVER, w => show(w.carried) === '["power"]') && await lacks(p, SOLVER, 'rune-moon'), show(list()))
  await press(p, SOLVER, 'clear')
  finds.check('Clear is saved', await saved(p, s, SOLVER, w => w.carried.length === 0), show(list()))
  await undo(p)
  finds.check('Undo is too', await saved(p, s, SOLVER, w => show(w.carried) === '["power"]') && await has(p, SOLVER, 'rune-power'), show(list()))
  await press(p, SOLVER, 'watch')
  await keep(p, 'watching')
  await press(p, SOLVER, 'watch')
  const q = await ctx.again()
  await must(q, SOLVER)
  finds.check('after a restart it is as it was', await has(q, SOLVER, 'rune-power') && !within(q, SOLVER, 'rune-moon').length, names(q))
  await q.overlay(false)
})

const bar = mine('runes-bar', 2, 120, 'In a map the runes you carry stand in a bar over the game. A click on one goes to the game, its tooltip comes with the mouse, your key takes it off; in town the bar is away and back in the same map it is there; another map clears the list, with an Undo.', 'Taking a rune from a Remnant: over.mjs. The real game.', async (p, finds, s, ctx) => {
  const at = name => p.place('overlay', name), list = () => own(s, SOLVER).carried, up = () => p.wait(() => at('carried-bar') && at('rune-moon'), 10000)
  const go = (id, level, seed) => ctx.logged(s.kept, 2, [`Generating level ${level} area "${id}" with seed ${seed}`])
  await p.overlay(false)
  finds.check('outside a map there is no bar', !at('carried-bar'), names(p))
  go('MapBloomingField', 80, 71)
  if (!finds.check('in a map it is there', await up(), names(p))) return
  await p.keep('bar')
  await p.got()
  const rune = middle(at('rune-moon')).map(Math.round)
  await p.act(`move ${rune.join(' ')}`)
  await sleep(500)
  await p.keep('tooltip')
  await p.click(rune)
  await sleep(300)
  const got = await p.got()
  finds.check('a click on a rune goes to the game, which stays in front', got.split(' ').includes('click') && await p.front() && show(list()) === '["power","moon"]', got || 'nothing')
  go('G1_town', 1, 1)
  finds.check('in town it is away', await p.wait(() => !at('carried-bar'), 10000), names(p))
  go('MapBloomingField', 80, 71)
  finds.check('back in the same map it is there again', await up(), names(p))
  await p.act('move 5 5')
  await sleep(200)
  await p.act(`move ${rune.join(' ')}`)
  await sleep(300)
  const key = own(s, SOLVER).carryHotkey
  await p.key(key.replaceAll(' ', ''))
  finds.check(`${key} takes off the rune under the mouse`, await saved(p, s, SOLVER, w => show(w.carried) === '["power"]') && await p.wait(() => !at('rune-moon'), 3000), show(list()))
  await p.act('move 5 5')
  go('MapBloomingField', 80, 72)
  finds.check('another map clears the list', await saved(p, s, SOLVER, w => w.carried.length === 0) && await p.wait(() => !at('carried-bar'), 3000), show(list()))
  await p.overlay(true)
  // Its note stands over the icons, not in the tool's window.
  await p.tap('overlay', 'button undo')
  finds.check('and Undo brings it back', await saved(p, s, SOLVER, w => show(w.carried) === '["power"]'), show(list()))
  await p.overlay(false)
})

const area = mine('scan-results-area', 2, 120, 'The chip "Area" brings the box over the game. Dragged and sized it is saved where it was let go, it opens there again, Cancel changes nothing, Automatic takes the place back, and shutting the overlay takes the box away.', 'That the reader looks there: the reads\' own tests.', async (p, finds, s) => {
  const now = () => own(s, SOLVER).area, box = () => p.place('overlay', 'scan-area-box')
  const up = async () => { await must(p, SOLVER); await press(p, SOLVER, 'scan-area'); const b = await p.at('overlay', 'scan-area-box', 4000); await sleep(300); return b && box() }
  const b = await up()
  if (!finds.check('the box comes', b, names(p))) return
  await keep(p, 'box')
  const [x, y] = middle(b).map(Math.round), by = 60
  await p.act(`drag ${x} ${y} ${x + by} ${y + by}`)
  finds.check('dragged, it is there', await p.wait(() => box() && Math.abs(box()[0] - b[0] - by) < 8 && Math.abs(box()[1] - b[1] - by) < 8, 3000), `${show(b)}, then ${show(box())}`)
  const corner = middle(p.place('overlay', 'scan-area-corner') ?? [0, 0, 0, 0]).map(Math.round), was = box()
  await p.act(`drag ${corner.join(' ')} ${corner[0] + by} ${corner[1] + by}`)
  finds.check('by its corner it is bigger', await p.wait(() => box() && Math.abs(box()[2] - was[2] - by) < 8 && Math.abs(box()[0] - was[0]) < 4, 3000), `${show(was)}, then ${show(box())}`)
  const last = box()
  await p.tap('overlay', 'scan-area-save')
  finds.check('Save keeps it', await saved(p, s, SOLVER, w => w.area?.width > 0) && await p.wait(() => !box(), 2000), show(now()))
  const kept = now(), again = await up()
  finds.check('it opens where it was let go', again && last.every((v, i) => Math.abs(v - again[i]) < 4), `${show(last)}, then ${show(again)}`)
  await p.act(`drag ${x + by} ${y + by} ${x} ${y}`)
  await p.tap('overlay', 'scan-area-cancel')
  await sleep(1200)
  finds.check('Cancel changes nothing', !box() && show(now()) === show(kept), show(now()))
  if (!await up()) return
  await p.overlay(false)
  await p.overlay(true)
  await sleep(500)
  finds.check('shutting the overlay takes the box away', !box(), names(p))
  if (!await up()) return
  await p.tap('overlay', 'scan-area-auto')
  finds.check('Automatic takes the place back', await saved(p, s, SOLVER, w => w.area === null), show(now()))
  await p.overlay(false)
})

const cores = mine('soul-cores-window', 1, 120, 'Soul cores ranks the skill gems by poe.ninja\'s prices, best first. A click opens a gem\'s rolls, Pays only leaves those that pay, and the picked core and that switch are saved and there after a restart.', 'That the numbers are right: the tests hold them against today\'s app.', async (p, finds, s, ctx) => {
  await must(p, CORES)
  if (!finds.check('the gems come', await has(p, CORES, 'gem-Fireball', 9000), names(p))) return
  const top = () => within(p, CORES, /^gem-/).sort((a, b) => a[1][1] - b[1][1])[0]?.[0]
  finds.check('the one that pays best is first', top() === 'gem-Fireball', top())
  await keep(p, 'list')
  await press(p, CORES, 'gem-Fireball')
  finds.check('its rolls open', await has(p, CORES, /^support-/) && within(p, CORES, 'bad-rolls').length, names(p))
  await keep(p, 'rolls')
  await press(p, CORES, 'gem-Fireball')
  await press(p, CORES, 'pays-only')
  finds.check('Pays only leaves those that pay', await saved(p, s, CORES, w => w.paysOnly === true) && await p.wait(() => within(p, CORES, /^gem-/).length === 1, 4000), names(p))
  await press(p, CORES, 'core-Finesse')
  finds.check('another core is saved', await saved(p, s, CORES, w => w.core === 'finesse'), show(own(s, CORES).core))
  await keep(p, 'finesse')
  const q = await ctx.again()
  await must(q, CORES)
  finds.check('after a restart both are as they were', own(s, CORES).core === 'finesse' && await q.wait(() => within(q, CORES, /^gem-/).length === 1, 9000), names(q))
  await q.overlay(false)
})

const wicker = mine('wickerman-window', 1, 90, 'Wickerman lists the Viscera with the mod of their version; typing leaves what fits, and a click opens every version with its bosses.', 'Its icon in a map: wickerman-icon.', async (p, finds) => {
  const rows = () => within(p, WICKER, /^viscera-/)
  await must(p, WICKER)
  if (!finds.check('the list is there', await has(p, WICKER, "viscera-Adherent's Crown", 6000) && rows().length > 5, names(p))) return
  await keep(p, 'list')
  await press(p, WICKER, "viscera-Adherent's Crown")
  finds.check('a click opens its versions', await has(p, WICKER, 'act', 3000), names(p))
  await keep(p, 'versions')
  await press(p, WICKER, "viscera-Adherent's Crown")
  await press(p, WICKER, 'box Filter by Viscera, boss, map or effect')
  await p.act('type warden')
  finds.check('typing leaves what fits', await p.wait(() => rows().length && rows().every(r => /Warden/.test(r[0])), 4000), rows().map(r => r[0]).join(', '))
  await keep(p, 'typed')
  await p.key('Ctrl+A'); await p.key('Delete')
  finds.check('without it all are back', await p.wait(() => rows().length > 5, 4000), String(rows().length))
  await p.overlay(false)
})

// ---- a scan just switched on, with no page of today's running ----

/** Each game's scan: its tool, its module, the key it comes with, and a picture that key reads. */
export const SCANS = { 1: { type: ESSENCE, module: 'essence-scan', key: 'Alt+V', topic: 'essence-scan', prop: 'hotkey' }, 2: { type: SOLVER, module: 'runeshape-scan', key: 'Alt+Q', topic: 'runeshape-scan', prop: 'scanHotkey' } }
/** The game shows something to read, with the mouse where it's read. */
async function showScan (p, ctx) {
  const [, png, mouse] = ctx.game === 1 ? ['', READ[0][0]] : SCENES.poe2.find(s => s[0] === 'combos-1080p')
  const told = await p.act(`scene ${picture(ctx, png)}`)
  if (told.startsWith('none')) throw new NotReached(`the picture can't be the game: ${told.slice(6)}`)
  const { x, y } = mouse ? {} : truth(ctx, png).cursor
  await p.act(`move ${mouse ? mouse.replace(',', ' ') : `${x} ${y}`}`)
}
/** Its key pressed once: what the game got of it, and whether the scan read the screen. */
async function pressedOnce (p, ctx, ms) {
  const { key, topic } = SCANS[ctx.game], letter = key.at(-1)
  await p.overlay(false)
  await showScan(p, ctx)
  await p.got()
  p.mark()
  await p.key(key)
  const read = await p.wait(() => p.said(`marks read ${topic} `), ms)
  return { read: !!read, leaked: (await p.got()).includes(letter), front: await p.front() }
}
async function works (p, finds, ctx, s, when) {
  const { type, key, prop } = SCANS[ctx.game], entries = () => config(s).widgets.filter(w => w.wmType === type)
  finds.check(`${when} its entry is saved, once, with its key`, await p.wait(() => { try { return entries().length === 1 && entries()[0][prop] === key.replace('+', ' + ') } catch { return false } }, 7000, 150), show(entries()))
  const r = await pressedOnce(p, ctx, 6000)
  finds.check(`${when} ${key} reads the screen`, r.read, r.leaked ? 'the game got the key' : 'nothing was read')
  finds.check('the key is not the game\'s, which stays in front', !r.leaked && r.front)
}
const NO_PAGE = "Setup's own window is not used: it changes the same settings. That the page adds nothing is certain, since an empty file stands in for it."
const fromStart = part('scan-key-from-the-start', 60, 'With the scan switched on in the settings and never used, as Setup or an import leaves it, and no page of today\'s running, the app gives it its entry and its key reads the screen.', NO_PAGE, async (p, finds, ctx, s) => works(p, finds, ctx, s, 'on from the start,'), { covers: [] })
const switchedOn = part('scan-key-switched-on', 90, 'With no page of today\'s running the key of a scan that is off is the game\'s. Switched on from All tools the scan has its entry and its key reads the screen, and so after a restart.', NO_PAGE, async (p, finds, ctx, s) => {
  const { type, module } = SCANS[ctx.game]
  const before = await pressedOnce(p, ctx, 1500)
  if (!finds.check('while it is off the game gets the key and nothing is read', before.leaked && !before.read, show(before))) return
  await open(p, type)
  finds.check('it is on now', await p.wait(() => { try { return !config(s).woke.off.includes(module) } catch { return false } }, 7000, 150), show(config(s).woke.off))
  await works(p, finds, ctx, s, 'switched on,')
  const q = await ctx.again()
  const r = await pressedOnce(q, ctx, 6000)
  finds.check('after a restart its key still works', r.read && !r.leaked, show(r))
}, { covers: [] })
/** A start without a page: an empty file in its place. `off`: the scan is off. */
const noPage = off => ctx => {
  const blank = path.join(ctx.folder(`${ctx.name}-page`), 'page')
  fs.mkdirSync(blank, { recursive: true })
  fs.writeFileSync(path.join(blank, 'index.html'), '<!doctype html><title>Tools</title>')
  const { type, module } = SCANS[ctx.game]
  return player(ctx, {
    run: 'tools', title: `Woke scan key ${ctx.game}`, page: false, saved: true, env: { WOKE_NATIVE_PAGE: blank },
    change: c => {
      c.woke.hints = without
      c.widgets = c.widgets.filter(w => w.wmType !== type)
      if (off) Object.assign(c.woke, { off: [...c.woke.off, module], essenceScanSeeded: true, runeshapeScanSeeded: true })
    }
  })
}

/** One price page of imbued gems: every roll of these skills at that price. */
function imbued (web) {
  const lines = Object.entries(GEMS).flatMap(([name, chaosValue]) => ['Added Cold Damage', 'Blind', 'Less Duration', 'Chance to Flee', 'Elemental Focus', 'Controlled Destruction', 'Combustion', 'Spell Echo', 'Faster Casting', 'Increased Critical Strikes'].map(s => ({ name, variant: `${s} Support`, chaosValue, listingCount: 40 })))
  const to = path.join(web, 'http/poe.ninja/poe1/api/economy/stash/current/item/overview')
  fs.mkdirSync(to, { recursive: true })
  fs.writeFileSync(path.join(to, 'ImbuedGem.json'), JSON.stringify({ lines }))
}
const results = start(ctx => ({
  run: 'tools', title: `Woke scan results ${ctx.game}`, page: false, saved: ctx.game === 1 ? imbued : true,
  change: c => {
    c.woke.hints = without
    if (ctx.game === 2) return wants(c, SOLVER, { wmTitle: 'Expedition Solver', carried: ['power', 'moon'], glyphs: [], weights: {}, area: null, scanHotkey: 'Alt + Q', hotkey: null, keysQV: true, keysQ1: true, showPrices: true, showRumours: true })
    wants(c, ESSENCE, { wmTitle: 'Essence scan', hotkey: 'Alt + V', onceHotkey: null, flagTypes: ['Misery', 'Envy', 'Dread', 'Scorn'], valueAlertChaos: 50, autoInMaps: false, iconWhenOff: true })
    wants(c, CORES, { wmTitle: 'Soul cores', core: 'instability', paysOnly: false })
    wants(c, WICKER, { wmTitle: 'Wickerman', slot: 'all' })
  }
}))
export default [{
  name: 'scan-results', page: true, start: 60000, open: results, parts: [essence, solver, area, cores, wicker]
}, {
  // A start of its own: the solver's part leaves a rune out of the list that this one begins with.
  name: 'runes-bar', page: true, games: [2], start: 60000, open: results, parts: [bar]
}, { name: 'scan-key-from-the-start', page: true, start: 60000, open: noPage(false), parts: [fromStart] }, { name: 'scan-key-switched-on', page: true, start: 60000, open: noPage(true), parts: [switchedOn] }]
