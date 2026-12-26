// The toolbar and its cards while you play, pins, notes and All tools: the steps of
// PLAY-LATER.md. Every place comes from what the app says of itself (`dock where`,
// `overlay where`), none is measured from a picture. How to write one: ../WRITING-PARTS.md.
import fs from 'node:fs'
import path from 'node:path'
import zlib from 'node:zlib'
import { NotReached } from '../runner.mjs'
import { middle, part as played, start as starts } from '../player.mjs'
import { cross } from '../png.mjs'
import { sleep } from '../session.mjs'
import { gameFolder, saved as savedFilter, whole, withFilter } from './loot-filter.mjs'
import { leaveReads, NAME, readerOn } from './net-worth.mjs'
import { searchSays, searchTyped, searchUp } from './ctrl-space.mjs'
import { shutWindow } from './trades-read.mjs'
import { looks } from './settings-page.mjs'

const show = v => JSON.stringify(v)
/** A boss's room, a map and a hideout of each game: `[area, name, level]`. */
const AT = {
  1: { boss: ['MapWorldsShapersRealm', "The Shaper's Realm", 84], map: ['MapWorldsStrand', 'Strand', 83], home: ['HideoutLuxurious', 'Luxurious Hideout', 60], start: ['1_1_1', 'The Twilight Strand', 1], next: ['1_1_2', 'The Coast', 2] },
  2: { boss: ['Abyss_Pinnacle', 'The Well of Souls', 79], map: ['MapHiddenGrotto', 'Hidden Grotto', 79], home: ['HideoutFelled', 'Felled Hideout', 65], start: ['G1_1', 'The Riverbank', 1], next: ['G1_2', 'Clearfell', 2] }
}
const LONG = 'Headhunter Leather Belt of the very long name that no line of the shelf has room for, however wide its letters are drawn on this screen'
let seeds = 1000

// ---- where things are ----

const meet = (a, b) => { const c = cross(a, b); return c[2] > 0 && c[3] > 0 }
const near = (a, b, by = 3) => !!a && !!b && a.every((v, i) => Math.abs(v - b[i]) <= by)
/** Native things, by name or by what a name has to be like, and only those that touch `box`. */
const all = (p, name, box = null, kind = 'areas') => p.places('overlay', kind).filter(a => (name instanceof RegExp ? name.test(a[0]) : a[0] === name) && (!box || meet(a[1], box)))
const at = (p, name, box, kind) => all(p, name, box, kind)[0]?.[1] ?? null
const icons = p => p.places('dock').flatMap(a => (a[0].startsWith('icon ') ? [a[0].slice(5)] : []))
const icon = (p, id) => p.place('dock', `icon ${id}`)
/** The words of a card: the page's cards tell them in `dock where`, the app's own in `overlay where`. */
const words = (p, box) => [...p.places('dock', 'words'), ...p.places('overlay', 'words')].filter(a => meet(a[1], box))
/** The items on the Boss runs card, `[name, place]`, from the top. */
const drops = (p, card) => all(p, /^here-/, card).map(a => [a[0].slice(5), a[1]]).filter(a => a[0][0] !== a[0][0].toLowerCase()).sort((a, b) => a[1][1] - b[1][1])
const names = p => [...new Set(p.places('overlay').map(a => a[0]))].slice(0, 60).join(', ')

async function press (p, name, box, how = 'click') {
  const b = await p.wait(() => at(p, name, box), 3000)
  if (!b) throw new NotReached(`nothing named ${name} is on the screen. What is: ${names(p)}`)
  await p.act(`${how} ${middle(b).map(Math.round).join(' ')}`)
  await sleep(250)
  return b
}
const over = (p, b) => p.act(`move ${middle(b).map(Math.round).join(' ')}`)
async function away (p) {
  await p.act('move 5 5')
  return p.wait(() => !p.places('dock').some(a => /^(card|menu) /.test(a[0])), 3000)
}
async function needIcon (p, id, ms = 10000) {
  if (!await p.wait(() => icon(p, id), ms)) throw new NotReached(`no ${id} icon. Those there: ${icons(p).join(', ') || 'none'}`)
  // The row is in the middle: each icon that comes or goes moves the others.
  let was = null
  for (let i = 0; i < 10; i++) {
    const now = show(icon(p, id))
    if (now === was) break
    was = now
    await sleep(400)
  }
  return icon(p, id)
}
/** Rests on an icon until its card is there. */
async function card (p, id) {
  await over(p, icon(p, id) ?? [0, 0, 0, 0])
  const b = await p.wait(() => p.place('dock', `card ${id}`), 3000)
  await sleep(400)
  return b && p.place('dock', `card ${id}`)
}
/** What could stand over the icons, for the message. */
const inTheWay = async p => `Under the mouse: ${await p.act('under')}. ` + `Open: ${p.tools().join(', ') || 'no tool'}. ` + `Icons: ${icons(p).join(', ')}. On the screen: ${p.places('dock').map(a => a[0]).join(', ')}`
export async function mustCard (p, id) {
  await needIcon(p, id)
  const from = icon(p, id), b = await card(p, id)
  if (b) return b
  // It stays not reached; this only says whether the icon had moved, and whether the mouse coming anew opens it.
  const now = icon(p, id), way = await inTheWay(p)
  await away(p)
  throw new NotReached(`the ${id} card didn't open. The mouse went to the icon at ${show(from)}, after it is at ${show(now)}; ${await card(p, id) ? 'a second try opened it' : "a second try didn't either"}. ${way}`)
}
async function menu (p, id) {
  await needIcon(p, id)
  await p.act(`right ${middle(icon(p, id)).map(Math.round).join(' ')}`)
  const b = await p.wait(() => p.place('dock', `menu ${id}`), 3000)
  if (!b) throw new NotReached(`a right click on the ${id} icon opened no menu. ${await inTheWay(p)}`)
  await sleep(300)
  return p.place('dock', `menu ${id}`)
}
async function dismiss (p, id) {
  await press(p, 'dismiss-0', await menu(p, id))
  return p.wait(() => !icon(p, id), 3000)
}
const checkUp = p => !!at(p, 'filters') && !!at(p, 'name')

// ---- a start ----

const TITLES = { 'woke-trade': 'Trades', 'woke-boss-runs': 'Boss runs', 'woke-campaign': 'Campaign', 'woke-wickerman': 'Wickerman', 'woke-challenges': 'Challenges', 'woke-net-worth': 'Net worth' }
/** A tool a player has had for a while. One marked "uninitialized" opens its window at the start, as a tool just added does, and stands over the icons. */
const widget = (wmType, more = {}) => c => c.widgets.push({ wmId: Math.max(...c.widgets.map(w => w.wmId)) + 1, wmType, wmTitle: TITLES[wmType], wmWants: 'hide', wmZorder: null, wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 30, y: 15 }, ...more })
const having = (...changes) => c => { for (const f of changes) f(c) }

/** The settings, as they are saved now, or null in the middle of a write. */
const config = s => { try { return JSON.parse(fs.readFileSync(path.join(s.kept, 'apt-data/config.json'), 'utf8')) } catch { return null } }
/** What the game's log says: into an area of `AT`, or one given, and a buyer's offer. */
function log (s, ctx) {
  const lines = (...said) => ctx.logged(s.kept, ctx.game, said)
  return {
    enter: where => {
      const [id, name, level] = AT[ctx.game][where] ?? where
      lines(`Generating level ${level} area "${id}" with seed ${++seeds}`, ctx.game === 2 ? `[SCENE] Set Source [${name}]` : `: You have entered ${name}.`)
    },
    offer: (who, item = 'Headhunter Leather Belt') => lines(`@From ${who}: Hi, I would like to buy your ${item} listed for 5 ${ctx.game === 2 ? 'exalted' : 'chaos'} in Standard (stash tab "~price"; position: left 1, top 2)`)
  }
}
/** `run(p, finds, the game's log, ctx, s)`. */
const part = (id, seconds, shows, not, run, more) => played(id, seconds, shows, not, (p, finds, ctx, s) => run(p, finds, log(s, ctx), ctx, s), more)

// ---- the icons over the game ----

