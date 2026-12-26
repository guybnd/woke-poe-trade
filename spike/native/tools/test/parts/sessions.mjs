// Sessions, drawn by the app itself: its window with what older versions saved, a map and a death as they happen, its
// icon and card, and Farming's old sessions. Every place comes from what the app says of itself. The parts are also
// played on a made-up app, fake/sessions.mjs. How to write one: ../WRITING-PARTS.md.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { cross } from '../png.mjs'
import { sleep } from '../session.mjs'
import { without } from './settings-page.mjs'
import { wants } from './windows.mjs'

const show = v => JSON.stringify(v)
export const SESSIONS = 'woke-session-analytics'
const HOUR = 3_600_000
/** Maps of each game, by their area and name. */
export const MAPS = {
  1: [['MapWorldsStrand', 'Strand', 83], ['MapWorldsCemetery', 'Cemetery', 83]],
  2: [['MapRiverhold', 'Riverhold', 79], ['MapSump', 'Sump', 79]]
}
let seeds = 71000

// ---- where things are ----

const names = p => [...new Set([...p.places('dock'), ...p.places('overlay')].map(a => a[0]))].slice(0, 60).join(', ') || 'nothing'
const meet = (a, b) => { const c = cross(a, b); return c[2] > 0 && c[3] > 0 }
export const within = (p, box, name, kind = 'areas') => (box ? p.places('overlay', kind).filter(a => (name instanceof RegExp ? name.test(a[0]) : a[0] === name) && meet(a[1], box)) : [])
export const win = p => p.place('overlay', SESSIONS)
const card = p => p.place('dock', 'card session-analytics')
const at = b => middle(b).map(Math.round).join(' ')
export const says = (p, box) => within(p, box, /./, 'words').sort((a, b) => a[1][1] - b[1][1] || a[1][0] - b[1][0]).map(a => a[0].trim()).filter(Boolean)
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
/** The window, opened as a player does, on that tab. */
export async function open (p, tab) {
  await p.overlay(true)
  // One that was left open comes a moment after the overlay.
  if (!await p.wait(() => win(p), 700)) {
    await p.allTools()
    await p.act('type sessions')
    await sleep(350)
    await p.key('Enter')
    if (!await p.at('overlay', SESSIONS, 8000)) throw new NotReached(`Sessions didn't open: ${names(p)}`)
    await sleep(700)
  }
  if (tab) await press(p, `tab-${tab}`, () => win(p))
}
export async function shut (p) { await press(p, 'close', () => win(p)); return p.gone('overlay', SESSIONS) }

// ---- Map history, read off the window ----

/** The rows in sight, top to bottom: `day-` and `map-` with when each was. */
function inSight (p) {
  const list = within(p, win(p), 'history')[0]?.[1]
  // One cut off by the list's edge says only half.
  const whole = b => b[1] >= list[1] - 1 && b[1] + b[3] <= list[1] + list[3] + 1
  return list ? within(p, list, /^(day|map)-\d+$/).filter(a => whole(a[1])).sort((a, b) => a[1][1] - b[1][1]) : []
}
/** "Strand 3:50" of a map's row: the app says it so. */
const mapRow = (p, box) => says(p, box).find(w => /\d:\d\d$/.test(w)) ?? 'nothing'
/** Goes down Map history from its top: `look` has the rows in sight, and whether that's its end. True: they moved, look again. */
async function down (p, look) {
  const list = () => within(p, win(p), 'history')[0]?.[1], now = () => show(inSight(p).map(r => [r[0], Math.round(r[1][1])]))
  if (!await p.wait(list, 6000)) throw new NotReached(`no Map history: ${names(p)}`)
  await p.act(`move ${at(list())}`)
  for (let i = 0; i < 12; i++) await p.act('wheel 1200')
  await sleep(400)
  for (let i = 0, was = ''; i < 200; i++) {
    const end = now() === was
    if (await look(inSight(p), end, list())) { was = ''; continue }
    if (end) return
    was = now()
    await p.act('wheel -240'); await sleep(250)
  }
}
/** All of Map history, with every day opened: each map as `mapRow` says it, and each day's own count, newest first. */
export async function history (p) {
  const maps = new Map(), days = new Map()
  await down(p, async (rows, end, list) => {
    for (const [i, [name, b]] of rows.entries()) {
      // One at the list's edge doesn't show yet whether its maps are under it.
      if (!name.startsWith('day-') || days.has(name) || (!end && b[1] + b[3] * 3 > list[1] + list[3])) continue
      days.set(name, +/(\d+) maps?\b/.exec(says(p, b).join(' '))?.[1])
      if (rows[i + 1]?.[0].startsWith('map-')) continue
      await p.act(`click ${at(b)}`); await sleep(400)
      await p.act(`move ${at(list)}`); await sleep(200)
      return true
    }
  })
  await down(p, rows => { for (const [name, b] of rows) if (name.startsWith('map-')) maps.set(name, mapRow(p, b)) })
  const newest = all => [...all].sort((a, b) => +b[0].split('-')[1] - +a[0].split('-')[1]).map(e => e[1])
  return { rows: newest(maps), days: newest(days) }
}
/** A tile of the session on top. */
export const tile = (p, label) => says(p, within(p, win(p), 'night-tiles')[0]?.[1]).find(w => w.startsWith(`${label} `))?.slice(label.length + 1) ?? null
/** "11m · 2 maps" of the session on top. */
export const long = p => says(p, win(p)).find(w => /^\d.* · \d+ maps?$/.test(w)) ?? null

