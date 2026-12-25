// The loot filter's editor: its pages, its keys, its Undo everywhere, your build in it, and what it warns of on
// the dock. What it saves goes to this start's made-up game folder, as in loot-filter.mjs.
import fs from 'node:fs'
import path from 'node:path'
import { middle, part, start } from '../player.mjs'
import { cross, grown } from '../png.mjs'
import { NotReached } from '../runner.mjs'
import { sleep } from '../session.mjs'
import { LEVELS, RELOAD, STRICTER, area, enter, home, once, open, saved, sent, settings, shut, size, stepOf, strict, whole, withFilter, word } from './loot-filter.mjs'
import { mustCard } from './toolbar.mjs'
import { wants } from './windows.mjs'

const O = 'overlay', ORB = 'Orb of Annulment', SEARCH = 'woke-search', DAY = 86400000

// ---- what it keeps ----

const even = v => (Array.isArray(v) ? v.map(even) : v && typeof v === 'object' ? Object.fromEntries(Object.keys(v).sort().map(k => [k, even(v[k])])) : v)
const text = v => JSON.stringify(even(v ?? null))
const currency = (s, game) => settings(s.kept, game).presets?.currency ?? {}
/** All you set of the filter in use, its Strictness aside: to compare, not to read. */
const held = (s, game) => { const c = settings(s.kept, game); return text([c.presets, c.rules, c.edits]) }
const level = (s, game) => Object.values(settings(s.kept, game)).find(v => v && typeof v === 'object' && !Array.isArray(v) && Number.isInteger(v.level))?.level
const rules = (s, game) => settings(s.kept, game).rules ?? []
const file = (s, game) => path.join(s.kept, 'loot', `poe${game}`, 'settings.json')
/** Where the undo stands in the kept history of the filter in use, and how many steps it has. */
function past (s, game) {
  const id = settings(s.kept, game).activeProfile
  try { const h = JSON.parse(fs.readFileSync(path.join(path.dirname(file(s, game)), id > 1 ? `history-${id}.json` : 'history.json'), 'utf8')); return { at: h.at, steps: h.steps.length } } catch { return { at: null, steps: null } }
}
/** Waits for the settings to be other than they were, and to stay so. */
async function changes (p, s, game, was, ms = 6000) {
  const now = await p.wait(() => { const v = held(s, game); return v !== was && v !== 'null' && v !== '[null,null,null]' && v }, ms)
  if (now) await sleep(250)
  return now ? held(s, game) : null
}
const back = (p, s, game, to, ms = 6000) => p.wait(() => held(s, game) === to, ms)

// ---- the window ----

const names = p => [...new Set(p.places(O).map(a => a[0]))].slice(0, 60).join(', ')
/** The one in the foot, where a page has a button of that name too. */
const foot = (p, name) => p.places(O).filter(a => a[0] === name).map(a => a[1]).sort((a, b) => b[1] - a[1])[0] ?? null
const inside = (p, box, name) => (p.place(O, box) ? p.inside(O, p.place(O, box), name) : null)
async function press (p, where, what) {
  const b = await p.wait(where, 3000)
  if (!b) throw new NotReached(`no ${what} in the filter's window: ${names(p)}`)
  await p.click(middle(b))
  await sleep(350)
  return b
}
/** Brings a place within a scrolled box into sight. */
async function reach (p, box, name) {
  for (let i = 0; i < 24; i++) {
    const at = inside(p, box, name)
    if (at && at[3] >= 8) return at
    if (!i) await p.act(`move ${middle(p.place(O, box) ?? [0, 0, 0, 0]).map(Math.round).join(' ')}`)
    await p.act(`wheel ${i < 12 ? -120 : 120}`)
    await sleep(180)
  }
  return null
}
const page = (p, name) => press(p, () => inside(p, 'rail', name), `page ${name}`)
async function find (p, what) {
  await p.tap(O, 'find')
  await p.key('Ctrl+A')
  await p.act(`type ${what}`)
  return p.wait(() => p.place(O, 'found'), 4000)
}
const row = name => `row-${name}`, body = name => `card-body-${name}`
/** An item's row by the search, its card open below it. */
async function toItem (p, name = ORB) {
  await find(p, name)
  if (!await p.wait(() => inside(p, 'found', '0'), 4000)) throw new NotReached(`the search finds no ${name}`)
  await p.key('Enter')
  if (!await p.at(O, row(name), 5000) || !await p.at(O, body(name), 3000)) throw new NotReached(`${name} has no row there: ${names(p)}`)
  await sleep(500)
}
/** One click on the row's own spot: by price, hidden, always, and round. */
const cycle = (p, name = ORB) => press(p, () => inside(p, row(name), 'state'), `spot on ${name}'s row`)
/** The rows of the finder as they say themselves: `name: its rule`. */
const foundSays = (p, name) => p.places(O, 'words').map(a => a[0]).find(w => w.startsWith(`found ${name}: `))?.slice(`found ${name}: `.length) ?? null
const verdict = p => word(p, 'verdict: ')

// ---- Ctrl + Space ----