const play = [
  part('dock-while-playing', 150, 'Each icon that is there opens its card under the mouse and shuts it after, the game stays in front; Invite on an offer types its line; an icon dismissed for this map is back in the next.', "What the cards say: that is in the pictures. The real game's own reaction to the keys.", async (p, finds, game, ctx, s) => {
    game.enter('boss')
    game.offer('Kaltenhalt')
    for (const id of ['trade', 'boss-runs', 'whats-new']) finds.check(`the ${id} icon comes`, await p.wait(() => icon(p, id), 12000), icons(p).join(', '))
    await sleep(1500)
    await p.got()
    for (const id of icons(p)) {
      if (!finds.check(`${id}: its card opens under the mouse`, await card(p, id), icons(p).join(', '))) continue
      finds.check(`${id}: the game stays in front`, await p.front())
      await p.keep(`card-${id}`)
      finds.check(`${id}: its card shuts after`, await away(p), p.places('dock').map(a => a[0]).join(', '))
    }
    const quiet = await p.got()
    finds.check('the game got no click and no key from that', !quiet, quiet)

    const trade = await mustCard(p, 'trade'), invite = await p.wait(() => p.inside('overlay', trade, 'Invite'), 2000)
    if (finds.check('the offer has Invite', invite, names(p))) {
      await p.click(middle(invite))
      await sleep(1200)
      const got = await p.got()
      finds.check('Invite types its line into the game', /\/invite Kaltenhalt/i.test(got), got)
      finds.check('and the click itself stays with the card', !/\b(click|right)\b/.test(got), got)
    }
    await away(p)

    finds.check('dismissed for this map, the icon goes', await dismiss(p, 'whats-new'), icons(p).join(', '))
    game.enter('map')
    finds.check('and is back in the next area', await p.wait(() => icon(p, 'whats-new'), 8000), icons(p).join(', '))
    const got = await p.got()
    finds.check('the game got neither click', !got && await p.front(), got)
  }),
  part('dock-while-playing/opened-again', 60, "Opened again, the overlay hears the mouse where it stood the last time, and one that is on an icon already: the card opens both times.", '', async (p, finds, game) => {
    game.enter('map')
    await p.overlay(true)
    await mustCard(p, 'whats-new')
    const open = icon(p, 'whats-new')
    await p.overlay(false)
    await away(p)
    await p.overlay(true)
    // To the very pixel it was on: a step beside it first would hide the fault.
    const now = await needIcon(p, 'whats-new')
    if (!near(now, open, 0)) throw new NotReached(`the icon isn't where it was: ${show(open)}, then ${show(now)}`)
    finds.check('the mouse back on the same pixel opens the card', await card(p, 'whats-new'), await inTheWay(p))
    await p.keep('same-pixel')

    await p.overlay(false)
    await away(p)
    // The row moves as the overlay opens: a place that is on the icon before and after.
    const both = cross(await needIcon(p, 'whats-new'), open)
    if (both[2] < 4 || both[3] < 4) throw new NotReached('the icon has no place in common before and after the overlay opens')
    await over(p, both)
    finds.check('while you play its card opens', await p.wait(() => p.place('dock', 'card whats-new'), 3000))
    await p.overlay(true)
    // The card of before goes as it opens: this is the one after.
    await sleep(700)
    finds.check('with the mouse left on it the card is there after the overlay opened', await p.wait(() => p.place('dock', 'card whats-new'), 2500), await inTheWay(p))
    await p.keep('left-on-it')

    // The overlay asks for the mouse again a moment after it opened. A card a real move has opened by then hears none of it.
    await p.overlay(false)
    await away(p)
    await p.overlay(true)
    await over(p, await needIcon(p, 'whats-new'))
    let there = false, blinked = 0
    for (const until = Date.now() + 2500; Date.now() < until; await sleep(20)) {
      const now = !!p.place('dock', 'card whats-new')
      if (there && !now) blinked++
      there = now
    }
    finds.check('a card opened by a move right after the overlay stays open', there && !blinked, there ? `it went ${blinked} times` : await inTheWay(p))
    await p.overlay(false)
    await away(p)
  }, { covers: [] }),
  part('pins', 150, "A pinned card lets a quick click through to the game, takes the mouse after a rest, does its button, moves by its head and keeps one place for maps and one for hideouts, turns see-through and is unpinned.", '', async (p, finds, game, ctx, s) => {
    game.enter('map')
    await press(p, 'pin-card', await menu(p, 'whats-new'))
    const pin = () => p.place('dock', 'pin whats-new')
    if (!finds.check('the card is pinned', await p.wait(pin, 3000), p.places('dock').map(a => a[0]).join(', '))) return
    await away(p)
    await sleep(1200)
    await p.keep('pin-there')
    const first = pin()
    await p.got()
    await p.click([first[0] + first[2] / 2, first[1] + first[3] - 6])
    const through = await p.got()
    finds.check('a click on the way goes to the game', /click/.test(through), through || 'nothing')
    await p.act('move 5 5'); await sleep(600)

    // Rested on, it is a card like any other.
    const rest = async () => { await over(p, at(p, 'pin-head', pin()) ?? pin()); await sleep(1400) }
    await rest()
    await p.keep('pin-rested')
    const seen = () => config(s)?.woke?.seenNews?.length ?? 0, had = seen(), cross = at(p, /^seen-/, pin())
    if (!cross) throw new NotReached(`the pinned What's new has no line to dismiss: ${names(p)}`)
    await p.click(middle(cross))
    finds.check('its button works', await p.wait(() => seen() > had, 6000, 200), `${had} seen, then ${seen()}`)

    await rest()
    const head = at(p, 'pin-head', pin()), from = pin()
    const by = [from[0] > ctx.screen.w / 2 ? -260 : 260, from[1] > ctx.screen.h / 2 ? -160 : 160]
    const [x, y] = [head[0] + 30, head[1] + head[3] / 2].map(Math.round)
    await p.act(`drag ${x} ${y} ${x + by[0]} ${y + by[1]}`)
    await sleep(600)
    const there = pin()
    finds.check('its head moves it', there && Math.abs(there[0] - from[0] - by[0]) < 25 && Math.abs(there[1] - from[1] - by[1]) < 25, `${show(from)} to ${show(there)}, by ${show(by)}`)
    const file = path.join(s.kept, 'pins.json')
    finds.check('the place is saved', await p.wait(() => fs.existsSync(file) && fs.readFileSync(file, 'utf8').includes('whats-new'), 5000, 200))

    await rest()
    const level = () => all(p, /^\d+%$/, pin(), 'words')[0]?.[0] ?? null
    await press(p, 'pin-fade', pin())
    const was = await p.wait(level, 2000)
    await over(p, at(p, 'pin-fade', pin()))
    await p.act('wheel -120')
    finds.check('the wheel on the half-moon makes it more or less see-through', was && await p.wait(() => level() && level() !== was, 2000), `${was}, then ${level()}`)
    await p.keep('pin-faded')
    await press(p, 'pin-fade', pin())
    await p.act('move 5 5')

    // The summary of the map you left comes up in the middle, over a pinned card too: a press there is the summary's. A click takes it away.
    const summary = () => p.place('overlay', 'summary'), left = async () => {
      // After a map of a moment there may be none.
      if (!await p.wait(summary, 3000)) return
      await sleep(600)
      await over(p, summary()); await sleep(700)
      if (summary()) await p.click(middle(summary()))
      if (!await p.wait(() => !summary(), 2000)) throw new NotReached(`the summary doesn't go: ${show(summary())}`)
      await p.act('move 5 5')
    }
    // Towns and hideouts keep a place of their own, once it was put somewhere there. Until then it's the one place.
    await p.got()
    game.enter('home')
    await left()
    await sleep(1000)
    finds.check('in the hideout it stands where it was put in the map', near(pin()?.slice(0, 2), there.slice(0, 2), 4), `${show(there)}, now ${show(pin())}`)
    await rest()
    const grab = at(p, 'pin-head', pin()), [gx, gy] = [grab[0] + 30, grab[1] + grab[3] / 2].map(Math.round), aside = pin()[0] > ctx.screen.w / 2 ? -200 : 200
    await p.act(`drag ${gx} ${gy} ${gx + aside} ${gy}`)
    await sleep(600)
    const homes = pin()
    finds.check('dragged there, it moves', homes && Math.abs(homes[0] - there[0] - aside) < 25, `${show(there)}, then ${show(homes)}`)
    await p.act('move 5 5')
    game.enter('map')
    finds.check('in a map again it stands where the map has it', await p.wait(() => near(pin()?.slice(0, 2), there.slice(0, 2), 4), 6000), `${show(there)}, now ${show(pin())}`)
    game.enter('home')
    finds.check('and in the hideout at its place there', await p.wait(() => near(pin()?.slice(0, 2), homes?.slice(0, 2), 4), 6000), `${show(homes)}, now ${show(pin())}`)
    await left()
    await rest()
    await press(p, 'pin-close', pin())
    finds.check('unpinned it goes', await p.wait(() => !pin(), 3000))
    const got = await p.got()
    finds.check('the game got none of that, and stays in front', !got && await p.front(), got)
  }),
  part('wickerman-icon', 45, 'The Wickerman icon is there in a map whose boss drops a Viscera, and gone in the next.', '', async (p, finds, game, ctx, s) => {
    game.enter(['MapWorldsTropicalIsland', 'Tropical Island', 83])
    finds.check('the icon comes in Tropical Island', await p.wait(() => icon(p, 'wickerman'), 12000), icons(p).join(', '))
    if (icon(p, 'wickerman')) {
      const c = await mustCard(p, 'wickerman'), said = [...all(p, /^here-/, c), ...words(p, c)].map(a => a[0]).join(' ')
      finds.check('its card names the drop', /Primate Foot/.test(said), said)
      await p.keep('wickerman')
      await away(p)
    }
    game.enter(['MapWorldsScriptorium', 'Scriptorium', 83])
    finds.check('it goes in Scriptorium', await p.wait(() => !icon(p, 'wickerman'), 6000), icons(p).join(', '))
  }, { games: [1] }),
  part('small-toolbar-bits', 60, "Up and Down on a pin's half-moon change it by 5; PoE 1: the Challenges card's chip explains itself.", "Hide all during a tree scan: the stand-in shows no tree. A note's Undo by Ctrl + Z is in small-toolbar-bits/undo-and-arrows.", async (p, finds, game, ctx, s) => {
    game.enter('map')
    await p.overlay(true)
    await press(p, 'pin-card', await menu(p, 'whats-new'))
    const pin = () => p.place('dock', 'pin whats-new')
    if (!await p.wait(pin, 3000)) throw new NotReached('the card was not pinned')
    await sleep(500)
    await over(p, at(p, 'pin-head', pin()) ?? pin()); await sleep(900)
    await press(p, 'pin-fade', pin())
    const level = () => parseInt(all(p, /^\d+%$/, pin(), 'words')[0]?.[0] ?? 'NaN'), was = await p.wait(level, 2000)
    const [k, by] = was > 50 ? ['Down', -5] : ['Up', 5]
    await p.key(k)
    finds.check(`${k} changes it by 5`, await p.wait(() => level() === was + by, 1500), `${was}, then ${level()}`)
    await p.key(k === 'Up' ? 'Down' : 'Up')
    finds.check('and the other key back', await p.wait(() => level() === was, 1500), `${level()}`)
    await press(p, 'pin-close', pin())
    finds.check('unpinned it goes', await p.wait(() => !pin(), 3000))
    if (ctx.game === 1) {
      const c = await mustCard(p, 'challenges'), chip = at(p, 'synced', c)
      if (finds.check('the Challenges card says when it was synced', chip, names(p))) {
        await over(p, chip)
        finds.check('and explains that on hover', await p.wait(() => at(p, /^tip Synced from your profile/), 2500), all(p, /^tip /).map(a => a[0]).join(' | '))
        await p.keep('challenges-chip')
      }
    }
  }),
  part('filter-dock-icon', 90, "With the overlay open the Loot filter icon's card takes a level by a click and one more by the wheel, and it's saved.", 'Rebuild is in filter-dock-icon/rebuild. That the icon is there at once after a start in a map is in dock-layout.', async (p, finds, game, ctx, s) => {
    game.enter('map')
    await p.overlay(true)
    const c = await mustCard(p, 'loot-filter')
    const NAME = /^(soft|regular|semi|strict|very|uber)/i
    const level = () => all(p, NAME, p.place('dock', 'card loot-filter') ?? c, 'words')[0]?.[0] ?? null
    const file = path.join(s.kept, 'loot', `poe${ctx.game}`, 'settings.json'), saved = () => { try { return fs.readFileSync(file, 'utf8') } catch { return '' } }
    const was = level(), before = saved()
    const last = at(p, 'level-3', c) && was !== null
    if (!last) throw new NotReached(`the card has no levels: ${names(p)}`)
    await press(p, 'level-3', c)
    const three = await p.wait(() => level() !== was && level(), 5000)
    // Where it was on that level already, nothing changes: then the next one shows it.
    if (!three) await press(p, 'level-4', c)
    finds.check('a click on a level takes it', three || await p.wait(() => level() !== was && level(), 5000), `${was}, then ${level()}`)
    finds.check('and it is saved', await p.wait(() => saved() !== before && saved(), 8000, 200), `${before.length} characters, then ${saved().length}`)
    await p.keep('filter-level')
    const now = level()
    // Saved, the card gets a note more and grows: its levels are looked for once they stand still.
    const second = () => at(p, 'level-2', p.place('dock', 'card loot-filter') ?? c)
    let wheeled = null, since = Date.now()
    await p.wait(() => { const b = second(); if (String(b) !== String(wheeled)) { wheeled = b; since = Date.now() } return Date.now() - since > 800 }, 6000)
    if (!wheeled) throw new NotReached(`the card has no levels after the save: ${names(p)}`)
    await over(p, wheeled)
    await p.act('wheel -120')
    finds.check('the wheel over them steps on', await p.wait(() => level() !== now && level(), 5000), `${now}, then ${level()}`)
    await sleep(1500)
    await p.keep('filter-wheel')
  })
]