// ---- what it keeps ----

const json = f => { try { return JSON.parse(fs.readFileSync(f, 'utf8')) } catch { return null } }
const two = game => (game === 2 ? '-poe2' : '')
export const files = (kept, game) => ({
  nights: path.join(kept, `woke-docs/session-story${two(game)}/nights.json`), recent: path.join(kept, `woke-docs/session-story${two(game)}/recent-maps.json`), days: path.join(kept, `woke-docs/map-history${two(game)}`),
  deaths: path.join(kept, `woke-death-recap${two(game)}/deaths.json`), old: path.join(kept, `woke-sessions${two(game)}/Standard/old-one.json`)
})
const day = ms => { const d = new Date(ms), f = n => String(n).padStart(2, '0'); return `${d.getFullYear()}-${f(d.getMonth() + 1)}-${f(d.getDate())}` }
/** As an older version left them: a session without its hideout time, its maps, a death in one, and a session of Farming's. */
export function older (kept, game) {
  const f = files(kept, game), from = Date.now() - 30 * HOUR, [a, b] = MAPS[game]
  const map = ([id, name, level], n, deaths) => ({ key: `${id}:${n}`, name, areaLevel: level, enteredAt: from + n * 300_000, leftAt: from + n * 300_000 + 200_000, mapMs: 200_000 + n * 10_000, deaths, npcs: [], char: 'Zed', className: null, charLevel: null, levelsGained: 0 })
  const maps = [map(b, 2, 1), map(a, 1, 0)]
  const put = (file, v) => { fs.mkdirSync(path.dirname(file), { recursive: true }); fs.writeFileSync(file, show(v)) }
  put(f.nights, [{ id: String(from), startedAt: from, endedAt: from + HOUR, maps: [{ name: a[1], level: a[2], enteredAt: maps[1].enteredAt, mapMs: 210_000, deaths: 0 }, { name: b[1], level: b[2], enteredAt: maps[0].enteredAt, mapMs: 220_000, deaths: 1 }], strip: [{ ms: 210_000, map: 0 }, { ms: 90_000, map: null }, { ms: 220_000, map: 1 }], mapMs: 430_000, otherMs: 90_000, deathsAt: [from + 700_000], profitChaos: 300, divine: 150, best: null }])
  put(f.recent, maps)
  put(path.join(f.days, `${day(from)}.json`), maps)
  put(f.deaths, { deaths: [{ id: 'old-death', at: from + 700_000, character: 'Zed', areaId: b[0], key: `${b[0]}:2`, runKey: `${b[0]}:2`, name: b[1], level: b[2], nth: 1, sinceEnterMs: 100_000, returned: false, voice: null }], runs: [] })
  const loot = (name, qty, chaos) => ({ type: 'Currency', name, variant: '', qty, chaos })
  put(f.old, { id: 'old-one', league: 'Standard', strategy: 'Shrines', startedAt: from, endedAt: from + HOUR, durationMs: HOUR, maps: 2, costPerMapChaos: 10, loot: [], extraChaos: 0, divine: 150, runs: [{ name: a[1], at: from, mapMs: 200_000, otherMs: 60_000, loot: [loot('Divine Orb', 2, 150), loot('Chaos Orb', 5, 1)] }, { name: b[1], at: from + 300_000, mapMs: 210_000, otherMs: 60_000, loot: [] }] })
}
const old = (s, game) => json(files(s.kept, game).old)
const kept = (p, f) => p.wait(() => { try { return !!f() } catch { return false } }, 7000, 150)