const palette = p => p.js(`document.querySelector('[data-wm-type="${SEARCH}"]')?.textContent.replace(/\\s+/g, ' ') ?? ''`)
const typed = p => p.js(`document.querySelector('[data-wm-type="${SEARCH}"] input')?.value ?? ''`)
/** From the game: that is where its hotkey works. */
async function search (p, what) {
  if (!await p.overlay(false)) throw new NotReached('the game is not in front')
  await p.key('Ctrl+Space')
  if (!await p.wait(() => p.shows(SEARCH), 8000)) throw new NotReached("Ctrl + Space didn't open the search")
  await sleep(500)
  await p.key('Ctrl+A')
  await p.act(`type ${what}`)
  return p.wait(async () => (await typed(p)).toLowerCase() === what.toLowerCase(), 4000)
}
/** What the row of the filter says of an item in PoE 2. */
const taken = (p, name) => p.js(`(() => {
  for (const g of document.querySelectorAll('[data-wm-type="${SEARCH}"] button')) {
    const t = g.textContent.replace(/\\s+/g, ' ').trim()
    const m = t.startsWith(${JSON.stringify(name)}) && /(Unique: )?(Shown|Hidden) by (.*)$/.exec(t)
    if (m) return (m[1] ?? '') + m[2] + ' by ' + m[3].trim()
  }
  return null })()`)

const PAGED = { page: true }
// ---- a new file's steps, and the reload key, without the filter's window ----

/** A filter was set up here once, but none is saved: its icon is on the dock, with the levels on its card. */
const unwritten = (kept, game) => {
  const dir = path.join(kept, 'loot', `poe${game}`)
  fs.mkdirSync(dir, { recursive: true })
  fs.writeFileSync(path.join(dir, 'settings.json'), JSON.stringify({ ownBase: true, presets: { currency: { on: true }, weights: { on: true } } }))
}
/** Strict picked on the icon's card, which makes the file. Where the steps are, or null. */
async function fromCard (p, finds, ctx, s) {
  const f = await home(p, ctx, s)
  if (fs.existsSync(f)) throw new NotReached('a filter was there before the first save')
  await p.overlay(true)
  await mustCard(p, 'loot-filter')
  await p.got()
  await p.tap(O, 'level-3')
  const made = await p.wait(() => whole(f), 30000, 200)
  await p.act('move 5 5')
  if (!finds.check("a level on the icon's card writes the whole filter", made && strict(made) === 3, `${size(f)}, ${LEVELS[strict(made)]}`)) return null
  const box = await p.at(O, 'new-file', 5000)
  if (!finds.check('the steps for a new file show', box, names(p))) return null
  await sleep(500)
  return p.place(O, 'new-file')
}
const stepsAlone = part('steps-without-the-window', 90, "The first save from the dock's card, with the filter's window shut: the steps for a new file show, stay for the next opening of the overlay, and Later shuts them without a key to the game. The card's Reload now then loads the filter, once.", 'What the real game makes of the file.', async (p, finds, ctx, s) => {
  if (!await fromCard(p, finds, ctx, s)) return
  finds.check("without the filter's window", !p.place(O, 'loot-filter'))
  await p.overlay(false)
  finds.check('back in the game they are out of the way', await p.gone(O, 'new-file'))
  await p.overlay(true)
  if (!finds.check('and there again with the overlay', await p.at(O, 'new-file', 3000), names(p))) return
  await p.act('move 5 5')
  await sleep(500)
  const box = p.place(O, 'new-file'), up = await p.shot('steps')
  await p.tap(O, 'later')
  finds.check('Later shuts them', await p.gone(O, 'new-file'))
  await p.act('move 5 5')
  await sleep(500)
  const went = (await p.shot('steps-shut')).changed(up, grown(box, -6))
  finds.check('and they were drawn there', went.share > 0.1, `${Math.round(went.share * 100)} % of ${JSON.stringify(box)} changed`)
  const early = await sent(p, 1500)
  finds.check('nothing is typed before they are done', !early, early)
  await mustCard(p, 'loot-filter')
  await p.tap(O, 'reload')
  const got = await sent(p)
  finds.check("the card's Reload now types the line, once", once(got), got)
}, { covers: [] })

/**
 * A tool that is still on the tools' page, in both games. The day it's native too, another of that page goes here;
 * with none left the page is never under the steps, and this part goes.
 */