// ---- the cards the tools' page draws ----

const cards = [
  part('dock-cards', 150, "The whole Campaign card with Step done and its buttons; a right click on an item's name and Copy; Log a kill opens its form.", "Step done is pressed in campaign-guide. The character switch and the gems are only in the picture.", async (p, finds, game, ctx, s) => {
    game.enter('start'); await sleep(700); game.enter('next')
    await needIcon(p, 'campaign', 15000)
    await p.overlay(true)
    await sleep(500)
    await p.click(middle(icon(p, 'campaign')))
    await sleep(600)
    finds.check('a click holds the Campaign card', await p.wait(() => p.place('dock', 'card campaign'), 3000))
    finds.check('it has Step done', await p.wait(() => at(p, 'on', p.place('dock', 'card campaign') ?? [0, 0, 0, 0]), 3000), names(p))
    await p.keep('campaign-whole')
    await p.key('Escape'); await p.overlay(false)
    await away(p)

    game.enter('boss')
    await needIcon(p, 'boss-runs', 15000)
    await p.overlay(true)
    const c = await mustCard(p, 'boss-runs')
    const row = drops(p, c)[0]
    if (!row) throw new NotReached(`no item's name on the Boss runs card: ${names(p)}`)
    const [x, y] = [row[1][0] + 12, row[1][1] + row[1][3] / 2].map(Math.round)
    await p.act(`right ${x} ${y}`)
    const box = await p.wait(() => at(p, 'item-menu'), 3000)
    if (finds.check(`a right click on ${row[0]} opens its menu`, box)) {
      await sleep(300)
      await p.keep('item-menu')
      await p.key('Escape')
      finds.check('Escape shuts only the menu', await p.wait(() => !at(p, 'item-menu'), 2000) && !await p.front())
      await mustCard(p, 'boss-runs')
      await p.act(`right ${x} ${y}`)
      await p.wait(() => at(p, 'item-menu'), 3000)
      await sleep(300)
      const copy = at(p, 'Copy', at(p, 'item-menu') ?? [0, 0, 0, 0])
      if (finds.check('it has Copy, for the name', copy, names(p))) {
        await p.click(middle(copy))
        // Asked of the clipboard itself. What else is on it is not for a log: its length does.
        let held = ''
        finds.check('the name is on the clipboard', await p.wait(async () => { held = await p.act('clip'); return held === row[0] }, 3000, 150), `${held.length} characters for the ${row[0].length} of ${row[0]}`)
        await away(p)
        await p.overlay(true)
      }
    }
    const m = await menu(p, 'boss-runs'), log = at(p, 'Log a kill', m, 'words')
    if (!finds.check("the icon's menu has Log a kill", log, all(p, /./, m, 'words').map(a => a[0]).join(' | '))) return
    await p.click(middle(log))
    finds.check('it opens the form', await p.wait(() => at(p, 'save-kill', p.place('overlay', 'woke-boss-runs') ?? [0, 0, 0, 0]), 6000), names(p))
    await p.keep('log-a-kill')
  }),
  part('kept-tooltips/toolbar', 90, "An item's tooltip dragged off a card with Alt held stays, and a second one dropped on it stands beside it.", "The word's own card (Alt + click): it's tried, and in the pictures, only where the drop has a word that has one.", async (p, finds, game, ctx, s) => {
    game.enter('boss')
    await needIcon(p, 'boss-runs', 15000)
    await p.overlay(true)
    const kept = () => all(p, /^kept-\d+$/)
    const { w, h } = ctx.screen, to = [Math.round(w * 0.3), Math.round(h * 0.2)]
    // A kept tooltip has a bar to drag it by too: this is the one of the tooltip at the mouse.
    const bar = () => {
      const tip = at(p, 'item-tip')
      return tip && all(p, 'tip-handle', tip).map(a => a[1]).find(b => !kept().some(k => Math.abs(k[1][0] - b[0]) < 3 && Math.abs(k[1][1] - b[1]) < 3))
    }
    const drag = async n => {
      const c = await mustCard(p, 'boss-runs')
      const row = drops(p, c)[n]
      if (!row) throw new NotReached(`the Boss runs card has no item number ${n + 1}: ${names(p)}`)
      await p.act(`move ${Math.round(row[1][0] + 12)} ${Math.round(row[1][1] + row[1][3] / 2)}`)
      const there = await p.wait(() => at(p, 'item-tip'), 4000)
      if (!there) throw new NotReached(`no tooltip on ${row[0]}`)
      await p.act('down Alt')
      await p.act(`move ${Math.round(row[1][0] + 13)} ${Math.round(row[1][1] + row[1][3] / 2)}`)
      const held = await p.wait(bar, 2000)
      finds.check(`Alt keeps the tooltip of ${row[0]}`, held)
      if (!held) { await p.act('up Alt'); return }
      await sleep(400)
      await p.keep(`tooltip-held-${n + 1}`)
      const b = bar() ?? held
      await p.act(`drag ${Math.round(b[0] + b[2] / 2)} ${Math.round(b[1] + b[3] / 2)} ${to[0] + n * 20} ${to[1] + n * 10}`)
      await sleep(400)
      await p.act('up Alt')
      await p.act('move 5 5')
      await sleep(500)
    }
    await drag(0)
    finds.check('dropped, it stays after Alt', await p.wait(() => kept().length === 1, 2500), kept().map(a => show(a)).join(' '))
    await drag(1)
    finds.check('the second stays too', await p.wait(() => kept().length === 2, 2500), kept().map(a => show(a)).join(' '))
    await p.keep('tooltips-kept')
    const [a, b] = kept().map(k => k[1])
    if (a && b) { const c = cross(a, b); finds.check('side by side, not over each other', c[2] * c[3] < 400, `${show(a)} ${show(b)}`) }
    // Escape with the mouse on one closes that one.
    for (let i = 0; i < 4 && kept().length; i++) { await over(p, kept()[0][1]); await p.key('Escape'); await sleep(400) }
    finds.check('Escape on each closes it', !kept().length, kept().map(a => show(a)).join(' '))
  }),
  part('small-toolbar-bits/undo-and-arrows', 90, "Two icons dismissed show two notes; Ctrl + Z brings back the last first, then the other. The grip's menu by its keys opens Settings on Icon row, and Escape shuts only the menu.", '', async (p, finds, game, ctx, s) => {
    game.enter('map'); game.offer('Buyer_one')
    await needIcon(p, 'trade', 12000); await needIcon(p, 'whats-new')
    await p.overlay(true)
    await sleep(400)
    finds.check('the first icon goes', await dismiss(p, 'whats-new'))
    finds.check('the second goes', await dismiss(p, 'trade'))
    const notes = () => all(p, 'button undo').length
    finds.check('both notes stand, each with its Undo', await p.wait(() => notes() === 2, 1000), `${notes()}: ${all(p, /./, null, 'words').map(a => a[0]).slice(0, 8).join(' | ')}`)
    await p.keep('two-notes')
    await p.key('Ctrl+Z')
    finds.check('Ctrl + Z brings the last one back, alone', await p.wait(() => icon(p, 'trade'), 1500) && !icon(p, 'whats-new'), icons(p).join(', '))
    await p.key('Ctrl+Z')
    finds.check('and again the first', await p.wait(() => icon(p, 'whats-new'), 1500), icons(p).join(', '))

    await sleep(400)
    await press(p, 'row-grip', null, 'right')
    finds.check("the grip's menu opens", await p.wait(() => at(p, 'row-settings'), 2000))
    await p.key('Escape')
    finds.check('Escape shuts only it', await p.wait(() => !at(p, 'row-settings'), 1500) && !await p.front())
    await press(p, 'row-grip', null, 'right')
    await p.wait(() => at(p, 'row-settings'), 2000)
    await p.key('Up'); await sleep(200)
    await p.key('Enter')
    finds.check('Up and Enter open Settings', await p.at('overlay', 'settings', 5000), names(p))
    finds.check('on Icon row', await p.wait(() => at(p, 'main') && all(p, 'Icon row', at(p, 'main'), 'words').length > 0, 3000), names(p))
    await p.keep('settings-icon-row')
  })
]