const mine = (id, seconds, shows, not, run) => part(id, seconds, shows, not, (p, finds, ctx, s) => run(p, finds, ctx.game, s, ctx), { covers: [] })
const parts = [
  mine('sessions-window', 150, "What an older version saved opens: its maps in Map history, the death under its map, its play session, and Farming's old one. Shut by its cross it opens again.", "That the numbers are right: the part \"sessions\" and the tests hold them against today's app.", async (p, finds, game) => {
    const [a, b] = MAPS[game]
    await open(p, 'Map history')
    const seen = await history(p)
    finds.check('the old maps are there with their times', show(seen.rows) === show([`${b[1]} 3:40`, `${a[1]} 3:30`]), show(seen.rows))
    await p.act('move 5 5'); await sleep(300)
    await p.keep('history')
    const row = () => within(p, win(p), /^map-\d+$/).find(r => mapRow(p, r[1]).startsWith(`${b[1]} `))
    if (!row()) throw new NotReached(`no row of ${b[1]}: ${names(p)}`)
    await p.act(`click ${at(row()[1])}`); await sleep(500)
    if (!within(p, win(p), 'fate').length) { await p.act(`click ${at(row()[1])}`); await sleep(500) }
    const fate = () => says(p, within(p, win(p), 'fate')[0]?.[1]).join(' ')
    finds.check('its death is under it', await p.wait(() => /1st death/.test(fate()), 4000), fate() || names(p))
    await p.act('move 5 5'); await sleep(300)
    await p.keep('death')
    await press(p, 'tab-Play sessions', () => win(p))
    finds.check('the old play session is in the list', await p.wait(() => /Session of .*, 2 maps/.test(says(p, within(p, win(p), 'nights')[0]?.[1]).join(' ')), 4000), says(p, win(p)).join(' | '))
    await p.act('move 5 5'); await sleep(300)
    await p.keep('play-sessions')
    await press(p, 'tab-Sessions', () => win(p))
    finds.check("and Farming's old one in its own", await p.wait(() => says(p, within(p, win(p), 'old-sessions')[0]?.[1]).includes('Shrines'), 4000), says(p, win(p)).join(' | '))
    await p.act('move 5 5'); await sleep(300)
    await p.keep('old-sessions')
    finds.check('its cross shuts it', await shut(p), names(p))
    await open(p, 'Map history')
    finds.check('it opens again with the maps', await p.wait(row, 5000), names(p))
    await shut(p)
    await p.overlay(false)
  }),
  mine('map-bar', 150, "In a map a thin bar says which and its time, which counts. While you play, clicks go through it. Out of the map a summary comes up and goes by itself after 8 seconds; clicks beside it reach the game, one on it takes it away and opens nothing. Both are dragged, and stay where they were put, and the bar's cog opens its settings.", 'What a map was worth: no stash is read.', async (p, finds, game, s, ctx) => {
    const [a, b] = MAPS[game], home = game === 1 ? ['HideoutLuxurious', 'Luxurious Hideout', 60] : ['HideoutFelled', 'Felled Hideout', 65]
    const enter = ([id, name, level]) => ctx.logged(s.kept, game, [`Generating level ${level} area "${id}" with seed ${++seeds}`, game === 2 ? `[SCENE] Set Source [${name}]` : `: You have entered ${name}.`])
    const bar = () => p.places('overlay').find(x => /^tool-bar-\d+$/.test(x[0]))?.[1], card = () => p.place('overlay', 'summary')
    const words = box => says(p, box).join(' | '), clock = () => words(bar()).match(/\b\d+:\d\d\b/)?.[0]
    const tool = () => { try { return JSON.parse(fs.readFileSync(path.join(s.kept, 'apt-data/config.json'), 'utf8')).widgets.find(w => w.wmType === SESSIONS) } catch { return null } }
    const near = (one, two) => !!one && !!two && Math.hypot(...middle(one).map((v, i) => v - middle(two)[i])) < 4
    const drag = async (from, by) => { const [x, y] = middle(from).map(Math.round); await p.act(`drag ${x} ${y} ${x + by[0]} ${y + by[1]}`); await sleep(500) }

    enter(a)
    if (!finds.check('the bar comes with the map', await p.wait(bar, 12000), names(p))) return
    finds.check('and says which', await p.wait(() => words(bar()).includes(a[1]), 2000), words(bar()))
    const was = clock()
    finds.check('its time counts', was && await p.wait(() => clock() && clock() !== was, 3000), `${was}, then ${clock()}`)
    await p.act('move 5 5')
    await p.got()
    await p.click(middle(bar()))
    await sleep(300)
    const through = await p.got()
    finds.check('a click on it reaches the game', /click/.test(through) && await p.front(), through)
    await p.keep('bar')

    enter(home)
    if (!finds.check('out of the map its summary comes', await p.wait(card, 4000), names(p))) return
    const came = Date.now()
    finds.check('and the bar goes', await p.wait(() => !bar(), 2000), names(p))
    await sleep(500)
    await p.keep('summary')
    const c = card(), beside = [c[0] - 60, c[1] + c[3] / 2]
    await p.got()
    await p.click(beside)
    await sleep(300)
    const got = await p.got()
    finds.check('a click beside it reaches the game, which stays in front', /click/.test(got) && await p.front(), got)
    await p.wait(() => !card(), 12000)
    const stayed = Date.now() - came
    finds.check('it goes by itself after 8 seconds', !card() && stayed > 6500 && stayed < 10500, `${(stayed / 1000).toFixed(1)} s`)

    enter(b)
    await p.wait(bar, 4000)
    await sleep(1200)
    enter(home)
    if (!await p.wait(card, 4000)) throw new NotReached(`no summary after the second map: ${names(p)}`)
    await sleep(600)
    await p.act(`move ${at(card())}`)
    await sleep(700)
    await p.got()
    await p.act(`click ${at(card())}`)
    finds.check('a click on it takes it away', await p.wait(() => !card(), 2000), names(p))
    await sleep(500)
    const none = await p.got()
    finds.check('the game gets nothing of that click, and no window opens', !/click/.test(none) && !win(p) && await p.front(), none || names(p))

    enter(a)
    if (!await p.wait(bar, 4000)) throw new NotReached(`no bar in the third map: ${names(p)}`)
    await p.overlay(true)
    await sleep(500)
    const from = bar()
    await drag(from, [-240, 160])
    const to = bar()
    finds.check('with the overlay open the bar is dragged', near([from[0] - 240, from[1] + 160, from[2], from[3]], to), `${show(from)}, then ${show(to)}`)
    finds.check('its place is kept', await kept(p, () => tool()?.glancePos?.y > 0), show(tool()?.glancePos))
    await p.keep('bar-dragged')
    await p.overlay(false)
    await sleep(500)
    finds.check('and it stays there while you play', near(bar(), to), `${show(to)}, then ${show(bar())}`)
    enter(home)
    if (!await p.wait(card, 4000)) throw new NotReached(`no summary after the third map: ${names(p)}`)
    await p.overlay(true)
    await sleep(400)
    const old = card(), title = () => p.places('overlay').find(x => x[0] === 'summary-title')?.[1]
    if (!old || !title()) throw new NotReached(`the summary went as the overlay opened: ${names(p)}`)
    await drag(title(), [200, 120])
    finds.check('the summary is dragged too, and is still up', near([old[0] + 200, old[1] + 120, old[2], old[3]], card()), `${show(old)}, then ${show(card())}`)
    finds.check('and its place kept', await kept(p, () => tool()?.chipPos?.x > 0.5), show(tool()?.chipPos))
    await p.keep('summary-dragged')

    enter(a)
    if (!await p.wait(bar, 4000)) throw new NotReached(`no bar with the overlay open: ${names(p)}`)
    await sleep(500)
    await p.tap('overlay', 'bar-cog')
    finds.check("its cog opens Sessions' settings", await p.wait(() => p.places('overlay', 'words').some(w => /Progress bar/.test(w[0])) || p.place('overlay', 'row Progress bar'), 5000), names(p))
    await sleep(500)
    await p.keep('bar-settings')
  }),
  mine('map-bar/summary', 120, "The summary after a map, while you play: its corner makes it wider and taller, also when the mouse runs ahead of it, and the next one is as big. Its cog turns it off, and Undo beside the icon brings it back; the game gets none of those clicks. The cog's Settings opens Sessions' own.", '', async (p, finds, game, s, ctx) => {
    const [a, b] = MAPS[game], home = game === 1 ? ['HideoutLuxurious', 'Luxurious Hideout', 60] : ['HideoutFelled', 'Felled Hideout', 65]
    const enter = ([id, name, level]) => ctx.logged(s.kept, game, [`Generating level ${level} area "${id}" with seed ${++seeds}`, game === 2 ? `[SCENE] Set Source [${name}]` : `: You have entered ${name}.`])
    const card = () => p.place('overlay', 'summary'), saved = () => { try { return JSON.parse(fs.readFileSync(path.join(s.kept, 'apt-data/config.json'), 'utf8')).widgets.find(w => w.wmType === SESSIONS) } catch { return null } }
    // It takes the mouse once that has rested on it.
    const rest = async name => {
      const b = await p.wait(() => p.place('overlay', name), 2500)
      if (!b) throw new NotReached(`no ${name}: ${names(p)}`)
      await p.act(`move ${at(b)}`); await sleep(700)
      return p.place('overlay', name)
    }
    const map = async where => {
      enter(where); await sleep(1500); enter(home)
      if (!await p.wait(card, 6000)) throw new NotReached(`no summary: ${names(p)}`)
      await sleep(600)
    }
    await map(a)
    const was = card(), grip = await rest('summary-grip'), [x, y] = middle(grip).map(Math.round)
    await p.got()
    await p.act(`drag ${x} ${y} ${x + 120} ${y + 90}`)
    await sleep(600)
    const big = card()
    finds.check('its corner makes it wider on both sides, and taller', big && Math.abs(big[2] - was[2] - 240) < 12 && Math.abs(big[3] - was[3] - 90) < 12, `${show(was)}, then ${show(big)}`)
    finds.check('its size is kept', await kept(p, () => saved()?.chipSize?.w > 500), show(saved()?.chipSize))
    await p.keep('summary-big')
    await p.act('move 5 5')
    await map(b)
    finds.check('the next one is as big', big && Math.abs(card()[2] - big[2]) < 3 && card()[3] >= big[3] - 3, `${show(big)}, then ${show(card())}`)

    await p.act(`click ${at(await rest('summary-cog'))}`)
    const off = await p.wait(() => p.place('overlay', 'pop-off'), 2000)
    if (!finds.check('its cog offers to turn it off', off && p.place('overlay', 'pop-settings'), names(p))) return
    await p.keep('summary-cog')
    await p.act(`click ${at(off)}`)
    finds.check('turned off, it goes', await p.wait(() => !card(), 2000), names(p))
    finds.check('and is off', await kept(p, () => saved()?.afterMap === false), show(saved()?.afterMap))
    const undo = await p.wait(() => p.place('overlay', 'button undo'), 2500)
    await p.keep('summary-undo')
    if (finds.check('a note beside the icon has Undo', undo, names(p))) {
      await p.act(`move ${at(undo)}`); await sleep(400)
      await p.act(`click ${at(p.place('overlay', 'button undo') ?? undo)}`)
      finds.check('Undo turns it on again', await kept(p, () => saved()?.afterMap === true), show(saved()?.afterMap))
    }
    const got = await p.got()
    finds.check('the game got none of those clicks, and is in front', !/click/.test(got) && await p.front(), got)

    await p.act('move 5 5')
    await map(a)
    await p.act(`click ${at(await rest('summary-cog'))}`)
    await p.act(`click ${at(await p.wait(() => p.place('overlay', 'pop-settings'), 2000) ?? [0, 0, 0, 0])}`)
    finds.check("Settings opens Sessions' own", await p.wait(() => p.places('overlay', 'words').some(w => /Progress bar/.test(w[0])) || p.place('overlay', 'row Progress bar'), 5000), names(p))
    await p.keep('summary-settings')
  }),
  mine('sessions-record', 200, "With the window never opened, two maps and a death are recorded: on the icon's card as they happen, in the files, in the window after, and still there after a restart. The icon's menu opens the play sessions.", '', async (p, finds, game, s, ctx) => {
    const [a, b] = MAPS[game], icon = () => p.place('dock', 'icon session-analytics')
    const enter = ([id, name, level]) => ctx.logged(s.kept, game, [`Generating level ${level} area "${id}" with seed ${++seeds}`, game === 2 ? `[SCENE] Set Source [${name}]` : `: You have entered ${name}.`])
    const had = json(files(s.kept, game).recent)?.length ?? 0
    // What must be there once each, however often the log is read.
    const once = () => { const f = files(s.kept, game), d = json(f.deaths)?.deaths ?? []; return show({ recent: json(f.recent)?.map(m => m.key), nights: json(f.nights)?.map(n => n.startedAt), days: fs.readdirSync(f.days).sort().map(n => [n, json(path.join(f.days, n))?.map(m => m.key)]), deaths: d.map(x => x.at) }) }
    enter(a)
    if (!finds.check('the icon comes with the first map', await p.wait(icon, 12000), names(p))) return
    await sleep(1500)
    ctx.logged(s.kept, game, [': Zed has been slain.'])
    await sleep(1500)
    enter(b)
    await sleep(1000)
    await p.got()
    await p.act(`move ${at(icon())}`)
    if (!finds.check('its card opens under the mouse', await p.wait(() => card(p), 3000), names(p))) return
    // What a card says is told with the overlay's own.
    const words = () => p.places('overlay', 'words').filter(w => card(p) && meet(w[1], card(p))).map(w => w[0]).join(' | ')
    finds.check('the card has this session, with two maps', await p.wait(() => /This session/.test(words()) && /\b2 maps\b/.test(words()), 5000), words())
    const got = await p.got()
    finds.check('the game stays in front and gets nothing', await p.front() && !got, got)
    await p.keep('card')
    await p.act('move 5 5')
    await p.wait(() => !card(p), 3000)
    finds.check('the death is saved', await kept(p, () => json(files(s.kept, game).deaths).deaths.some(d => d.areaId === a[0] && d.at > Date.now() - 600_000)), show(json(files(s.kept, game).deaths)))
    // The one you are in comes there once the next starts.
    finds.check('and the first map, beside the old ones', await kept(p, () => { const l = json(files(s.kept, game).recent); return l.length === had + 1 && l.some(m => m.name === a[1] && m.deaths === 1 && m.enteredAt > Date.now() - 600_000) }), show(json(files(s.kept, game).recent)))

    await p.overlay(true); await sleep(400)
    await p.act(`right ${at(icon() ?? [0, 0, 0, 0])}`)
    if (!await p.at('dock', 'menu session-analytics')) throw new NotReached(`no menu on its icon: ${names(p)}`)
    await line(p, 'All play sessions')
    finds.check('its menu opens the play sessions', await p.wait(() => within(p, win(p), 'nights').length && says(p, win(p)).some(w => w.startsWith('This session')), 8000), names(p))
    await p.act('move 5 5'); await sleep(300)
    await p.keep('window')
    await shut(p)

    const before = once()
    const q = await ctx.again()
    await open(q, 'Map history')
    const seen = await history(q)
    finds.check('after a restart the maps are there, new and old', seen.rows.length >= had + 1 && seen.rows.some(r => r.startsWith(a[1])), show(seen))
    // Its files are written within a second.
    await sleep(2500)
    finds.check('and no map, day, session or death was counted twice', once() === before, `${before}\n${once()}`)
    await q.act('move 5 5'); await sleep(300)
    await q.keep('after-restart')
    await shut(q)
    await q.overlay(false)
  }),
  mine('sessions-farming', 150, "One of Farming's old sessions opens. A price of your own for a drop is dropped by Escape, kept by Enter and taken back by its menu; a map is left out and counted again by Undo; the session is removed and comes back with Undo. Each is in its file.", '', async (p, finds, game, s) => {
    const drop = () => old(s, game).runs[0].loot[0]
    await open(p, 'Sessions')
    await press(p, 'row-0', () => within(p, win(p), 'old-sessions')[0]?.[1])
    if (!finds.check('it opens with its maps', await p.wait(() => within(p, win(p), 'run-0').length && within(p, win(p), 'loot-0-0').length, 4000), names(p))) return
    await p.act('move 5 5'); await sleep(300)
    await p.keep('open')
    const price = async (words, text) => { await press(p, 'loot-0-0', () => win(p), 'right'); await line(p, words); if (text) await p.act(`type ${text}`) }
    await price('Set my price…', '77')
    await p.key('Escape')
    finds.check('Escape shuts only the box', await p.wait(() => win(p) && !within(p, win(p), 'my-price').length && within(p, win(p), 'run-0').length, 3000), names(p))
    await sleep(1200)
    finds.check('and nothing of it is kept', drop().chaos === 150 && !('read' in drop()), show(drop()))
    await price('Set my price…', '7')
    await p.key('Enter')
    finds.check('Enter keeps it, beside the old one', await kept(p, () => drop().chaos !== 150 && drop().read === 150), show(drop()))
    await p.act('move 5 5'); await sleep(300)
    await p.keep('own-price')
    await price("Back to poe.ninja's price")
    finds.check("the menu goes back to poe.ninja's", await kept(p, () => drop().chaos === 150 && !('read' in drop())), show(drop()))
    const run = () => within(p, win(p), 'run-0')[0]?.[1]
    // Beside its drops, which have a menu of their own.
    await press(p, 'took-0', () => run(), 'right')
    await line(p, 'Leave out')
    finds.check('a map is left out', await kept(p, () => old(s, game).runs[0].excluded === true), show(old(s, game).runs[0]))
    await p.keep('left-out')
    await p.tap('overlay', 'note-undo')
    finds.check('Undo counts it again', await kept(p, () => !old(s, game).runs[0].excluded), show(old(s, game).runs[0]))
    await press(p, 'remove', () => win(p))
    finds.check('Remove takes its file', await kept(p, () => !fs.existsSync(files(s.kept, game).old)), show(old(s, game)))
    await p.tap('overlay', 'note-undo')
    finds.check('Undo brings it back', await kept(p, () => old(s, game).strategy === 'Shrines' && drop().chaos === 150), show(old(s, game)))
    await shut(p)
    await p.overlay(false)
  })
]

const open_ = start(ctx => ({
  run: 'tools', title: `Woke sessions ${ctx.game}`, saved: true, page: false,
  before: kept => older(kept, ctx.game),
  change: c => { c.woke.hints = without; wants(c, SESSIONS, { wmTitle: 'Sessions', range: 'all', ...(ctx.game === 2 ? { poe2: { range: 'all' } } : {}) }) }
}))
// This one counts the session's maps, so it has a start of its own: the maps of the parts before it are in the same session.
const counts = parts.filter(p => p.id === 'sessions-record')
export default [
  { name: 'sessions-window', page: true, start: 60000, open: open_, parts: parts.filter(p => !counts.includes(p)) },
  { name: 'sessions-record', page: true, start: 60000, open: open_, parts: counts }
]
