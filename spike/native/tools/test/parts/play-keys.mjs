// The player's hotkeys over the game: each one does its thing once, the tools' own keys, the keys
// for the hovered item, those of Trades, and the mouse's Back.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { sleep } from '../session.mjs'
import { TIMER, shutOwn, step } from './campaign.mjs'
import { CRAFT } from './craft-windows.mjs'
import { INFO, pageOf } from './item-info.mjs'
import { LIB, mustLibrary } from './library-window.mjs'
import { mustWindow, openOffers, spot, whisper } from './trades-read.mjs'
import { readerOn } from './net-worth.mjs'
import { library, wants } from './windows.mjs'
import { searchUp } from './ctrl-space.mjs'

const O = 'overlay', TRADES = 'woke-trade'
const show = v => JSON.stringify(v)
/** `Ctrl + Alt + J` as `key` wants it. */
const chord = k => k.replaceAll(' ', '')
const RARE = { 1: ['items/rare-ring.txt', 'Two-Stone Ring'], 2: ['poe2/RareRingResLife.txt', 'Gold Ring'] }
const MAP = { 1: 'items/map-rare-t16.txt', 2: 'poe2/RareWaystoneT15Corrupted.txt' }

// ---- what the game got ----

/** Without what was pasted: only the keys. */
const keysOf = got => got.replace(/paste\[.*?\](?= |$)/g, 'paste')
/** How often it was asked for a copy: a word of its own each time (crates/app/examples/press.rs, `game`). */
export const copies = got => keysOf(got).split(' ').filter(k => k === 'Ctrl+C').length
/** One copy, and only after it the one paste. */
export const copyThenPaste = got => copies(got) === 1 && lines(got).length === 1 && keysOf(got).split(' ').indexOf('Ctrl+C') < keysOf(got).split(' ').indexOf('paste')
/** The lines pasted into the game, in order. */
export const lines = got => [...got.matchAll(/paste\[(.*?)\](?= |$)/g)].map(m => m[1])
/** The key itself must not reach the game: it isn't among what it got. */
export const leaked = (got, key) => keysOf(got).split(' ').some(k => k.replace(/^Ctrl\+/, '') === key.split('+').at(-1).trim())

/** Presses a hotkey with the game in front, and says what came of it once it's quiet. */
async function pressed (p, key, ms = 900) {
  if (!await p.overlay(false)) throw new NotReached('the game is not in front')
  await p.got()
  p.mark()
  await p.key(chord(key))
  await p.wait(() => p.said(`hotkey ${key}`), 1500)
  await sleep(ms)
  return { heard: heard(p, key), got: await p.got(), front: await p.front(), held: await p.act('held') }
}
/** How often the app says it heard this key since `mark`. */
export const heard = (p, key) => p.since().filter(l => l === `  app: hotkey ${key}`).length
async function item (p, name) { await p.act('move 900 700'); await p.item(name) }

// ---- every key of the settings ----

/** Keys for a test that no other program is likely to have, and that nothing here has by default. */
// Not those the app itself presses for a copy, a search or a paste: one that got through couldn't be told from it.
// Ctrl + Shift only where one of the first is taken.
const KEYS = ['Ctrl + Alt', 'Ctrl + Shift'].flatMap(held => [...'ABDEGHIJKLMNOPQRSTUWXYZ1234567890'].map(k => `${held} + ${k}`))
/** The keys another program had before the app came, by the app's own word. */
const taken = p => p.session.log.flatMap(l => /app: hotkeys taken: (.*)$/.exec(l)?.[1].split(', ') ?? [])
// What a test must not do, and who proves it.
const LEFT_OUT = {
  hotkeyExternal: "opens the player's own browser", listedHotkey: 'is on the net worth list', stricterHotkey: 'saves the filter: filter-level-keys', looserHotkey: 'saves the filter: filter-level-keys',
  reloadHotkey: 'is only there with another setting on: filter-reload'
}
/** The tools' own keys, of the list the app itself reads. Not those of tools this game hasn't; Net worth comes with the stash reader. */
export function toolKeys (repo, game) {
  const book = JSON.parse(fs.readFileSync(path.join(repo, `spike/native/crates/settings/data/poe${game}.json`), 'utf8'))
  return book.tools.filter(t => t.type === 'woke-net-worth' || !book.removed.includes(t.type)).flatMap(t => (t.keys ?? []).filter(k => (!k.games || k.games.includes(`poe${game}`)) && !LEFT_OUT[k.prop]).map(k => ({ tool: t.type, prop: k.prop, ...k.action, keep: !!k.keep, when: !!k.when })))
}
/** What the map search key pastes. In PoE 1 the page makes it from the mod a new player has marked good, "two Unique Bosses", and writes it over any other. In PoE 2 nothing is marked good at first, so there is no search and no key: `bind` marks one. */
const MAP_TEXT = { 1: '"two"', 2: '"ra co"' }
const WANTED = { 'Monsters deal #% of Damage as Extra Cold': 'good' }
/** Every key a player can set, with one each here: what it's called, the key, and what it does. `not`: keys that are taken; null for a hotkey that then gets none. */
export function every (repo, game, not = []) {
  const free = KEYS.filter(k => !not.includes(k)), next = () => free.shift() ?? null
  const own = [
    { name: 'price check', set: ['price-check', 'hotkeyLocked'], does: 'copy' },
    { name: 'item info', set: [INFO, 'hotkey'], does: 'copy' },
    { name: 'wiki', set: [INFO, 'wikiKey'], does: 'copy' },
    { name: 'poedb', set: [INFO, 'poedbKey'], does: 'copy' },
    { name: 'Craft of Exile', set: [INFO, 'craftOfExileKey'], does: 'copy' },
    { name: 'similar items', set: [INFO, 'stashSearchKey'], does: 'similar' },
    { name: 'bookmarks', set: [INFO, 'bookmarksKey'], does: 'opens' },
    { name: 'a chat command', command: '/hideout', does: 'line' },
    { name: 'a saved search', search: true, does: 'line' },
    { name: 'pin the price check', set: ['price-check', 'wokePinKey'], does: 'nothing' },
    ...(game === 1 ? [{ name: 'the passive tree', set: ['woke-pob-builds', 'treeHotkey'], does: 'nothing' }] : []),
    { name: 'hide all', hide: true, does: 'nothing' }
  ]
  const tools = toolKeys(repo, game).map(k => ({
    name: `${k.tool} ${k.prop}`, set: [k.tool, k.prop],
    does: k.type === 'copy-item' ? 'copy' : k.type === 'stash-search' ? 'line' : k.focusOverlay || k.prop === 'hotkeySplits' ? 'opens' : 'nothing', line: k.type === 'stash-search' ? MAP_TEXT[game] : undefined
  }))
  return [...own, ...tools].map(k => ({ ...k, key: next() }))
}
const SEARCH_TEXT = '"test 1"'
/** Writes them into a new player's settings. */
export function bind (c, keys, game) {
  library(c)
  for (const k of keys) {
    if (k.command) c.commands = k.key ? [{ text: k.command, hotkey: k.key, send: true }] : []
    else if (k.hide) c.woke = { ...c.woke, hideAllHotkey: k.key }
    else if (k.search) {
      const w = c.widgets.find(w => w.wmType === LIB)
      w.enableHotkeys = true
      const one = { id: 1, hotkey: k.key, name: 'Test 1', text: SEARCH_TEXT, category: 'Test', tags: [], notes: '' }
      if (game === 2) w.poe2.entries[0] = one; else w.entries = [one]
    } else wants(c, k.set[0], { [k.set[1]]: k.key })
  }
  const maps = keys.find(k => k.set?.[1] === 'regexHotkey')
  if (maps) wants(c, 'woke-map-mods', game === 2 ? { poe2: { tab: 'waystone', kind: 'waystone', waystone: { ratings: WANTED, highlight: 'good', autoTrim: true, mins: {} }, regexText: { waystone: maps.line, tablet: '' } } } : { regexText: maps.line })
}