// ---- what a card says of the thing under the mouse ----

const LEAGUE = 'Standard'
/** The Net worth card's chart, over the reads that `leaveReads` put there before the start. */
async function chart (p, finds) {
  await mustCard(p, 'net-worth')
  const spark = () => p.place('overlay', 'card-spark')
  if (!await p.wait(spark, 8000)) throw new NotReached(`the Net worth card has no chart. It has: ${names(p)}`)
  await sleep(500)
  const [x, y, w, h] = spark(), to = share => p.act(`move ${Math.round(x + w * share)} ${Math.round(y + h / 2)}`)
  /** What is said of the read under the mouse. */
  const said = () => [...p.places('dock', 'words'), ...p.places('overlay', 'words')].find(a => a[0].startsWith('reading '))?.[0]
  const point = not => p.wait(() => said() !== not && said(), 3000)
  await to(0.05)
  const first = await point()
  finds.check('the chart names the read under the mouse', !!first, first ?? 'nothing')
  await p.keep('chart-first')
  if (!first) return
  await to(0.95)
  const last = await point(first)
  finds.check('and another one further along', !!last, `${first}, then ${last}`)
  await p.click([x + w * 0.95, y + h / 2])
  const kept = () => p.place('overlay', 'top-0')
  finds.check('a click opens what changed in it', await p.wait(kept, 2000), names(p))
  await p.act('move 5 5')
  await sleep(700)
  finds.check('and it stays when the mouse goes on', kept(), names(p))
  await p.keep('chart-kept')
  await p.key('Escape')
  finds.check('Escape shuts it', await p.wait(() => !kept(), 2000), names(p))
}
const hovers = [
  part('dock-cards/hovers', 100, "Each tile of the Sessions card says what it is under the mouse. PoE 1: the Net worth card's chart names the read under the mouse, and a click opens what changed in it, which stays.", "Reading a stash: nobody is signed in. The reads are files made for the test, and the page is told that they are an account's.", async (p, finds, game, ctx, s) => {
    game.enter('home'); await sleep(700); game.enter('map')
    await needIcon(p, 'session-analytics', 15000)
    await p.overlay(true)
    const c = await mustCard(p, 'session-analytics'), tip = () => all(p, /^(row tooltip|tip )/)[0]?.[0]
    let shown = 0, asked = 0, last = null
    for (const [, b] of words(p, c)) {
      if (asked >= 24) break
      asked++
      await p.act(`move ${middle(b).map(Math.round).join(' ')}`)
      const now = await p.wait(() => tip() !== last && tip(), 700)
      if (now) { last = now; shown++; if (shown === 1) await p.keep('sessions-tile') }
    }
    finds.check('tiles say what they are', shown >= 3, `${shown} of ${asked} places on the card had a tooltip`)
    await p.act('move 5 5')
    finds.check('it goes with the mouse', await p.wait(() => !tip(), 2000))
    if (ctx.game === 1) await chart(p, finds, s)
  })
]

// ---- the toolbar ----