const ON_PAGE = 'woke-megalo'
/** Never tried over a made-up app: that has no tools' page. */
const stepsOverPage = part('steps-over-a-page-tool', 120, "The same steps with a tool of the page open behind them: they're drawn whole over it, both buttons get the mouse, and \"I've done it\" types the line once.", "Of the page's tools only the Jewel searcher.", async (p, finds, ctx, s) => {
  if (!await p.open(ON_PAGE, 'jewel searcher')) throw new NotReached("the Jewel searcher didn't open on the tools' page: is it native now? Then this part needs another tool, or goes")
  // Clear of the steps, so that its bar can be dragged once they're up.
  await p.moveTo(ON_PAGE, 30, 30)
  if (!await fromCard(p, finds, ctx, s)) return
  const box = p.place(O, 'new-file'), before = await p.shot('steps')
  const later = p.place(O, 'later'), done = p.place(O, 'done')
  if (!later || !done) throw new NotReached(`the steps have no buttons: ${names(p)}`)
  await p.moveTo(ON_PAGE, later[0] - 100, later[1] - 100)
  await p.act('move 5 5')
  await sleep(500)
  const lib = await p.js(`(() => { const e = document.querySelector('[data-wm-type="${ON_PAGE}"] .w-surface')?.getBoundingClientRect(), z = devicePixelRatio; return e && [e.x * z, e.y * z, e.width * z, e.height * z].map(Math.round) })()`)
  const holds = b => { const c = lib && cross(b, lib); return !!c && c[2] >= b[2] - 1 && c[3] >= b[3] - 1 }, below = lib && lib[1] + lib[3] - (box[1] + box[3])
  if (!holds(later) || !holds(done) || below < 12) throw new NotReached(`the tool isn't behind the buttons and below them: ${JSON.stringify({ lib, box, later, done })}`)
  const under = async ([x, y]) => { await p.act(`move ${Math.round(x)} ${Math.round(y)}`); await sleep(150); return p.act('under') }
  // Below the steps the mouse has to be on the page, or the rest says nothing.
  const beside = await under([middle(done)[0], box[1] + box[3] + below / 2])
  if (!/woke-tools/.test(beside)) throw new NotReached(`below the steps the mouse isn't on the page's tool but on ${beside}`)
  for (const [name, b] of [['Later', later], ["I've done it", done]]) { const on = await under(middle(b)); finds.check(`on ${name} the mouse isn't on the tool behind`, !/woke-tools/.test(on), on) }
  await p.act('move 5 5')
  await sleep(500)
  const over = (await p.shot('steps-over')).changed(before, grown(box, -6))
  finds.check('the tool behind covers nothing of them', over.share < 0.02, `${over.yes} of ${over.all} pixels are other than before it was there`)
  await p.js('window.wokeTestClicks = 0; addEventListener("mousedown", () => window.wokeTestClicks++, true); 0')
  await p.got()
  await p.tap(O, 'done')
  const got = await sent(p)
  finds.check("I've done it types the line, once", once(got), got)
  finds.check('and shuts them', await p.gone(O, 'new-file'))
  const clicks = await p.js('window.wokeTestClicks')
  finds.check('the tool behind had no click', clicks === 0, String(clicks))
}, { covers: [] })

const reloadAtOnce = part('reload-key-after-start', 120, "Started with a saved filter and nothing opened, the Reload key types the line that loads it, once.", '', async (p, finds, ctx, s) => {
  await saved(p, ctx, s)
  const q = await ctx.again()
  if (!await q.at('dock', 'icon loot-filter', 20000)) throw new NotReached("the filter wasn't read in 20 s: no icon of it")
  if (!await q.front()) throw new NotReached('the game is not in front after the start')
  await q.got()
  await q.key(RELOAD)
  const got = await sent(q)
  finds.check('the key types the line, once', once(got), got || 'nothing')
  finds.check('and opens nothing', await q.front() && !q.place(O, 'loot-filter') && !q.place(O, 'new-file'), names(q))
}, { covers: [] })