/**
 * Another program keeps the keys it has: the app is started again with others in their place, till none is taken.
 * `mine`: the keys now; `write(c, not)` puts others than `not` into the settings. Answers the player to go on with.
 */
async function others (p, ctx, mine, write) {
  const not = []
  for (let go = 0; go < 5; go++) {
    const lost = taken(p).filter(k => mine().includes(k))
    if (!lost.length) break
    not.push(...lost)
    p = await ctx.again({
      before: kept => { const file = path.join(kept, 'apt-data/config.json'), c = JSON.parse(fs.readFileSync(file, 'utf8')); write(c, not); fs.writeFileSync(file, JSON.stringify(c)) }
    })
  }
  return p
}

const hotkeys = [
  part('hotkeys', 420, 'Every hotkey a player can set, pressed once with the game in front: the app hears it once, it copies, types or opens once, the key itself never reaches the game, and none stays held.', `That a tool then shows what it should is in tool-hotkeys and hovered-item-keys. Left out: ${Object.entries(LEFT_OUT).map(([k, why]) => `${k} ${why}`).join('; ')}; the saved trade searches, which open the game's own site.`, async (p, finds, ctx) => {
    let all = every(ctx.repo, ctx.game)
    p = await others(p, ctx, () => all.map(k => k.key), (c, not) => { all = every(ctx.repo, ctx.game, not); bind(c, all, ctx.game) })
    const without = all.filter(k => !k.key || taken(p).includes(k.key))
    const log = p.session.log.filter(l => /is on more than one action|is the game's own/.test(l))
    finds.check('no key is on two actions', !log.length, log.join('; '))
    for (const k of all.filter(k => !without.includes(k))) {
      await item(p, k.set?.[1] === 'hotkey' && k.set[0] === 'woke-map-mods' ? MAP[ctx.game] : RARE[ctx.game][0])
      const { heard, got, front, held } = await pressed(p, k.key, k.does === 'nothing' ? 500 : 1100)
      const want = { copy: copies(got) === 1 && !lines(got).length, similar: copyThenPaste(got), line: !copies(got) && show(lines(got)) === show([k.command ?? k.line ?? SEARCH_TEXT]) && front, opens: !copies(got) && !lines(got).length && !front, nothing: !got && front }[k.does]
      finds.check(`${k.name}: heard once, and it does its one thing`, heard === 1 && want, `heard ${heard} times, the game got "${got}", in front ${front ? 'the game' : 'the overlay'}`)
      finds.check(`${k.name}: the key doesn't reach the game and none stays held`, !leaked(got, k.key) && !held, `the game got "${got}", held: ${held || 'none'}`)
      if (k.hide) await pressed(p, k.key, 300)
      if (p.place(O, INFO)) await shutOwn(p, INFO)
      await p.tidy()
    }
    if (without.length) finds.unproven(`every key tried for them is another program's: ${without.map(k => k.name).join(', ')}`)
  })
]

// ---- the hovered item ----

const ITEM_KEYS = { wikiKey: 'Ctrl + Alt + W', poedbKey: 'Ctrl + Alt + P', craftOfExileKey: 'Ctrl + Alt + X', stashSearchKey: 'Ctrl + Alt + S', bookmarksKey: 'Ctrl + Alt + B' }
const items = part('hovered-item-keys', 150, "The keys for the wiki, poedb and Craft of Exile copy the hovered item once and open that item's page; the bookmarks open without a copy; Similar items pastes one search with its name. The clipboard has the player's own words again after each.", "The sites themselves don't load: only this PC answers. The address is what is checked.", async (p, finds, ctx) => {
  const [file, base] = RARE[ctx.game], words = base.replaceAll(' ', '_')
  await item(p, file)
  const of = { wikiKey: [/^https:\/\/www\.poe2?wiki\.net\/wiki\//, words], poedbKey: [/^https:\/\/poe2?db\.tw\/us\//, words], craftOfExileKey: [new RegExp(`^https://craftofexile\\.com/\\?game=poe${ctx.game}&eimport=`), encodeURIComponent(base)] }
  for (const [prop, [site, name]] of Object.entries(of)) {
    const what = { wikiKey: 'the wiki key', poedbKey: 'the poedb key', craftOfExileKey: 'the Craft of Exile key' }[prop]
    if (!await p.overlay(false) || await p.act('clip MINE') !== 'true') throw new NotReached("the clipboard doesn't take what is put there")
    const { heard, got } = await pressed(p, ITEM_KEYS[prop], 700)
    finds.check(`${what} copies the item once`, heard === 1 && copies(got) === 1 && !lines(got).length, `heard ${heard} times, the game got "${got}"`)
    const ok = await p.wait(() => { const u = pageOf(p); return u && site.test(u) && u.includes(name) }, 6000, 150)
    finds.check(`${what} opens the page of that item`, ok, String(pageOf(p)))
    finds.check(`after ${what} the clipboard is as it was`, await p.act('clip') === 'MINE', `${(await p.act('clip')).length} characters`)
    await p.keep(prop)
    if (p.place(O, INFO)) await shutOwn(p, INFO)
    await p.tidy()
  }
  const mark = await pressed(p, ITEM_KEYS.bookmarksKey, 700)
  finds.check('the bookmarks key opens the bookmarks, and copies nothing', mark.heard === 1 && !mark.got && await p.at(O, INFO, 4000) && await p.at(O, 'tab-Bookmarks'), `the game got "${mark.got}"`)
  if (p.place(O, INFO)) await shutOwn(p, INFO)
  await p.tidy()
  await p.overlay(false)
  await p.act('clip MINE')
  const { heard, got, front } = await pressed(p, ITEM_KEYS.stashSearchKey, 1500)
  finds.check('the Similar items key copies once, then pastes one search with its name', heard === 1 && copyThenPaste(got) && show(lines(got)) === show([`"${base}"`]) && front, `heard ${heard} times, the game got "${got}"`)
  finds.check('after it the clipboard is as it was', await p.act('clip') === 'MINE', `${(await p.act('clip')).length} characters`)
})

// ---- Trades ----

const STEP = 'Ctrl + Alt + T', BUSY = 'Ctrl + Alt + U', SKIP = 'Ctrl + Alt + N'
const trades = part('trade-keys', 150, "The Trades keys: nothing with no offer; then Invite, Trade and Thanks to that buyer, one line a press; Busy, and Next goes on to the other buyer.", 'The game is a stand-in: it takes the lines, nobody is invited.', async (p, finds, ctx, s) => {
  const g = ctx.game, [one, two, three] = ['Key_buyer', 'Key_second', 'Key_third'], offers = p => openOffers(p, [one, two, three]), write = (...said) => ctx.logged(s.kept, g, said)
  if (!await p.overlay(false)) throw new NotReached('the game is not in front')
  const none = []
  for (const k of [STEP, BUSY, SKIP]) { const r = await pressed(p, k); none.push(`${k}: heard ${r.heard}, "${r.got}"`); if (r.heard !== 1 || r.got) none.bad = true }
  finds.check('with no offer open the three keys are heard and type nothing', !none.bad, none.join('; '))
  const comes = async who => { write(whisper(g, who)); if (!await p.wait(async () => who in await offers(p), 5000)) throw new NotReached(`${who}'s whisper made no offer: ${show(await offers(p))}`) }
  const types = async (name, key, line) => {
    const r = await pressed(p, key, 1200)
    finds.check(`${name} types "${line}" once`, r.heard === 1 && show(lines(r.got)) === show([line]) && r.front && !leaked(r.got, key), `heard ${r.heard} times, the game got "${r.got}"`)
  }
  await comes(one)
  finds.check('the whisper brings the Trades icon over the game', await p.at('dock', 'icon trade', 5000), p.places('dock').map(a => a[0]).join(', '))
  await types('the step key, first', STEP, `/invite ${one}`)
  write(`: ${one} has joined the area.`)
  await sleep(700)
  await types('the step key, then', STEP, `/tradewith ${one}`)
  write(': Trade accepted.')
  await p.wait(async () => (await offers(p))[one] === 'thanks', 3000)
  await types('the step key, last', STEP, `@${one} Thanks, have fun!`)
  write(`: ${one} has left the area.`)
  if (!await p.wait(async () => !(one in await offers(p)), 4000)) throw new NotReached(`${one}'s offer stays open: ${show(await offers(p))}`)
  await comes(two)
  await sleep(1100)
  await comes(three)
  const busy = await pressed(p, BUSY, 1200)
  const first = /^@(\S+) /.exec(lines(busy.got)[0] ?? '')?.[1]
  finds.check('Busy types one whisper to the first of the two who wait', busy.heard === 1 && lines(busy.got).length === 1 && first === two, `the game got "${busy.got}"`)
  const skip = await pressed(p, SKIP, 900)
  finds.check('Next types nothing', skip.heard === 1 && !skip.got, `the game got "${skip.got}"`)
  await types('the step key after Next', STEP, `/invite ${three}`)
  await p.keep('two-buyers')
})

// ---- the tools' own keys ----

/** The keys of `tool-hotkeys`. */
const AT = { map: 'Ctrl + Alt + J', craft: 'Ctrl + Alt + C', worth: 'Ctrl + Alt + Y', guide: 'Ctrl + Alt + G', card: 'Ctrl + Alt + K', next: 'Ctrl + Alt + O', prev: 'Ctrl + Alt + I', splits: 'Ctrl + Alt + Z', lab: 'Ctrl + Alt + L', find: 'Ctrl + Space' }
const set = (c, type, more) => Object.assign(wants(c, type, {}), more)
/** The keys the start gives other things than these tools. */
const FIXED = [STEP, BUSY, SKIP, 'Ctrl + Alt + D', 'Ctrl + Alt + E', 'Ctrl + Alt + V']
const give = (c, game, at) => {
  set(c, 'woke-map-mods', { hotkey: at.map })
  set(c, 'woke-craft', { hotkey: at.craft })
  set(c, 'woke-net-worth', { hotkey: at.worth })
  set(c, 'woke-campaign', { hotkeyCard: at.card, hotkeyNext: at.next, hotkeyPrev: at.prev })
  set(c, 'woke-run-timer', { hotkeySplits: at.splits })
  if (game === 1) { set(c, 'woke-challenges', { hotkey: at.guide }); set(c, 'woke-lab', { hotkeyOverlay: at.lab }) }
}
export const ZONES = { 1: [['1_1_1', 'The Twilight Strand', 1], ['1_1_2', 'The Coast', 2]], 2: [['G1_1', 'The Riverbank', 1], ['G1_2', 'Clearfell', 2]] }
export const enter = (game, [id, name, level], seed) => [`Generating level ${level} area "${id}" with seed ${seed}`, game === 2 ? `[SCENE] Set Source [${name}]` : `: You have entered ${name}.`]
const tools = part('tool-hotkeys', 240, "Each tool's own key opens its window from the game, once more after the overlay was left, and with the overlay in front the key is the page's, not the app's. In play, Campaign's key holds its card without the mouse until the same key, and step done and step back move it; the run timer's key opens its window on the splits; PoE 1's Lab key does as Campaign's.", 'That the same key shuts a window: with the overlay in front the hotkeys are off, in today\'s app too, so Escape or the overlay key does that. Pause of the run timer is only heard, in hotkeys. The Lab layout itself comes from a site that is off here.', async (p, finds, ctx, s) => {
  let at = AT
  p = await others(p, ctx, () => Object.values(at), (c, not) => {
    const free = KEYS.filter(k => !not.includes(k) && !Object.values({ ...AT, ...at, ...ITEM_KEYS }).includes(k) && !FIXED.includes(k))
    at = Object.fromEntries(Object.entries(at).map(([name, k]) => [name, not.includes(k) && k !== AT.find ? free.shift() ?? k : k]))
    give(c, ctx.game, at)
  })
  const list = [['Craft', at.craft, ['woke-craft'], RARE[ctx.game][0]], ['Map mods', at.map, ['woke-map-mods', 'woke-map-check'], MAP[ctx.game]], ['Net worth', at.worth, ['woke-net-worth']], ['the search', at.find, ['woke-search']], ...(ctx.game === 1 ? [['Challenges', at.guide, ['woke-challenges']]] : [])]
  const had = taken(p)
  if (had.length) finds.unproven(`another program has ${had.join(', ')}`)
  for (const [name, key, types, copied] of list.filter(l => !had.includes(l[1]))) {
    if (copied) await item(p, copied)
    // Those the app draws itself are places of its own.
    const open = async () => (types.includes('woke-search') ? searchUp(p) && 'woke-search' : types.find(t => p.place(O, t)) ?? p.tools().find(t => types.includes(t)))
    await pressed(p, key, 300)
    const type = await p.wait(open, 8000)
    if (!finds.check(`${name}'s key opens it`, type && !await p.front(), `open: ${show(p.tools())}, in front ${await p.front() ? 'the game' : 'the overlay'}`)) { await p.tidy(); continue }
    await p.keep(name.toLowerCase().replace(/\W+/g, '-'))
    await sleep(700)
    // The search takes its key itself, and shuts.
    if (key !== at.find) {
      p.mark()
      await p.key(chord(key))
      await sleep(500)
      finds.check(`with ${name} in front its key is not the app's`, !heard(p, key) && !!await open(), `heard ${heard(p, key)} times, open: ${show(p.tools())}`)
    }
    await p.key('Escape')
    if (!await p.wait(() => p.front(), 3000) && !await p.overlay(false)) throw new NotReached(`${name} keeps the overlay in front`)
    await sleep(400)
    const once = await pressed(p, key, 300), up = await p.wait(open, 5000)
    finds.check(`back in the game its key opens ${name} again`, once.heard === 1 && up && !await p.front(), `heard ${once.heard} times, open: ${show(p.tools())}`)
    // Craft and Map mods are about the hovered item; the others ask the game for nothing.
    finds.check(`${name}'s key ${copied ? 'copies the item once' : 'copies nothing'}`, copies(once.got) === (copied ? 1 : 0) && !lines(once.got).length, `the game got "${once.got}"`)
    await p.tidy()
  }
  // From here on the game stays in front.
  if (!await p.overlay(false)) throw new NotReached('the game is not in front')
  await p.act('move 900 700')
  const zones = ZONES[ctx.game]
  ctx.logged(s.kept, ctx.game, enter(ctx.game, zones[0], 77001)); await sleep(700)
  ctx.logged(s.kept, ctx.game, enter(ctx.game, zones[1], 77002))
  const held = async (name, key, icon) => {
    const card = () => p.place('dock', `card ${icon}`)
    if (card()) throw new NotReached(`${name}'s card is up already`)
    const r = await pressed(p, key, 300)
    const came = await p.wait(card, 4000)
    if (!finds.check(`${name}'s key holds its card in play, with no mouse on it`, r.heard === 1 && !!came && r.front && !r.got, `heard ${r.heard} times, on the dock: ${p.places('dock').map(a => a[0]).join(', ')}, the game got "${r.got}"`)) return false
    await sleep(3500)
    finds.check(`${name}'s card stays`, !!card() && await p.front())
    await p.keep(`${icon}-held`)
    return async () => {
      await pressed(p, key, 300)
      finds.check(`the same key lets go of ${name}'s card`, await p.wait(() => !card(), 4000))
    }
  }
  if (!await p.at('dock', 'icon campaign', 12000)) throw new NotReached(`no Campaign icon: ${p.places('dock').map(a => a[0]).join(', ')}`)
  const drop = await held('Campaign', at.card, 'campaign')
  if (drop) {
    const was = step(p)
    const on = await pressed(p, at.next, 700), then = step(p)
    finds.check('step done moves the card on by one', was !== null && on.heard === 1 && then === was + 1 && on.front && !on.got, `heard ${on.heard} times, step ${was}, then ${then}, the game got "${on.got}"`)
    const off = await pressed(p, at.prev, 700), now = step(p)
    finds.check('step back moves it back', off.heard === 1 && now === was && off.front && !off.got, `heard ${off.heard} times, step ${then}, then ${now}, the game got "${off.got}"`)
    await drop()
  }
  const r = await pressed(p, at.splits, 700), window = p.place('overlay', TIMER)
  finds.check("the run timer's key opens its window on Splits", r.heard === 1 && !!window && !!p.inside('overlay', window, 'total') && !r.got && !r.front, `heard ${r.heard} times, on the screen: ${[...new Set(p.places('overlay').map(a => a[0]))].slice(0, 40).join(', ')}`)
  if (window) finds.check('and it shuts', await shutOwn(p, TIMER))
  await p.overlay(false)
  if (ctx.game === 1) {
    const go = await held('Lab', at.lab, 'lab')
    if (go) await go()
  }
})

/** Asks the app as a tool's page does. */
const ask = (p, op) => p.js(`new Promise(done => {
  const id = 9000000 + Math.floor(Math.random() * 100000), app = chrome.webview
  const on = e => { if (typeof e.data !== 'string' || !e.data.includes('woke-response')) return; const d = JSON.parse(e.data); if (d.payload?.id === id) { app.removeEventListener('message', on); done(d.payload.data ?? { error: d.payload.error }) } }
  app.addEventListener('message', on)
  app.postMessage(JSON.stringify({ name: 'CLIENT->MAIN::woke-request', payload: { id, op: '${op}', args: null } }))
  setTimeout(() => done(null), 3000)
})`)
const scanning = (id, key, op, name, games) => part(id, 60, `${name}'s key turns it on and off with the game in front all along: no window opens.`, 'That it reads the screen right is in the on-screen reads.', async (p, finds) => {
  const state = () => ask(p, op)
  const before = await state()
  if (!before || before.error || before.running) throw new NotReached(`it should be off at first: ${show(before)}`)
  const opened = () => p.since().filter(l => /app: tools: .* opens/.test(l))
  for (const on of [true, false]) {
    const r = await pressed(p, key, 400), told = opened()
    let now
    const ok = await p.wait(async () => { now = await state(); return now?.running === on }, 4000, 150)
    finds.check(`the ${on ? 'first' : 'second'} press turns it ${on ? 'on' : 'off'}`, ok && r.heard === 1, `heard ${r.heard} times, ${show(now)}`)
    finds.check(`and the game stays in front, with no window opened (${on ? 'on' : 'off'})`, r.front && await p.front() && !told.length && !p.tools().length && !r.got, `the game got "${r.got}", ${told.join('; ')}`)
    // Two presses close together would count as one held key.
    await sleep(800)
  }
}, { games })

// ---- odd keys ----

const ODD = ['CapsLock', 'NumpadAdd', 'NumpadSubtract', 'NumpadMultiply', 'NumpadDivide', 'NumpadDecimal']
const odd = part('tool-hotkeys/odd-keys', 120, "Caps Lock and the number pad's + - * / . as hotkeys: each types its own line once, with Num Lock on and with it off. With it off the pad's . is Delete in Windows, so there it is the game's.", "What Caps Lock's light does with today's app isn't compared: both ask Windows for the key the same way.", async (p, finds) => {
  const taken = p.session.log.filter(l => l.includes('app: hotkeys taken:'))
  if (!finds.check('no other program has one of them', !taken.length, taken.join('; '))) return
  const light = async k => await p.act(`light ${k}`) === 'true'
  if (!await p.overlay(false)) throw new NotReached('the game is not in front')
  const num = await light('NumLock'), caps = await light('CapsLock')
  const lock = async on => { if (await light('NumLock') !== on) { await p.key('NumLock'); await sleep(150) } return await light('NumLock') === on }
  try {
    for (const on of [true, false]) {
      if (!await lock(on)) throw new NotReached(`Num Lock doesn't go ${on ? 'on' : 'off'}`)
      for (const k of ODD) {
        const r = await pressed(p, k, 700), name = `${k} with Num Lock ${on ? 'on' : 'off'}`
        if (k === 'NumpadDecimal' && !on) finds.check(`${name} is Delete: the game's, and no hotkey`, !r.heard && r.got === '.', `heard ${r.heard} times, the game got "${r.got}"`)
        else finds.check(`${name} types its line once`, r.heard === 1 && show(lines(r.got)) === show([`/test ${k}`]) && r.front && !r.held, `heard ${r.heard} times, the game got "${r.got}", held: ${r.held || 'none'}`)
      }
    }
  } finally {
    // Whatever stops this, guard.exe puts both back too.
    if (await light('CapsLock') !== caps) await p.key('CapsLock')
    await lock(num)
    await sleep(200)
  }
  finds.check('the lights are as they were', await light('NumLock') === num && await light('CapsLock') === caps)
})

// ---- the mouse's Back ----

const back = part('mouse-back', 90, "The mouse's Back button over a price check shuts it, over the loot filter's window it goes to the page before, and over Craft, which goes with the overlay, it shuts that. Over the regex library, which stays, it goes back to the game and the library is there the next time. The game gets no Back.", "Of the windows with a second page only the loot filter's is tried: Net worth's runs and Craft's undo need a run or a craft first. Beside everything is in hide-and-back.", async (p, finds, ctx) => {
  const over = async (b, name) => { await p.act(`move ${middle(b).map(Math.round).join(' ')}`); await p.got(); await p.act('back'); await sleep(500); const got = await p.got(); finds.check(`the game gets no Back from ${name}`, !/\bback\b/.test(got), got) }
  await p.overlay(true)
  await item(p, RARE[ctx.game][0])
  if (!await p.overlay(false)) throw new NotReached('the game is not in front')
  p.mark()
  await p.key('Ctrl+Alt+D')
  if (!await p.at(O, 'close', 8000) || !await p.at(O, 'league')) throw new NotReached(`no price check: ${p.places(O).map(a => a[0]).slice(0, 30).join(', ')}`)
  await sleep(700)
  await over(p.place(O, 'league'), 'the price check')
  finds.check('Back shuts the price check', await p.gone(O, 'league'))
  await p.tidy()

  if (!await p.overlay(false)) throw new NotReached('the game is not in front')
  await p.key('Ctrl+Alt+E')
  const editor = await p.at(O, 'loot-filter', 15000), rail = await p.at(O, 'rail', 8000)
  if (!editor || !rail) throw new NotReached("the loot filter's window didn't open")
  if (await p.at(O, 'tour-done', 600)) { await p.tap(O, 'tour-done'); await p.gone(O, 'tour-done') }
  finds.check('a window just opened has no way back', !p.place(O, 'back'))
  const page = async name => { const b = await p.wait(() => p.inside(O, p.place(O, 'rail'), name), 3000); if (!b) throw new NotReached(`no page ${name}`); await p.click(middle(b)); await sleep(500) }
  // A page picked on the rail is a step too, as in today's app.
  await page('Uniques')
  finds.check('after a page of the rail there is a way back', await p.at(O, 'back', 3000))
  await p.keep('filter-page')
  // A jump leaves a trail: the search opens an item's own row on another page.
  await p.tap(O, 'find')
  await p.key('Ctrl+A')
  await p.act('type Orb of Annulment')
  if (!await p.wait(() => p.place(O, 'found') && p.inside(O, p.place(O, 'found'), '0'), 5000)) throw new NotReached('the search finds no Orb of Annulment')
  await p.key('Enter')
  if (!await p.at(O, 'row-Orb of Annulment', 5000)) throw new NotReached('Orb of Annulment has no row there')
  if (finds.check('after a jump there is a way back', await p.at(O, 'back', 3000), p.places(O).map(a => a[0]).slice(0, 40).join(', '))) {
    const names = () => p.places(O).map(a => a[0]).slice(0, 60).join(', ')
    await over(p.place(O, 'loot-filter'), "the filter's window")
    // On Uniques again, with the words that were in the search: none of them is there, and it says so.
    finds.check('Back goes to the page before, and the window stays', await p.gone(O, 'row-Orb of Annulment') && p.place(O, 'loot-filter') && p.place(O, 'back') && !await p.front(), names())
    await p.keep('filter-back')
    await over(p.place(O, 'loot-filter'), "the filter's window, once more")
    finds.check('Back once more goes to the first page, and there the way back ends', await p.gone(O, 'back') && p.place(O, 'loot-filter') && !await p.front(), names())
  }
  await p.tidy()

  const there = () => p.places(O).map(a => a[0]).slice(0, 40).join(', ')
  await mustWindow(p, CRAFT, 'craft')
  await over(await spot(p, CRAFT, 'title'), "Craft's window")
  finds.check('Back shuts Craft under it, and the overlay stays', await p.gone(O, CRAFT) && !await p.front(), there())
  await p.tidy()

  // One that stays with the overlay isn't shut by it: Back is the way to the game, as in today's app.
  await mustLibrary(p)
  await over(await spot(p, LIB, 'title'), "the regex library's window")
  finds.check('Back over the regex library goes to the game', await p.wait(() => p.front(), 3000), there())
  finds.check('and the library is there when the overlay opens again', await p.overlay(true) && await spot(p, LIB, 'close'), there())
  await p.tidy()
})

// ---- another key for the overlay ----

// Each types something else than its name says, or moves in a box, or is one of two with the same sign. The last is the usual one, for what comes after.
// Home is the game's own: it is refused, and says so.
const OVERLAY_KEYS = ['Shift + 1', 'NumpadAdd', 'End', 'Home', 'Shift + Space'], GAMES_OWN = ['Home']
const overlayKey = part('overlay-key-changed', 240, "Set to another key, that key opens the overlay from the game and shuts it, also while you type in the search, and the game gets nothing of it. A key of the game's own is refused: it stays the game's.", 'Changing it in Settings: here it is in the settings at the start.', async (p, finds, ctx) => {
  for (const [i, key] of OVERLAY_KEYS.entries()) {
    if (i) p = await ctx.again({ before: kept => { const file = path.join(kept, 'apt-data/config.json'), c = JSON.parse(fs.readFileSync(file, 'utf8')); c.overlayKey = key; fs.writeFileSync(file, JSON.stringify(c)) } })
    if (!await p.wait(() => p.front(), 8000)) throw new NotReached('the game is not in front')
    if (taken(p).includes(key)) { finds.unproven(`${key} is another program's`); continue }
    const press = async on => { await p.key(chord(key)); return p.wait(async () => await p.front() === !on, 3000) }
    const quiet = async when => { await sleep(300); const got = await p.got(), held = await p.act('held'); finds.check(`${key}: the game gets nothing of it, and none stays held, ${when}`, !got && !held, `the game got "${got}", held: ${held || 'none'}`) }
    await p.act('move 5 5')
    await p.got()
    if (GAMES_OWN.includes(key)) {
      finds.check(`${key} is refused, and the app says why`, p.session.log.some(l => l.includes(`app: hotkey ${key} is the game's own, so it stays off`)), p.session.log.filter(l => /app: hotkey/.test(l)).join(' | ') || 'not a word of it')
      await p.key(chord(key))
      await sleep(600)
      const front = await p.front(), got = await p.got()
      finds.check(`${key} stays the game's: it opens nothing, and the game gets it`, front && got.split(' ').includes(key), `in front ${front ? 'the game' : 'the overlay'}, the game got "${got}"`)
      if (!front) await p.key('Escape')
      continue
    }
    if (!finds.check(`${key} opens the overlay`, await press(true), p.since().slice(-5).join(' | '))) continue
    await sleep(300)
    if (!finds.check(`${key} shuts it`, await press(false), p.since().slice(-5).join(' | '))) { await p.key('Escape'); continue }
    await quiet('opened and shut')
    await p.key('Ctrl+Space')
    if (!await p.wait(() => searchUp(p), 6000)) throw new NotReached("Ctrl + Space didn't open the search")
    await p.act('type orb')
    await sleep(300)
    if (!finds.check(`${key} shuts the search too, while you type in it`, await press(false) && await p.wait(() => !searchUp(p), 3000), p.since().slice(-5).join(' | '))) { await p.key('Escape'); continue }
    await quiet('from the search')
  }
}, { covers: [] })

// ---- a key with nothing to work on ----

const NOTES = { item: 'No item under the mouse. Hover over an item and try again.', page: "Woke can't read this item yet, so it can't find its page." }
// A magic item no game has: it can't be read, and its name isn't its base's.
const UNREAD = ['Item Class: Belts', 'Rarity: Magic', 'Smouldering Made Up Belt of the Whale', '--------', 'Item Level: 84', ''].join('\r\n')
const CARD = { 1: 'items/currency-divine.txt', 2: 'native/poe2-divine.txt' }
const missed = part('notes-with-no-item', 120, "The price check key with nothing under the mouse says so while nothing was checked yet, and after a check brings that one back, one from the small card too, also by the pin key. The wiki key says so as well, and that an item can't be read, with no tool's page woken. The notes leave the game its keys and clicks.", 'How the notes look beside today\'s: the pictures are for a person.', async (p, finds, ctx) => {
  const note = words => p.places(O, 'words').find(a => a[0] === words)?.[1], check = () => p.place(O, 'close')
  const nothing = async () => { await p.act('move 900 700'); await p.act('item') }
  const says = async (name, key, words) => {
    const r = await pressed(p, key, 100)
    const box = await p.wait(() => note(words), 3000)
    if (!finds.check(`${name}: the note is over the game`, r.heard === 1 && box, `heard ${r.heard} times; ${p.since().slice(-5).join(' | ')}`)) return
    await p.keep(name.replace(/\W+/g, '-'))
    finds.check(`${name}: the game stays in front, and got only the copy`, await p.wait(() => p.front(), 1500) && copies(r.got) === 1 && !lines(r.got).length, `in front ${await p.front() ? 'the game' : 'the overlay'}, the game got "${r.got}"`)
    await p.got()
    await p.act(`click ${middle(box).map(Math.round).join(' ')}`)
    await p.key('K')
    await sleep(300)
    const got = await p.got()
    finds.check(`${name}: a click on the note and a key go to the game`, got === 'click K' && await p.front(), `the game got "${got}"`)
    finds.check(`${name}: it goes by itself`, await p.wait(() => !note(words), 8000))
    finds.check(`${name}: no check opened`, !check())
  }
  await nothing()
  await says('nothing checked yet', 'Ctrl + D', NOTES.item)
  await says('the wiki key over nothing', ITEM_KEYS.wikiKey, NOTES.item)
  const made = path.join(p.shots, '../items/unread.txt')
  fs.writeFileSync(made, UNREAD)
  await p.act(`item ${made}`)
  await says("the wiki key on an item that can't be read", ITEM_KEYS.wikiKey, NOTES.page)
  finds.check('no page was woken for it', p.said('no page for the item of open-wiki') && !p.since().some(l => /app: tools: .*(opens|opened|comes back|drawn)/.test(l)), p.since().filter(l => /tools:/.test(l)).join(' | '))
  const back = async (name, file, was) => {
    await item(p, file)
    await p.key('Ctrl+D')
    if (!await p.wait(() => p.place(O, was), 6000)) throw new NotReached(`${name}: no check of it: ${p.places(O).map(a => a[0]).slice(0, 12).join(', ')}`)
    await p.act('move 5 5')
    await p.overlay(false)
    if (!await p.wait(() => !p.place(O, was), 4000)) throw new NotReached(`${name}: its check stays open`)
    await nothing()
    await pressed(p, 'Ctrl + D', 100)
    finds.check(`${name}: the key over nothing brings it back as the window`, await p.wait(check, 4000), p.since().slice(-5).join(' | '))
    finds.check(`${name}: and says nothing`, !note(NOTES.item))
    await p.keep(`back-${name.replace(/\W+/g, '-')}`)
    await p.key('Escape')
    await p.wait(() => !check(), 3000)
    await p.overlay(false)
  }
  await back('a ring', RARE[ctx.game][0], 'close')
  await back('the small card', CARD[ctx.game], 'instant-name')
  // By the pin key, over the game.
  await item(p, CARD[ctx.game])
  await p.key('Ctrl+D')
  if (!await p.at(O, 'instant-name', 6000)) throw new NotReached('no small card a second time')
  await p.overlay(false)
  if (!await p.wait(() => !p.place(O, 'instant-name'), 4000)) throw new NotReached('the small card stays open')
  await p.key('Ctrl+P')
  finds.check('the pin key brings the small card back as a pinned window', await p.wait(check, 4000) && await p.front(), p.since().slice(-5).join(' | '))
  await p.keep('card-pinned')
  await p.key('Ctrl+P')
  finds.check('and closes it', await p.wait(() => !check(), 3000))
}, { covers: [] })

// ---- the starts ----

export default [
  {
    name: 'play-keys', page: true, start: 90000,
    open: start(ctx => ({ run: 'keys', title: `Woke play keys ${ctx.game}`, saved: true, before: readerOn, change: c => bind(c, every(ctx.repo, ctx.game), ctx.game) })), parts: hotkeys
  },
  {
    name: 'play-tools', page: true, start: 90000,
    open: start(ctx => ({
      run: 'keys', title: `Woke tool keys ${ctx.game}`, saved: true, before: readerOn,
      change: c => {
        library(c)
        c.restoreClipboard = true
        set(c, INFO, ITEM_KEYS)
        set(c, 'price-check', { hotkeyLocked: 'Ctrl + Alt + D' })
        set(c, TRADES, { stepHotkey: STEP, busyHotkey: BUSY, skipHotkey: SKIP, ping: false, trackBuying: true, tab: 'offers' })
        set(c, 'woke-loot-filter', { editorHotkey: 'Ctrl + Alt + E' })
        give(c, ctx.game, AT)
        set(c, 'woke-campaign', { wmWants: 'show' })
        set(c, 'woke-run-timer', { wmWants: 'show' })
        if (ctx.game === 1) set(c, 'woke-essence-scan', { hotkey: 'Alt + V' })
        else set(c, 'woke-runeshape-scan', { hotkey: 'Ctrl + Alt + V' })
      }
    })),
    parts: [items, back, trades, tools]
  },
  {
    // Asked on or off as the page of today's app asks it.
    name: 'play-scan-keys', page: true, start: 90000,
    open: start(ctx => ({
      run: 'keys', title: `Woke scan keys ${ctx.game}`, saved: true, page: true,
      change: c => { if (ctx.game === 1) set(c, 'woke-essence-scan', { hotkey: 'Alt + V' }); else set(c, 'woke-runeshape-scan', { hotkey: 'Ctrl + Alt + V' }) }
    })),
    parts: [
      scanning('tool-hotkeys/scan-key', 'Alt + V', 'essence-scan-status', 'Essence scan', [1]),
      scanning('tool-hotkeys/expedition-key', 'Ctrl + Alt + V', 'runeshape-scan-status', 'Expedition mode', [2])
    ]
  },
  {
    name: 'play-odd', page: true, start: 60000,
    open: start(ctx => ({ run: 'keys', title: `Woke odd keys ${ctx.game}`, page: false, change: c => { c.commands = ODD.map(k => ({ text: `/test ${k}`, hotkey: k, send: true })) } })), parts: [odd]
  },
  {
    name: 'play-overlay-key', page: true, start: 60000,
    open: start(ctx => ({ run: 'keys', title: `Woke overlay key ${ctx.game}`, page: false, saved: true, change: c => { c.overlayKey = OVERLAY_KEYS[0] } })), parts: [overlayKey]
  },
  {
    name: 'play-notes', page: true, start: 60000,
    open: start(ctx => ({ run: 'keys', title: `Woke notes ${ctx.game}`, page: false, saved: true, change: c => { set(c, 'price-check', { wokePinKey: 'Ctrl + P' }); set(c, INFO, { wikiKey: ITEM_KEYS.wikiKey }) } })), parts: [missed]
  }
]