/** The tools a player has on it, top to bottom. */
const rail = p => all(p, /^tool-\d+$/).map(a => a[0])
async function launcher (p) {
  await p.overlay(true)
  if (!at(p, /^box Find a tool/)) await press(p, 'all-tools')
  if (!await p.wait(() => at(p, /^box Find a tool/), 2500)) throw new NotReached(`All tools didn't open: ${names(p)}`)
  await sleep(400)
}
const bar = [
  part('all-tools-search', 60, 'Part of an item\'s name in All tools shows its price as you type; a click opens the search on that item.', 'The prices are the saved ones.', async (p, finds) => {
    await launcher(p)
    await p.act('type divine')
    const row = await p.wait(() => at(p, 'price-0'), 6000)
    await p.keep('all-tools-prices')
    if (!finds.check('the item is there with its price', row, names(p))) return
    await press(p, 'price-0')
    finds.check('the search opens', await p.wait(() => searchUp(p), 5000), names(p))
    finds.check('on that item', await p.wait(() => /divine/i.test(searchTyped(p) ?? ''), 3000), searchTyped(p))
    await sleep(600)
    await p.keep('search-on-item')
  }),
  part('all-tools-search/help', 45, 'A question the search knows is answered in words.', 'It is asked in Ctrl + Space, where today\'s answers are.', async (p, finds) => {
    // From the game: the hotkeys are off while the overlay has the keyboard, in today's app too.
    if (!await p.overlay(false) || !await p.front()) throw new NotReached('the game is not in front')
    p.mark()
    await p.key('Ctrl+Space')
    finds.check('the hotkey arrives', await p.wait(() => p.said('hotkey Ctrl + Space'), 2000))
    if (!await p.wait(() => searchUp(p), 5000)) throw new NotReached(`Ctrl + Space didn't open the search. Open: ${p.tools().join(', ') || 'no tool'}. The game is ${await p.front() ? '' : 'not '}in front`)
    await sleep(400)
    await p.act('type keys')
    finds.check('"keys" is answered with your hotkeys', await p.wait(() => /Shift/.test(searchSays(p)), 5000), searchSays(p).slice(0, 300))
    await p.keep('search-answer')
  }, { games: [1] }),
  part('what-s-new', 300, "Every line's Show me opens something, and Dismiss all empties the icon.", 'That each one lands on its own spot: a picture of each is kept.', async (p, finds, game, ctx, s) => {
    game.enter('home')
    await needIcon(p, 'whats-new')
    const done = new Set(), folds = new Set()
    for (let i = 0; i < 40; i++) {
      await p.overlay(true)
      // Left open at its place by the line before, it would show nothing new for one that goes there too.
      const left = await p.at('overlay', 'loot-filter', 600)
      if (left) {
        await press(p, 'close', left)
        if (!await p.gone('overlay', 'loot-filter')) throw new NotReached("the loot filter's window didn't shut")
        await sleep(400)
        await p.overlay(true)
      }
      const c = await mustCard(p, 'whats-new')
      const next = all(p, /^show-/, c).find(a => !done.has(a[0]))
      if (!next) {
        const fold = all(p, /^fold-/, c).find(a => !folds.has(a[0]))
        if (!fold) break
        folds.add(fold[0])
        // The one that is open already would only be shut.
        const id = fold[0].slice(5), under = all(p, /^seen-/, c).some(a => a[1][1] > fold[1][1] && !all(p, /^fold-/, c).some(f => f[1][1] > fold[1][1] && f[1][1] < a[1][1]))
        if (!under) { await p.click([fold[1][0] + 40, fold[1][1] + fold[1][3] / 2]); await sleep(300) }
        if (!id) break
        continue
      }
      done.add(next[0])
      const old = new Set(p.places('overlay').map(a => a[0]))
      await p.click(middle(next[1]))
      const up = await p.wait(async () => p.tools().length || p.places('overlay').filter(a => !old.has(a[0]) && !/^(tip|seen-|show-|fold-|group-|note-)/.test(a[0])).length > 3, 9000)
      await sleep(700)
      await p.keep(next[0])
      finds.check(`${next[0].slice(5)}: Show me opens something`, up, p.tools().join(', '))
      await p.tidy()
      if (!icon(p, 'whats-new')) break
    }
    if (!done.size) throw new NotReached(`no line has a Show me: ${names(p)}`)
    if (icon(p, 'whats-new') || await p.wait(() => icon(p, 'whats-new'), 1500)) {
      await p.overlay(true)
      await press(p, 'head', await mustCard(p, 'whats-new'))
    }
    finds.check('Dismiss all takes the icon away', await p.wait(() => !icon(p, 'whats-new'), 3000))
    await sleep(3000)
    const again = await ctx.again()
    await sleep(2500)
    // With no icons told at all it would only seem to be away.
    finds.check('it stays away after a restart', await again.wait(() => icons(again).length, 5000) && !icon(again, 'whats-new'), icons(again).join(', ') || 'no icons')
  }),
  part('dock-size-and-theme', 120, "The layout button's size and theme change the toolbar, a tool and Settings, and hold after a restart.", 'How a tool and Settings look: pictures of both, and of the toolbar before, after and after the restart.', async (p, finds, game, ctx, s) => {
    await p.overlay(true)
    await sleep(400)
    const other = ctx.game === 1 ? 'PoE 2' : 'PoE 1', size = q => at(q, 'all-tools')?.[2] ?? 0
    const kept = () => { const l = looks(s); return show([l['woke.uiSize'], l[ctx.game === 2 ? 'woke.uiArt.poe2' : 'woke.uiArt']]) }
    /** The toolbar from its layout button to its grip, with the mouse off it. */
    const bar = async (q, name) => {
      await q.act('move 5 5')
      await sleep(500)
      const a = at(q, 'layout'), b = at(q, 'grip')
      if (!a || !b) throw new NotReached(`no toolbar to look at: ${names(q)}`)
      return { box: [a[0], a[1], a[2], b[1] + b[3] - a[1]].map(Math.round), pic: await q.shot(name) }
    }
    await p.keep('look-before')
    await press(p, 'layout')
    if (!await p.wait(() => at(p, 'Everything bigger'), 2500)) throw new NotReached(`the layout button opened nothing: ${names(p)}`)
    await p.keep('layout-open')
    const was = size(p), look = kept()
    const sizes = all(p, /^(S|M|L|XL|XXL)$/).map(a => a[0])
    const current = config(s)?.widgets.find(w => w.wmType === 'menu')?.railSize?.toUpperCase() ?? 'XL'
    const pick = sizes[sizes.indexOf(current) + 1] ?? sizes.at(-2)
    if (!pick) throw new NotReached(`no sizes to pick from: ${names(p)}`)
    await press(p, pick)
    finds.check(`size ${pick} changes the toolbar`, await p.wait(() => Math.abs(size(p) - was) >= 2, 2500), `${was}, then ${size(p)}`)
    if (!at(p, other)) await press(p, 'layout')
    // Only its look is another: the same picture twice is the measure for what moves by itself.
    const one = await bar(p, 'theme-one'), still = (await bar(p, 'theme-still')).pic.changed(one.pic, one.box).share
    if (!at(p, other)) await press(p, 'layout')
    await press(p, other)
    const themed = (await bar(p, 'theme-other')).pic.changed(one.pic, one.box).share
    finds.check(`the toolbar takes the look of ${other}`, themed > 0.01 && themed > still * 3, `${(themed * 100).toFixed(1)} % of it changed, ${(still * 100).toFixed(1)} % by itself`)
    if (!at(p, other)) await press(p, 'layout')
    // For the tools: the toolbar and its menus have sizes of their own.
    const chip = () => at(p, other)?.[2] ?? 0, own = [size(p), chip()]
    await press(p, 'Everything bigger')
    finds.check('both are saved', await p.wait(() => { const [a, b] = JSON.parse(kept()), [c, d] = JSON.parse(look); return a && b && a !== c && b !== d }, 4000), `${look}, then ${kept()}`)
    finds.check('and Everything bigger leaves the toolbar and its menu as they are', own[1] > 0 && show([size(p), chip()]) === show(own), `${show(own)}, then ${show([size(p), chip()])}`)
    await p.key('Escape')
    await p.keep('look-after')
    for (const [type, name] of [['woke-regex-library', 'regex library'], ['settings', 'settings']]) {
      if (type === 'settings') {
        // It has its own button, so All tools doesn't list it.
        const own = config(s)?.widgets.find(w => w.wmType === type)?.wmId
        await p.overlay(true)
        await sleep(400)
        await press(p, `tool-${own}`)
      } else {
        // All tools has moved with the size: not where p.allTools looks for it.
        await launcher(p)
        await p.act(`type ${name}`)
        await sleep(350)
        await p.key('Enter')
      }
      finds.check(`${name} opens`, await p.at('overlay', type, 8000), names(p))
      await sleep(700)
      await p.keep(`look-after-${type}`)
      if (at(p, type)) await shutWindow(p, type)
      await p.tidy()
    }
    await p.overlay(true)
    await sleep(500)
    const now = [size(p), kept()], before = await bar(p, 'theme-before-restart')
    await sleep(4000)
    const q = await ctx.again()
    await q.overlay(true)
    await sleep(1500)
    const then = [size(q), kept()], moved = (await bar(q, 'theme-restarted')).pic.changed(before.pic, before.box).share
    finds.check('both are the same after a restart', Math.abs(then[0] - now[0]) <= 1 && then[1] === now[1] && moved < Math.max(0.02, still * 3), `${show(now)}, then ${show(then)}; ${(moved * 100).toFixed(1)} % of the toolbar changed`)
    await q.keep('look-restarted')
    // As it was, for the parts after this one.
    await press(q, 'layout')
    await press(q, 'Everything smaller')
    if (!at(q, ctx.game === 1 ? 'PoE 1' : 'PoE 2')) await press(q, 'layout')
    await press(q, ctx.game === 1 ? 'PoE 1' : 'PoE 2')
    if (!at(q, 'Reset toolbar position and size')) await press(q, 'layout')
    await press(q, 'Reset toolbar position and size')
  }),
  part('dock-layout', 150, 'Tools pinned from All tools, one moved along the row, one unpinned, and the whole row dragged: all as left after a restart, in a map, with the Loot filter icon there at once.', '', async (p, finds, game, ctx, s) => {
    const names2 = ['Regex library', 'Craft'], id = {}
    for (const n of names2) {
      await launcher(p)
      const word = await p.wait(() => at(p, n, null, 'words'), 2000)
      const row = word && all(p, /^w\d+$/, word)[0]
      if (!row) throw new NotReached(`${n} isn't in All tools: ${all(p, /./, null, 'words').map(a => a[0]).join(' | ')}`)
      id[n] = `tool-${row[0].slice(1)}`
      if (rail(p).includes(id[n])) continue
      await over(p, row[1]); await sleep(300)
      await press(p, 'pin', row[1])
      finds.check(`${n} is pinned from All tools`, await p.wait(() => rail(p).includes(id[n]), 2500), rail(p).join(', '))
    }
    if (at(p, /^box Find a tool/)) await p.key('Escape')
    await p.overlay(true)
    await sleep(500)
    const [a, b] = names2.map(n => id[n]), y = n => at(p, n)?.[1] ?? -1
    const order = () => y(a) < y(b), was = order(), [top, low] = was ? [a, b] : [b, a]
    const from = at(p, low), to = at(p, top)
    if (!from || !to) throw new NotReached(`both aren't on the toolbar: ${rail(p).join(', ')}`)
    await p.act(`drag ${middle(from).map(Math.round).join(' ')} ${Math.round(middle(to)[0])} ${to[1] + 4}`)
    finds.check('dragged, the lower one goes above the other', await p.wait(() => order() !== was, 2500), rail(p).join(', '))
    await press(p, top, null, 'right')
    await press(p, 'Unpin from the toolbar')
    finds.check('unpinned by its menu, the other goes', await p.wait(() => !rail(p).includes(top), 2500), rail(p).join(', '))
    const grip = at(p, 'grip'), all0 = at(p, 'all-tools')
    await p.act(`drag ${middle(grip).map(Math.round).join(' ')} ${Math.round(middle(grip)[0] + 420)} ${Math.round(middle(grip)[1] - 20)}`)
    await sleep(600)
    const there = at(p, 'all-tools')
    finds.check('the grip moves the toolbar', there && there[0] - all0[0] > 300, `${show(all0)}, then ${show(there)}`)
    await p.keep('toolbar-moved')
    game.enter('map')
    await sleep(4000)
    // Those pinned: a tool that is only open, as the Run timer on its first day, starts shut and so isn't there.
    const pinned = config(s)?.widgets.find(w => w.wmType === 'menu')?.pinned?.map(n => `tool-${n}`) ?? [], left = rail(p).filter(n => pinned.includes(n))
    finds.check('the tools pinned are saved', left.includes(low) && !left.includes(top), left.join(', '))
    const q = await ctx.again()
    await q.overlay(true)
    await sleep(1000)
    finds.check('after a restart it stands there', near(at(q, 'all-tools'), there, 3), `${show(there)}, now ${show(at(q, 'all-tools'))}`)
    finds.check('with the same tools in the same order', left.length && show(rail(q)) === show(left), `${left.join(', ')}; now ${rail(q).join(', ')}`)
    finds.check('the Loot filter icon is there, the area known from before', await q.wait(() => icon(q, 'loot-filter'), 5000), icons(q).join(', '))
    await q.keep('toolbar-restarted')
    if (!await q.front()) {
      await press(q, 'layout')
      await press(q, 'Reset toolbar position and size')
    }
  }),
  part('filter-dock-icon/rebuild', 200, "With the saved filter's prices of another league, and none yet for this one, the Loot filter icon's card says so, and its Rebuild writes the filter for this one.", "Prices of this league would go into the file by themselves. A file changed by hand waits for Save instead: a_file_changed_outside_stays_until_you_save.", async (p, finds, game, ctx, s) => {
    const file = await savedFilter(p, ctx, s), kept = path.join(s.kept, 'loot', `poe${ctx.game}`, 'settings.json')
    const league = () => { try { return JSON.parse(fs.readFileSync(kept, 'utf8')).savedPricesLeague ?? '' } catch { return '' } }
    const now = await p.wait(league, 5000, 200)
    if (!now) throw new NotReached('the first save had no prices of a league')
    // Another league began: poe.ninja has nothing of it yet.
    const q = await ctx.again({
      saved: web => {
        for (const d of ['http', 'native', 'poe2-trade2', 'ninja-history']) fs.cpSync(path.join(ctx.repo, 'testing/fixtures', d), path.join(web, d), { recursive: true })
        for (const f of fs.readdirSync(path.join(web, 'http'))) if (/poe\.ninja/.test(f)) fs.rmSync(path.join(web, 'http', f), { recursive: true })
        fs.rmSync(path.join(web, 'native/overviews.json'), { force: true })
      },
      before: () => fs.writeFileSync(kept, JSON.stringify({ ...JSON.parse(fs.readFileSync(kept, 'utf8')), savedPricesLeague: 'Another league' }))
    })
    const wrote = fs.statSync(file).mtimeMs
    game.enter('map')
    await q.overlay(true)
    await needIcon(q, 'loot-filter', 20000)
    const c = await mustCard(q, 'loot-filter')
    // Said 30 s after the filter was opened, as in today's app: the prices of a start come in by then.
    if (!finds.check('the card has Rebuild', await q.wait(() => at(q, 'rebuild', q.place('dock', 'card loot-filter') ?? c), 45000), names(q))) return
    await q.keep('rebuild')
    await q.filters(gameFolder(s.kept, ctx.game))
    finds.check('nothing is written before it', fs.statSync(file).mtimeMs === wrote && league() === 'Another league', league())
    await press(q, 'rebuild', c)
    finds.check('it writes the filter', await q.wait(() => fs.statSync(file).mtimeMs > wrote && whole(file), 30000, 200))
    finds.check('for this league', await q.wait(() => league() === now, 5000, 200), `${now}, now ${league()}`)
    await mustCard(q, 'loot-filter')
    finds.check('and is no longer offered', await q.wait(() => !at(q, 'rebuild', q.place('dock', 'card loot-filter')), 5000))
  }, { covers: [] }),
  part('dock-layout/typing-and-pasting', 120, 'Letters typed on the open overlay all reach the search; an item copied from the game, one of Path of Building\'s and one as a site writes it are each price checked by Ctrl + V; a note shows at the foot over the check, which stays.', '', async (p, finds, game, ctx, s) => {
    await p.overlay(true)
    await sleep(500)
    await p.act('type head')
    finds.check('the search has all four letters', await p.wait(() => /^head$/i.test(searchTyped(p) ?? ''), 4000), searchTyped(p))
    await p.tidy()

    const dir = path.join(ctx.repo, 'testing/fixtures', ctx.game === 2 ? 'poe2' : 'items')
    const copied = fs.readFileSync(path.join(dir, ctx.game === 2 ? 'RareRingResLife.txt' : 'rare-ring.txt'), 'utf8')
    const texts = zlib.gunzipSync(fs.readFileSync(path.join(ctx.native, `goldens/pasted-poe${ctx.game}.ndjson.gz`))).toString().trim().split('\n').map(l => JSON.parse(l))
    const pob = texts.find(([t, made]) => typeof made === 'string' && /^Rarity: RARE/m.test(t) && /^(Unique ID|Item Level|LevelReq|Implicits):/m.test(t) && !t.includes('--------'))?.[0]
    const site = texts.find(([t, made]) => typeof made === 'string' && /Rarity: RARE/.test(t) && t.includes('\u00a0'))?.[0]
    for (const [from, text] of [['the game', copied], ['Path of Building', pob], ['a site', site]]) {
      if (!text) { finds.unproven(`no item as ${from} writes it is kept for this game`); continue }
      const file = path.join(s.kept, 'paste.txt')
      fs.writeFileSync(file, text)
      await p.act(`item ${file}`)
      await p.overlay(false)
      await p.key('Ctrl+C')
      await sleep(300)
      await p.got()
      await p.overlay(true)
      await sleep(400)
      finds.check(`no check is up before the one of ${from}`, !checkUp(p))
      p.mark()
      await p.key('Ctrl+V')
      finds.check(`an item of ${from} is price checked`, await p.wait(() => checkUp(p), 5000), `${names(p)}; tools ${show(p.tools())}; ${s.log.slice(-5).join(' | ')}`)
      await p.keep(`pasted-${from.replaceAll(' ', '-')}`)
      await p.key('Escape')
      await p.wait(() => !checkUp(p), 2500)
    }
    // The filter's key says something, and works with the game in front: a quick check leaves it there.
    await p.filters(gameFolder(s.kept, ctx.game))
    await p.overlay(false)
    await p.item(ctx.game === 2 ? 'poe2/RareRingResLife.txt' : 'items/rare-ring.txt')
    await p.key('Alt+K')
    if (!await p.wait(() => checkUp(p), 6000)) throw new NotReached(`no quick check: ${names(p)}`)
    finds.check('a quick check leaves the game in front', await p.front())
    const clean = new Set(all(p, /./, null, 'words').map(a => a[0]))
    await p.key('Ctrl+Alt+K')
    const note = await p.wait(() => all(p, /./, null, 'words').find(a => !clean.has(a[0]) && a[1][1] > ctx.screen.h * 0.6), 6000)
    await p.keep('note-over-check')
    finds.check('a note shows at the foot, and the check stays', note && checkUp(p), note?.[0] ?? `no note: ${s.log.slice(-6).join(' | ')}`)
    await p.act('move 5 5')
    await p.wait(() => !checkUp(p), 2500)
    await sleep(3000)
    await p.got()
  }),
  part('cut-off-names-on-the-toolbar', 75, 'A name too long for its line in All tools, and one on the shelf over the game, show whole on hover.', '', async (p, finds, game, ctx, s) => {
    const name = 'my regexes with a name far too long to fit in one column of all tools'
    await launcher(p)
    const word = await p.wait(() => at(p, 'Regex library', null, 'words'), 2000), row = word && all(p, /^w\d+$/, word)[0]
    if (!row) throw new NotReached("Regex library isn't in All tools")
    await p.act(`right ${middle(row[1]).map(Math.round).join(' ')}`)
    await press(p, 'Rename')
    await p.key('Ctrl+A')
    await p.act(`type ${name}`)
    await p.key('Enter')
    await sleep(500)
    await launcher(p)
    const long = await p.wait(() => all(p, new RegExp(`^${name}$`, 'i'), null, 'words')[0], 2500)
    if (finds.check('the tool has the long name', long, all(p, /./, null, 'words').map(a => a[0]).join(' | '))) {
      await over(p, long[1])
      finds.check('it shows whole on hover', await p.wait(() => at(p, new RegExp(`^tip ${name}$`, 'i')), 2500), all(p, /^tip /).map(a => a[0]).join(' | '))
      await p.keep('name-in-all-tools')
    }
    const now = at(p, new RegExp(`^${name}$`, 'i'), null, 'words')
    if (now) {
      await p.act(`right ${middle(now).map(Math.round).join(' ')}`)
      await press(p, 'Rename')
      await p.key('Ctrl+A')
      await p.act('type Regex library')
      await p.key('Enter')
      await sleep(300)
    }
    if (at(p, /^box Find a tool/)) await p.key('Escape')
    await p.overlay(true)
    game.enter('home'); game.offer('Buyer_two', LONG)
    const line = await p.wait(() => all(p, /very long name/, null, 'words')[0], 10000)
    if (!line) throw new NotReached(`no line of the shelf with the offer: ${all(p, /./, null, 'words').map(a => a[0]).join(' | ')}`)
    await over(p, all(p, /very long name/, null, 'words')[0]?.[1] ?? line[1])
    finds.check("the shelf's line shows whole on hover", await p.wait(() => at(p, /^tip .*very long name/), 2500), `${all(p, /^tip /).map(a => a[0]).join(' | ') || 'no tooltip'}. ${await inTheWay(p)}`)
    await p.keep('name-on-shelf')
  })
]
const first = [
  part('first-run-help', 90, "A new player's first opening has the welcome card, whose Try it opens the search; later openings have the names beside the buttons, and then neither.", 'The setup before it: the settings say it is done.', async (p, finds) => {
    const card = () => !!at(p, 'welcome-done'), named = () => !!at(p, /^tip All tools/) && !!at(p, /^tip Settings/)
    await p.overlay(true)
    finds.check('the welcome card is there', await p.wait(card, 3000), names(p))
    await p.keep('welcome')
    if (!card()) return
    await press(p, 'welcome-try')
    finds.check('Try it opens the search', await p.wait(() => searchUp(p), 5000), names(p))
    finds.check('and the card is gone', !card())
    await p.tidy()
    let seen = 0
    for (let i = 0; i < 6; i++) {
      await p.overlay(true)
      const there = await p.wait(named, 900)
      if (there && !seen++) await p.keep('welcome-names')
      finds.check(`opening ${i + 2} has no welcome card`, !card())
      await p.overlay(false)
      await sleep(400)
      if (!there && seen) break
    }
    finds.check('the names were beside the buttons', seen > 0, `${seen} times`)
    await p.overlay(true)
    await sleep(900)
    finds.check('and no longer come', !named(), all(p, /^tip /).map(a => a[0]).join(' | '))
  })
]