export default [
  area('filter-steps', unwritten, [stepsAlone, reloadAtOnce]),
  area('filter-steps-page', unwritten, [stepsOverPage], { page: true, change: c => { withFilter(c); wants(c, ON_PAGE, { wmTitle: 'Jewel searcher' }) } }),
  area('filter-editor', null, [
    part('filter-editor', 240, "A section's look, an item dragged to another step, a rule of your own and the Strictness are kept as they're set. Undo and Redo go one change each and leave the Strictness, Discard goes back to the last save, and its note's Undo brings everything again, the Strictness too. A copy of the profile has changes of its own.", 'The colours of the pictures.', async (p, finds, ctx, s) => {
      const g = ctx.game, to = await saved(p, ctx, s), now = () => held(s, g)
      await open(p)
      const first = now(), was = level(s, g)
      await toItem(p)
      await p.keep('item')
      const card = body(ORB), step = verdict(p)

      await press(p, () => inside(p, card, 'sec'), "section on the item's card")
      await press(p, () => inside(p, card, 'look'), 'look on it')
      const sound = await reach(p, card, 'Sound-on')
      if (!finds.check("a section's look opens", sound, names(p))) return
      const cats = text(currency(s, g).cats)
      await p.click(middle(sound))
      const look = await changes(p, s, g, first)
      finds.check("its sound turned over is kept, for the section", look && text(currency(s, g).cats) !== cats, text(currency(s, g).cats).slice(0, 200))
      await p.keep('look')
      const flag = await reach(p, card, 'look')
      if (flag) await p.click(middle(flag))
      await sleep(300)

      if (!look || !await reach(p, card, 'item')) return
      await press(p, () => inside(p, card, 'item'), 'item on its card')
      const track = await reach(p, card, 'track')
      if (!finds.check("the item's card has the ruler", track, names(p))) return
      const [x, y] = middle(track).map(Math.round), left = /Big|Tink/.test(step ?? '')
      await p.act(`drag ${x} ${y} ${Math.round(x + (left ? -0.4 : 0.4) * track[2])} ${y}`)
      const drag = await changes(p, s, g, look), mult = currency(s, g).items?.[ORB]?.mult
      finds.check(`dragged ${left ? 'down' : 'up'}, it counts at another share of its price`, drag && Number.isFinite(mult) && (left ? mult < 1 : mult > 1), `${mult}`)
      finds.check('and is on another step', await p.wait(() => verdict(p) !== step && verdict(p), 3000), `${step}, then ${verdict(p)}`)
      await p.keep('dragged')
      if (!drag) return

      await page(p, 'Your rules')
      await press(p, () => inside(p, 'rules', 'new'), 'New rule')
      finds.check('a new rule comes on top', await p.wait(() => rules(s, g).length === 1, 4000), `${rules(s, g).length} rules`)
      finds.check('with no class yet it is struck through', await p.wait(() => word(p, 'rule struck: ') !== null, 4000))
      await press(p, () => inside(p, 'builder', 'adder'), 'box for a class')
      await p.act('type Rings')
      await sleep(400)
      await p.key('Enter')
      finds.check('Rings typed and Enter is its class', await p.wait(() => /"Rings"/.test(text(rules(s, g))), 4000), text(rules(s, g)).slice(0, 200))
      finds.check('and it is struck through no more', await p.wait(() => word(p, 'rule fine: ') !== null && word(p, 'rule struck: ') === null, 6000))
      await p.keep('rule')
      await sleep(400)
      const ruled = now(), ladder = p.place(O, 'ladder'), want = was === 3 ? 2 : 3
      await p.click([ladder[0] + ladder[2] * (want + 0.5) / 7, ladder[1] + ladder[3] / 2])
      finds.check('the Strictness is kept', await p.wait(() => level(s, g) === want, 4000), LEVELS[level(s, g)])
      finds.check('and changes none of the rest', now() === ruled)

      const at = past(s, g).at
      await press(p, () => foot(p, 'undo'), 'Undo in the foot')
      const undone = await changes(p, s, g, ruled)
      finds.check('Undo takes the last change back alone', undone && !/"Rings"/.test(text(rules(s, g))) && past(s, g).at === at - 1, `at ${at}, then ${past(s, g).at}`)
      finds.check('and leaves the Strictness', level(s, g) === want, LEVELS[level(s, g)])
      await p.tap(O, 'History')
      await press(p, () => inside(p, 'history', 'redo'), 'Redo on the History page')
      finds.check('Redo brings it again', await back(p, s, g, ruled))
      await p.keep('history')

      finds.check('until Save the file has none of it', strict(whole(to)) === was, LEVELS[strict(whole(to))])
      await p.tap(O, 'discard')
      finds.check('Discard goes back to the last save', await back(p, s, g, first) && level(s, g) === was, LEVELS[level(s, g)])
      await p.tap(O, 'toast-undo')
      finds.check("its note's Undo brings all of it, the Strictness too", await back(p, s, g, ruled) && await p.wait(() => level(s, g) === want, 2000), LEVELS[level(s, g)])

      await p.tap(O, 'save')
      finds.check('Save has them in the file', await p.wait(() => { const t = whole(to); return strict(t) === want && /Class (== )?"Rings"/.test(t) }, 30000, 200), LEVELS[strict(whole(to))])
      await sent(p)

      await open(p)
      await p.tap(O, 'profile')
      const menu = await p.at(O, 'menu', 3000)
      // One profile, a line, New, Copy.
      await press(p, () => menu && inside(p, 'menu', '3'), 'Copy in the profiles')
      await p.tap(O, 'go')
      finds.check('a copy of the profile is in use', await p.wait(() => settings(s.kept, g).profiles?.length === 2, 15000), `${settings(s.kept, g).profiles?.length} profiles`)
      const own = path.dirname(to)
      finds.check('and has a file of its own', await p.wait(() => fs.readdirSync(own).filter(f => f.endsWith('.filter') && whole(path.join(own, f))).length === 2, 30000, 200), `${fs.readdirSync(own).length} files`)
      if (await p.at(O, 'later', 4000)) await p.tap(O, 'later')
      finds.check('with the same changes', await back(p, s, g, ruled))
      await toItem(p)
      await cycle(p)
      finds.check('a change there is kept', await changes(p, s, g, ruled))
      await p.keep('profile')
      await p.tap(O, 'profile')
      await p.at(O, 'menu', 3000)
      await press(p, () => inside(p, 'menu', '0'), 'first profile')
      finds.check('and the first profile knows nothing of it', await back(p, s, g, ruled, 15000))
      await sleep(3000)
      await sent(p, 1500)
      await shut(p)
    }),
    part('small-filter-bits', 150, "A Show me of the help page leads there. A shared code read again gives the same filter. A section folds, and a search with no hit says so and changes nothing.", '', async (p, finds, ctx, s) => {
      const g = ctx.game
      await home(p, ctx, s)
      await open(p)
      await p.tap(O, 'how')
      if (!finds.check('the ? opens the help', await p.at(O, 'filter-help'))) return
      const show = await reach(p, 'filter-help', 'show-0')
      if (finds.check('a step has Show me', show, names(p))) {
        await p.click(middle(show))
        finds.check('and that leaves the help for the page', await p.gone(O, 'filter-help') && p.place(O, 'ladder'), names(p))
        await sleep(500)
        await p.keep('show-me')
      }
      await open(p)
      if (!p.place(O, 'rail')) await p.tap(O, 'Your rules')
      await page(p, 'Gold')
      await page(p, 'Currency')
      const head = await p.wait(() => p.places(O).find(a => a[0].startsWith('head-')), 4000), rowsOf = () => p.places(O).filter(a => a[0].startsWith('row-')).length
      if (finds.check('the page has sections', head, names(p))) {
        const before = rowsOf()
        await p.click([head[1][0] + 60, middle(head[1])[1]])
        const opened = await p.wait(() => rowsOf() > before, 3000)
        await p.keep('open')
        await p.tap(O, head[0])
        finds.check('a click opens one, and another folds it', opened && await p.wait(() => rowsOf() === before, 3000), `${before} rows, then ${rowsOf()}`)
      }

      let was = held(s, g)
      await find(p, 'zzqxv')
      finds.check('a search with no hit has no line', p.place(O, 'found') && !inside(p, 'found', '0'), names(p))
      await p.keep('no-hit')
      await p.key('Enter')
      await sleep(400)
      finds.check('and Enter on it changes nothing', held(s, g) === was)

      await toItem(p)
      await cycle(p)
      const mine = await changes(p, s, g, was)
      const share = async n => { await p.tap(O, 'profile'); await p.at(O, 'menu', 3000); await press(p, () => inside(p, 'menu', String(n)), 'Share in the profiles'); return p.at(O, 'share-box') }
      if (!finds.check('Share opens its box', mine && await share(5), names(p))) return
      await p.tap(O, 'copy')
      await sleep(600)
      await p.keep('shared')
      await p.tap(O, 'share-close')
      await toItem(p)
      await cycle(p)
      was = await changes(p, s, g, mine)
      await share(6)
      await p.key('Ctrl+V')
      await sleep(300)
      await p.tap(O, 'read')
      if (!finds.check('the code is read', await p.at(O, 'into', 4000), names(p))) return
      finds.check('and by itself changes nothing', held(s, g) === was)
      await p.keep('read')
      const part = () => { const c = currency(s, g); return text([c.items, c.cats]) }
      const other = part()
      await p.tap(O, 'into')
      await p.wait(() => part() !== other, 6000)
      await sleep(400)
      const then = JSON.parse(mine)[0].currency
      finds.check('brought in, the filter is as it was shared', part() === text([then.items, then.cats]), `${part().slice(0, 160)} for ${text([then.items, then.cats]).slice(0, 160)}`)
      await shut(p)
    })
  ]),
  area('filter-editor-keys', null, [
    part('filter-editor-keys', 150, 'Arrows step the Strictness, Tab and Enter go through the pages, Down and Enter through the search; Ctrl+Z, Ctrl+Y and Ctrl+S undo, redo and save, and the mouse\'s Back goes a page back. The game gets none of the keys.', "Ctrl+F and / are on the list, and neither this window nor today's has them.", async (p, finds, ctx, s) => {
      const g = ctx.game, to = await saved(p, ctx, s)
      await open(p)
      await p.got()
      const was = level(s, g), ladder = p.place(O, 'ladder')
      await p.click([ladder[0] + ladder[2] * (was + 0.5) / 7, ladder[1] + ladder[3] / 2])
      await p.key('Right')
      finds.check('Right is a step stricter', await p.wait(() => level(s, g) === was + 1, 3000), LEVELS[level(s, g)])
      await p.keep('right')
      await p.key('Left')
      finds.check('Left is one looser', await p.wait(() => level(s, g) === was, 3000), LEVELS[level(s, g)])

      await page(p, 'Currency')
      await p.key('Tab')
      await p.keep('tab')
      await p.key('Enter')
      finds.check('Tab and Enter open the next page', await p.at(O, 'gold-steps', 3000), names(p))
      await page(p, 'Always on')
      finds.check('another page is open', await p.gone(O, 'gold-steps'))
      const win = p.place(O, 'loot-filter')
      await p.act(`move ${Math.round(win[0] + win[2] * 0.7)} ${Math.round(win[1] + win[3] * 0.6)}`)
      await p.act('back')
      finds.check("the mouse's Back goes to the one before", await p.at(O, 'gold-steps', 3000), names(p))

      const picked = async down => {
        await find(p, 'orb of a')
        await p.wait(() => inside(p, 'found', '1'), 4000)
        for (let i = 0; i < down; i++) await p.key('Down')
        if (down > 1) await p.key('Up')
        if (down) await p.keep('down')
        await p.key('Enter')
        await sleep(900)
        return p.places(O).find(a => a[0].startsWith('card-body-'))?.[0].slice(10) ?? null
      }
      const one = await picked(0), two = await picked(2)
      finds.check('Down and Up go through what the search found, Enter opens it', one && two && one !== two, `${one}, then ${two}`)

      const before = held(s, g)
      await toItem(p)
      await cycle(p)
      const after = await changes(p, s, g, before)
      if (!finds.check('a change is kept', after)) return
      await p.key('Ctrl+Z')
      finds.check('Ctrl+Z takes it back', await back(p, s, g, before))
      await p.keep('undone')
      await p.key('Ctrl+Y')
      finds.check('Ctrl+Y brings it again', await back(p, s, g, after))
      let got = await p.got()
      finds.check('the game got none of the keys', !got, got)
      const wrote = fs.statSync(to).mtimeMs
      await p.key('Ctrl+S')
      finds.check('Ctrl+S saves it', await p.wait(() => whole(to) && fs.statSync(to).mtimeMs > wrote, 30000, 200))
      got = await sent(p)
      finds.check('and the game got no S', !/Ctrl\+S/.test(got), got)
      await shut(p)
    }),
    part('filter-editor-keys/undo-anywhere', 90, "With the keyboard outside the window Ctrl+Z and Ctrl+Y still go through your changes; with a note up that has an Undo, Ctrl+Z is the note's.", '', async (p, finds, ctx, s) => {
      const g = ctx.game
      await saved(p, ctx, s)
      await open(p)
      await toItem(p)
      const before = held(s, g)
      await cycle(p)
      const after = await changes(p, s, g, before)
      const grip = p.place(O, 'grip')
      if (!after || !grip) throw new NotReached(`${after ? 'no grip on the toolbar' : 'no change was kept'}: ${names(p)}`)
      await p.click(middle(grip))
      await sleep(400)
      if (p.place(O, 'menu')) await p.key('Escape')
      await p.key('Ctrl+Z')
      finds.check('Ctrl+Z after a click on the dock takes the change back', await back(p, s, g, before))
      await p.key('Ctrl+Y')
      finds.check('and Ctrl+Y brings it again', await back(p, s, g, after))
      if (!p.place(O, 'loot-filter')) await open(p)
      await p.tap(O, 'discard')
      if (!finds.check('Discard has a note with an Undo', await p.at(O, 'toast-undo', 3000), names(p))) return
      const at = past(s, g).at, gone = held(s, g)
      await p.keep('note')
      await p.key('Ctrl+Z')
      finds.check("Ctrl+Z is the note's Undo", await changes(p, s, g, gone) === after && await p.gone(O, 'toast-undo'))
      finds.check('which is a change of its own, not a step back', await p.wait(() => past(s, g).at === at + 1, 3000), `at ${at}, then ${past(s, g).at}`)
      await p.tap(O, 'discard')
      await back(p, s, g, gone)
      const got = await p.got()
      finds.check('the game got none of the keys', !got, got)
      await shut(p)
    })
  ]),
  area('filter-elsewhere', null, [
    part('filter-editor-keys/undo-not-taken', 90, "Ctrl+Z typed in the filter's own search, in a tool's box, or with the game in front is theirs: the filter stays as it is.", '', async (p, finds, ctx, s) => {
      const g = ctx.game
      await saved(p, ctx, s)
      await open(p)
      await toItem(p)
      const before = held(s, g)
      await cycle(p)
      const after = await changes(p, s, g, before)
      if (!after) throw new NotReached('no change was kept')
      const same = async () => { await sleep(700); return held(s, g) === after }
      await find(p, 'abc')
      for (let i = 0; i < 3 && p.place(O, 'found'); i++) { await p.key('Ctrl+Z'); await sleep(250) }
      finds.check("in the filter's search it takes back what was typed", await p.gone(O, 'found', 1500))
      finds.check('and not the change', await same())
      await p.key('Escape')
      await p.overlay(false)

      if (!finds.check("a tool's box has abc", await search(p, 'abc'), await typed(p))) return
      for (let i = 0; i < 3 && await typed(p); i++) { await p.key('Ctrl+Z'); await sleep(250) }
      finds.check('Ctrl+Z there takes back what was typed', !/abc/.test(await typed(p)), await typed(p))
      finds.check('and not the change', await same())
      await p.key('Escape')

      await p.overlay(false)
      await p.got()
      await p.key('Ctrl+Z')
      finds.check('with the overlay shut the filter stays too', await same())
      const got = await p.got()
      finds.check('and the game gets the key', got === 'Ctrl+Z', got)
    }),
    part('filter-in-ctrl-space', 120, 'Ctrl + Space, "strict" and Enter make the filter a step stricter, in the file and on the dock\'s icon. In PoE 2 an item\'s line there opens the filter.', "PoE 1's search has no such line on an item, as today's.", async (p, finds, ctx, s) => {
      const g = ctx.game, to = await saved(p, ctx, s), was = level(s, g)
      await search(p, 'strict')
      const NAME = 'Make the loot filter stricter'
      if (!finds.check('"strict" finds the command', await p.wait(async () => (await palette(p)).includes(NAME), 5000), (await palette(p)).slice(0, 300))) return
      await p.keep('strict')
      const lit = () => p.js(`document.querySelector('[data-wm-type="${SEARCH}"] [data-selected]')?.textContent.trim() ?? ''`)
      if (!(await lit()).startsWith(NAME)) await p.press('button', SEARCH, NAME)
      await p.key('Enter')
      finds.check('Enter makes it one step stricter, in the file too', await p.wait(() => level(s, g) === was + 1 && strict(whole(to)) === was + 1, 25000), `${LEVELS[was]}, then ${LEVELS[level(s, g)]}, the file ${LEVELS[strict(whole(to))]}`)
      await sent(p)
      await p.tidy()
      await p.overlay(true)
      const card = await mustCard(p, 'loot-filter')
      finds.check("the dock's card has that level", card && await p.wait(() => p.places(O, 'words').some(a => a[0] === LEVELS[was + 1]), 3000), LEVELS[was + 1])
      await p.keep('dock')
      await p.act('move 5 5')
      if (g === 2) {
        await search(p, ORB)
        finds.check('an item has its line of the filter', await p.wait(() => taken(p, ORB), 8000, 200), (await palette(p)).slice(0, 300))
        await p.press('button', SEARCH, ORB)
        await sleep(300)
        const line = await p.js(`!![...document.querySelectorAll('[data-wm-type="${SEARCH}"] button')].find(b => b.textContent.includes('Open loot filter'))`)
        if (!line) await p.press('[data-search-group="Loot filter"] ~ * button', SEARCH, ORB)
        await p.press('button', SEARCH, 'Open loot filter')
        finds.check('and its button opens the filter', await p.at(O, 'loot-filter', 8000))
        await p.keep('opened')
      }
      await shut(p)
    }),
    part('filter-in-ctrl-space/item-step', 200, "What Ctrl + Space says of a currency and of the unique on a base is what the filter's own search says; at the strictest it's another answer, and with the filter off none.", '', async (p, finds, ctx, s) => {
      const g = ctx.game, to = await saved(p, ctx, s), ITEMS = ['Exalted Orb', 'Orb of Transmutation', 'Sapphire Ring']
      // Ctrl + Space knows a base only as the unique on it, as in today's app, and says so. The editor's line of the base is a rare one's, so it's asked for the unique.
      const inEditor = name => (name === 'Sapphire Ring' ? 'Dream Fragments' : name)
      const ask = async q => {
        const out = {}
        for (const name of ITEMS) { await search(q, name); await q.wait(() => taken(q, name), 6000, 200); await sleep(2300); await q.key('Back'); await q.act(`type ${name.at(-1)}`); await sleep(900); out[name] = await taken(q, name); await q.key('Escape') }
        return out
      }
      const own = async () => {
        const out = {}
        await open(p)
        // No Escape in between: it goes back to the game, as in today's app, also from the search.
        for (const name of ITEMS) { const as = inEditor(name); await find(p, as); await p.wait(() => foundSays(p, as), 4000); out[name] = foundSays(p, as) }
        await shut(p)
        return out
      }
      const agree = (a, b, when) => {
        for (const name of ITEMS) finds.check(`${name} ${when}: shown or hidden as in the editor`, a[name] && b[name] && /Hidden by/.test(a[name]) === /Hidden/.test(b[name]), `${a[name]}; the editor: ${b[name]}`)
        for (const name of ITEMS.slice(0, 2)) {
          const at = stepOf(whole(to), name)
          if (/^s\d$/.test(at ?? '') && a[name]?.startsWith('Shown')) finds.check(`${name} ${when}: by the step of the file`, a[name].includes(['', 'Small', 'Normal', 'Decent', 'Big', 'Tink'][at[1]]), `${a[name]}, the file ${at}`)
        }
      }
      const soft = await ask(p)
      await p.keep('answer')
      finds.check('a base is said to be the unique on it', soft['Sapphire Ring']?.startsWith('Unique: '), soft['Sapphire Ring'])
      agree(soft, await own(), 'at first')
      for (let n = level(s, g) + 1; n <= 6; n++) {
        await p.key(STRICTER)
        // On to the next once the file has this one: the level is kept sooner than any hand presses again.
        if (!await p.wait(() => level(s, g) === n && strict(whole(to)) === n, 25000)) throw new NotReached(`stricter stopped before ${LEVELS[n]}: kept ${LEVELS[level(s, g)]}, the file ${LEVELS[strict(whole(to))]}`)
        await sleep(300)
      }
      await sent(p)
      const hard = await ask(p)
      agree(hard, await own(), 'at the strictest')
      finds.check('some answer is another at the strictest', ITEMS.some(n => soft[n] !== hard[n]), `${text(soft)}, then ${text(hard)}`)
      const q = await ctx.again({ before: kept => {
        const f = path.join(kept, 'apt-data/config.json'), c = JSON.parse(fs.readFileSync(f, 'utf8'))
        c.woke.off = [...(c.woke.off ?? []), 'loot-filter']
        fs.writeFileSync(f, JSON.stringify(c))
      } })
      await search(q, ITEMS[0])
      await sleep(4000)
      finds.check('with the filter off the search says nothing of it', !await taken(q, ITEMS[0]) && (await palette(q)).includes(ITEMS[0]), await taken(q, ITEMS[0]))
      await q.key('Escape')
    }, { games: [2] })
  ], PAGED),
  area('filter-build', (kept, game, repo) => {
    // A copy: nothing the app may write goes to the repo.
    const dir = path.join(kept, 'builds'), f = path.join(kept, 'apt-data/config.json'), c = JSON.parse(fs.readFileSync(f, 'utf8'))
    fs.cpSync(path.join(repo, 'testing/fixtures', game === 2 ? 'pob-poe2' : 'pob'), dir, { recursive: true })
    c.widgets = c.widgets.filter(w => w.wmType !== 'woke-pob-builds')
    c.widgets.push({ wmId: 91, wmType: 'woke-pob-builds', wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 5, y: 12 }, buildsDir: dir, pobExe: '', pinned: [], activeBuild: game === 2 ? 'Flameblast Gemling.xml' : 'Showcase.xml', followChars: {}, ...(game === 2 ? { fieldsGame: 'poe2' } : {}) })
    fs.writeFileSync(f, JSON.stringify(c))
  }, [
    part('your-build-in-the-filter', 90, "With a build picked, Base ranks offers to put the bases it can't use on Never; that is kept, and one Undo takes it back.", "The build is picked in the settings, not by a click in PoB builds.", async (p, finds, ctx, s) => {
      const g = ctx.game
      // Its settings lie on the disk from the first save on.
      await saved(p, ctx, s)
      await open(p)
      await p.tap(O, 'Gear')
      await press(p, () => inside(p, 'gear-rail', 'Base ranks'), 'Base ranks')
      if (!finds.check('the bases are there', await p.at(O, 'ranks', 5000), names(p))) return
      if (!finds.check('with a button for the off-build ones', await p.at(O, 'off-build', 20000), names(p))) return
      await p.keep('build')
      const before = held(s, g)
      await p.tap(O, 'off-build')
      const after = await changes(p, s, g, before)
      finds.check('pressed, they go to Never', after && after.length > before.length && await p.gone(O, 'off-build'), `${before.length} characters, then ${after?.length}`)
      await p.keep('never')
      await press(p, () => foot(p, 'undo'), 'Undo in the foot')
      finds.check('Undo takes it all back', await back(p, s, g, before) && await p.at(O, 'off-build', 5000))
      await shut(p)
    })
  ]),
  area('filter-old', null, [
    part('filter-notices', 120, "With changes of yours not saved, a filter an older version saved says on the dock's icon that an update waits; its button there saves both, and the note goes.", '', async (p, finds, ctx, s) => {
      const g = ctx.game, to = await saved(p, ctx, s), sig = settings(s.kept, g).savedDefaultsSig
      await unsaved(p, s, g)
      const wrote = fs.statSync(to).mtimeMs, yours = held(s, g)
      const q = await ctx.again({ before: () => rewrite(s, g, { savedDefaultsSig: 'an older version' }) })
      const card = await note(q, /^An update changed your filter/)
      if (!finds.check('the icon says that an update waits', card.says, card.all)) return
      finds.check('nothing was written over your changes', fs.statSync(to).mtimeMs === wrote && held(s, g) === yours)
      await q.keep('update-waits')
      await q.filters(path.dirname(to))
      await q.got()
      await press(q, () => q.inside(O, card.box, 'save'), "Save on the icon's card")
      finds.check('its button writes the filter', await q.wait(() => whole(to) && fs.statSync(to).mtimeMs > wrote, 30000, 200))
      finds.check('by what the app has now, with your change', await q.wait(() => settings(s.kept, g).savedDefaultsSig === sig, 5000) && held(s, g) === yours)
      await sent(q)
      const later = await note(q, /^An update changed your filter/, 2000)
      finds.check('and the note is gone', !later.says, later.all)
      await q.act('move 5 5')
    }),
    part('old-price-warning', 210, "Two weeks after the last save the dock's icon says how old the filter's prices are, and Rebuild opens the window where a change of yours isn't saved yet. With no answer from poe.ninja it says that there are no prices.", "It's said on the icon alone: the window has no line for it, today's neither.", async (p, finds, ctx, s) => {
      const g = ctx.game, to = await saved(p, ctx, s)
      if (!settings(s.kept, g).savedPricesAt) throw new NotReached('the save had no prices')
      await unsaved(p, s, g)
      const wrote = fs.statSync(to).mtimeMs
      let q = await ctx.again({ before: () => rewrite(s, g, { savedPricesAt: Date.now() - 14 * DAY }) })
      // Prices come in a moment after the start: it says nothing of them for 30 s.
      let card = await note(q, /^Your filter's prices are 1[45] days old/, 60000)
      if (finds.check("the icon says that the filter's prices are 14 days old", card.says, card.all)) {
        await q.keep('old')
        await press(q, () => q.inside(O, card.box, 'rebuild'), 'Rebuild on it')
        finds.check('Rebuild opens the window, with your change to save', await q.at(O, 'loot-filter', 8000) && await q.at(O, 'changes', 20000), names(q))
        finds.check('and writes nothing by itself', fs.statSync(to).mtimeMs === wrote)
        await q.keep('window')
      }
      await shut(q)
      q = await ctx.again({ saved: web => {
        const http = path.join(web, 'http')
        for (const f of fs.readdirSync(http)) if (/poe\.ninja/.test(f)) fs.rmSync(path.join(http, f), { recursive: true })
        fs.rmSync(path.join(web, 'native/overviews.json'), { force: true })
        fs.rmSync(path.join(web, 'poe2-ninja'), { recursive: true, force: true })
      } })
      card = await note(q, /^No poe\.ninja prices for this league yet/, 60000)
      finds.check('without poe.ninja the icon says that there are no prices', card.says, card.all)
      await q.keep('none')
      await q.act('move 5 5')
    })
  ], { saved: () => {} })
]

// ---- for the notes on the dock's icon ----

/** A change that waits for Save. */
async function unsaved (p, s, game) {
  await open(p)
  await toItem(p)
  const was = held(s, game)
  await cycle(p)
  if (!await changes(p, s, game, was)) throw new NotReached('no change was kept')
  await shut(p)
}
function rewrite (s, game, more) {
  const f = file(s, game)
  fs.writeFileSync(f, JSON.stringify({ ...JSON.parse(fs.readFileSync(f, 'utf8')), ...more }))
}
/** The icon's card, once it says that. */
async function note (p, what, ms = 20000) {
  await p.overlay(true)
  const box = await mustCard(p, 'loot-filter')
  const said = () => p.places(O, 'words').map(a => a[0])
  const says = await p.wait(() => said().find(w => what.test(w)), ms, 200)
  return { box: p.place('dock', 'card loot-filter') ?? box, says, all: said().slice(0, 8).join(' | ') }
}