// ---- a key another program holds ----

const TAKEN = 'Ctrl + Alt + J', KEYS = 'Ctrl+Alt+J'
/** The Toolkit icon is there, and its card names the key. */
async function warned (p, finds, name) {
  if (!finds.check('the log says which key is taken', await p.wait(() => p.said(`hotkeys taken: ${TAKEN}`), 8000))) return false
  if (!finds.check('the Toolkit icon comes', await p.wait(() => icon(p, 'toolkit'), 8000), icons(p).join(', '))) return false
  const c = await mustCard(p, 'toolkit'), said = all(p, /./, c, 'words').map(a => a[0]).join(' | ')
  finds.check('its card says which key', said.includes(TAKEN), said || 'no words on it')
  await p.keep(name)
  await away(p)
  return true
}
const held = [
  part('taken-key-warning', 90, 'With a key of the settings held by another program at the start, the log and the Toolkit icon say which; started again with the key free, neither does.', '', async (p, finds, game, ctx) => {
    if (!await warned(p, finds, 'key-taken')) return
    await p.give()
    const q = await ctx.again({ takes: [] })
    await sleep(2500)
    const lines = q.session.log.slice(q.session.log.lastIndexOf('## the app is started again'))
    finds.check('the app started again', lines.some(l => l.includes('app: ready')), lines.slice(-3).join(' | '))
    finds.check('its log says nothing of a taken key', !lines.some(l => l.includes('hotkeys taken')), lines.find(l => l.includes('hotkeys taken')))
    finds.check('and there is no Toolkit icon', icons(q).length > 0 && !icon(q, 'toolkit'), icons(q).join(', ') || 'no icons at all')
    await q.keep('key-free')
  }),
  part('taken-key-warning/goes', 90, 'Once the other program lets the key go, the warning goes when the game is left and come back to, without a restart.', 'The game is left by its window closing and opening, not by Alt + Tab.', async (p, finds, game, ctx) => {
    const back = async (meanwhile = () => {}) => {
      if (await p.act('leave') !== 'true') throw new NotReached("the stand-in's window didn't shut")
      await sleep(1500)
      await meanwhile()
      p.mark()
      await p.act(`enter ${title(ctx)}`)
      if (!await p.wait(() => p.said(`game: ${title(ctx)}`), 8000)) throw new NotReached("the app didn't find the stand-in again")
      return p.wait(() => p.front(), 3000)
    }
    // It has it already where this is the area's first part. What was free is taken while we're away: with the game in front the app has it.
    if (!icon(p, 'toolkit')) await back(() => p.take(KEYS))
    if (!await warned(p, finds, 'warned')) return
    await p.give()
    await back()
    finds.check('the icons are there again', await p.wait(() => icons(p).length, 8000))
    finds.check('the warning is gone', await p.wait(() => icons(p).length && !icon(p, 'toolkit'), 5000), icons(p).join(', '))
    finds.check('and no key is taken any more', !p.said('hotkeys taken'))
    await p.keep('warning-gone')
  })
]

// ---- tools that were never opened ----

/** The icons that come without their tool having an entry in the settings, and the tool each opens. */
const NEVER = [['net-worth', 'woke-net-worth'], ['trade', 'woke-trade'], ['boss-runs', 'woke-boss-runs']]
const never = [
  part('never-opened', 120, "A tool that was never opened, and so isn't in the settings yet: a click on its icon while you play opens its window, and so does the line on its card.", 'The icons that only come with something to tell of, such as Market, Mechanics and the scans.', async (p, finds, game, ctx, s) => {
    game.enter('boss')
    game.offer('Kaltenhalt')
    const entry = kind => config(s)?.widgets.find(w => w.wmType === kind)
    for (const [i, [id, kind]] of NEVER.entries()) {
      await needIcon(p, id, 12000)
      finds.check(`${id}: not in the settings yet`, !entry(kind))
      // The first by the line on its card, which the others have too.
      const b = await mustCard(p, id), line = p.inside('overlay', b, 'open')
      finds.check(`${id}: its card has the line that opens it`, line, names(p))
      await p.keep(`never-${id}`)
      if (i === 0 && line) await p.click(middle(line)); else await p.click(middle(await needIcon(p, id)))
      finds.check(`${id}: its window opens`, await p.at('overlay', kind, 6000), names(p))
      await p.keep(`never-${id}-open`)
      if (!await p.front()) await p.key('Escape')
      if (!await p.wait(() => p.front(), 3000)) throw new NotReached("the game didn't come back to the front")
      await away(p)
    }
  }, { covers: [] })
]

// ---- the tool that was picked is the one you see ----

const LOOT = 'loot-filter', LIBRARY = 'woke-regex-library', PICKED = 'woke-trade'
/** The tools' windows on the overlay, the lowest first. */
const lying = p => p.places('overlay').map(a => a[0]).filter(n => [LOOT, LIBRARY, PICKED].includes(n))
/** A place in the middle of that window, on none of the others: neither its bar nor its edge. */
function free (p, name) {
  // The library in its text box, as a line of its list goes to the game with a click.
  const b = p.place('overlay', name), box = b && name === LIBRARY && p.inside('overlay', b, 'filter')
  if (box) return [box[0] + box[2] / 2, box[1] + box[3] / 2].map(Math.round)
  const others = [LOOT, LIBRARY, PICKED].filter(n => n !== name).map(n => p.place('overlay', n)).filter(Boolean)
  for (const down of [0.5, 0.35, 0.65, 0.8]) {
    for (let x = 0.05; b && x < 1; x += 0.05) {
      const at = [b[0] + b[2] * x, b[1] + b[3] * down]
      if (!others.some(o => at[0] > o[0] - 8 && at[0] < o[0] + o[2] + 8 && at[1] > o[1] - 8 && at[1] < o[1] + o[3] + 8)) return at.map(Math.round)
    }
  }
  return null
}
const picked = [
  part('picked-comes-alone', 120, 'With the loot filter and the regex library left open, a click on the Trades icon while you play shows Trades alone; opened with its key the overlay has all three again, and a press in the middle of one brings it over the others.', 'A tool pinned to the screen stays beside the one picked: the unit tests have that.', async (p, finds, game) => {
    game.enter('boss')
    game.offer('Kaltenhalt')
    await p.click(middle(await needIcon(p, 'trade', 12000)))
    if (!finds.check('its window opens', await p.at('overlay', PICKED, 6000), names(p))) return
    await sleep(1500)
    finds.check('alone', show(lying(p)) === show([PICKED]), lying(p).join(', '))
    await p.keep('picked')
    if (!await p.overlay(false)) throw new NotReached("the game didn't come back to the front")
    if (!await p.overlay(true)) throw new NotReached("the overlay doesn't open")
    finds.check('the next time the others are there too', await p.wait(() => lying(p).length === 3, 6000), lying(p).join(', '))
    await sleep(800)
    finds.check('the one picked still lies in front', lying(p).at(-1) === PICKED, lying(p).join(', '))
    await p.keep('all')
    let tried = 0
    for (const name of [LOOT, LIBRARY, PICKED, LOOT]) {
      const at = free(p, name)
      if (!at) continue
      tried++
      await p.act(`move ${at.join(' ')}`)
      await p.act(`click ${at.join(' ')}`)
      finds.check(`${name}: a press in it brings it to the front`, await p.wait(() => lying(p).at(-1) === name, 2000), `at ${at.join(', ')}: ${lying(p).join(', ')}`)
      await p.keep(`pressed-${tried}`)
    }
    if (tried < 2) throw new NotReached(`the windows hide each other: ${show(p.places('overlay').filter(a => lying(p).includes(a[0])))}`)
  }, { covers: [] })
]

// ---- what the app starts with ----

const change = game => having(widget('woke-trade', { ping: false, trackBuying: true }), widget('woke-boss-runs'), widget('woke-campaign', { wmWants: 'show' }), c => { withFilter(c); c.widgets.at(-1).stricterHotkey = 'Ctrl + Alt + K' },
  c => { c.woke.seenNews = [] },
  ...(game === 1 ? [widget('woke-wickerman'), widget('woke-challenges', { dockIcon: true, summaryLeague: 'Standard', lastSynced: Date.now() - 4 * 60000, summary: { done: 3, total: 40, next: [{ n: 4, name: 'Complete these encounters', have: 5, need: 12, done: false }] } })] : []))
const title = ({ game }) => `Woke toolbar ${game}`
/** The made-up game's folder, and a filter this player has set up: before that it has no icon. With a profile, as
    today's app keeps it: without one it's an older player's, whose file has another name. */
function folder (kept, ctx) {
  fs.mkdirSync(gameFolder(kept, ctx.game), { recursive: true })
  const own = path.join(kept, 'loot', `poe${ctx.game}`)
  fs.mkdirSync(own, { recursive: true })
  fs.writeFileSync(path.join(own, 'settings.json'), JSON.stringify({ ownBase: true, profiles: [{ id: 1, name: 'Loot filter' }], activeProfile: 1, neversink: { on: true, level: 1 }, presets: { currency: { on: true }, weights: { on: true } } }))
}
const area = (name, parts, more = () => {}, { before = folder, own = change, ...o } = {}) => ({
  name, page: true, start: 90000, parts,
  open: starts(ctx => ({
    run: 'dock', title: title(ctx), saved: true, change: having(own(ctx.game), more),
    before: kept => before(kept, ctx), ...o
  }))
})

export default [
  area('toolbar-play', play, undefined, { page: false }),
  area('toolbar-cards', cards),
  area('toolbar-hovers', hovers, c => { c.leagueId = LEAGUE; widget('woke-net-worth', { dockIcon: true, hotkey: null })(c) }, {
    // The reader is off in a new player's folder. PoE 2 has no stash value to draw. A login that isn't there would sign the reader out.
    env: { WOKE_SAVED_ACCOUNT: NAME },
    before: (kept, ctx) => { folder(kept, ctx); if (ctx.game === 1) { readerOn(kept); leaveReads(kept, LEAGUE) } }
  }),
  // Alt + K is a quick check, which leaves the game in front.
  area('toolbar', bar, c => Object.assign(c.widgets.find(w => w.wmType === 'price-check'), { hotkey: 'K', hotkeyHold: 'Alt' })),
  // Only what a new player has.
  area('toolbar-first', first, c => { c.woke.welcome = { due: true, labelOpens: 3 } }, { own: () => () => {}, before: () => {} }),
  area('toolbar-never-opened', never, c => { c.widgets = c.widgets.filter(w => !NEVER.some(n => n[1] === w.wmType)) }, { page: false, own: () => () => {}, before: (kept, ctx) => { folder(kept, ctx); readerOn(kept) } }),
  // Left open, the filter's over all else by its number: it comes with the first opening.
  area('toolbar-picked', picked, c => {
    const up = (type, more) => { let w = c.widgets.find(w => w.wmType === type); if (!w) { widget(type)(c); w = c.widgets.at(-1) } Object.assign(w, { wmWants: 'show', wmFlags: [] }, more) }
    up('woke-regex-library', { wmZorder: 2, anchor: { pos: 'tl', x: 2, y: 12 } })
    up('woke-loot-filter', { wmZorder: 9 })
    Object.assign(c.widgets.find(w => w.wmType === 'woke-trade'), { wmZorder: 1, anchor: { pos: 'tl', x: 4, y: 55 } })
  }, { page: false }),
  area('toolbar-key-taken', held, c => { c.woke.hideAllHotkey = TAKEN }, { page: false, takes: [KEYS] })
]
