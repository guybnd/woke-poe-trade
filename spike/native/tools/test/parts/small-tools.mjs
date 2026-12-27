// League mechanics, the Regex library, Challenges and Scrying, drawn by the app itself. Every place comes from what
// the app says of itself, every choice from the settings file. poe.re, poe2.re and the challenge guide are made-up
// pages at their own addresses (site-page.mjs). What asks no site is also played on a made-up app,
// fake/small-tools.mjs. How to write one: ../WRITING-PARTS.md.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { sleep } from '../session.mjs'
import { newer, old, onSite, sums, today, untouched } from './import.mjs'
import { config, widget, without } from './settings-page.mjs'
import { sitePage } from './site-page.mjs'
import { O, inBox, mustWindow, openWindow, shutWindow, spot, tapIn, windowOf, wordsIn } from './trades-read.mjs'
import { wants } from './windows.mjs'

const show = v => JSON.stringify(v)
export const MECHANICS = 'woke-mechanics', LIB = 'woke-regex-library', CHALLENGES = 'woke-challenges', SCRYING = 'woke-scrying'
const NAME = { [MECHANICS]: 'league mechanics', [LIB]: 'regex library', [CHALLENGES]: 'challenges', [SCRYING]: 'scrying' }
const GUIDE = 'craniumviolence.github.io'

const names = (p, type) => inBox(p, windowOf(p, type)).map(a => a[0])
const there = (p, type, re) => names(p, type).filter(n => re.test(n))
const has = (p, type, name) => { const w = windowOf(p, type); return !!w && !!p.inside(O, w, name) }
const entry = (s, type) => widget(config(s), type)
/** What the tool saved, once `f` finds it there. */
const kept = async (p, s, type, f) => !!await p.wait(() => { const w = entry(s, type); try { return !!w && !!f(w) } catch { return false } }, 7000, 150)
const must = (p, type) => mustWindow(p, type, NAME[type])
/** Its words typed into a field, in place of what stood there. */
async function write (p, type, name, what) { await tapIn(p, type, name); await p.key('Ctrl+A'); await p.act(`type ${what}`); await sleep(400) }
async function empty (p, type, name) { await tapIn(p, type, name); await p.key('Ctrl+A'); await p.key('Delete'); await sleep(300) }
/** Shut and opened again. */
async function again (p, finds, type) { return finds.check('it shuts by its own button', await shutWindow(p, type)) && finds.check('and opens again', await openWindow(p, type, NAME[type])) }

// ---- League mechanics ----

/** One that isn't open at first, and its prices among the saved answers. */
const PRICED = { 1: 'essence', 2: 'conquerors' }
/** The names of the saved answers. */
function answers (ctx) {
  const at = path.join(ctx.repo, 'testing/fixtures')
  if (ctx.game === 1) return new Set((fs.readFileSync(path.join(at, 'native/overviews.json'), 'utf8').match(/"name":\s*"[^"]+"/g) ?? []).map(m => JSON.parse(`{${m}}`).name))
  return new Set(fs.readdirSync(path.join(at, 'poe2-ninja')).flatMap(f => { const d = JSON.parse(fs.readFileSync(path.join(at, 'poe2-ninja', f), 'utf8')); return [...d.items ?? [], ...d.core?.items ?? [], ...d.lines ?? []].map(i => i.name).filter(Boolean) }))
}
let seeds = 78000
const mechanics = part('mechanics-window', 150, "League mechanics lists the game's mechanics, and a click shows what one drops with the saved prices' items. Names, rules of thumb and Skip low confidence open, shut and are saved. When a mechanic's voice is heard in the game its icon comes with a card, and the window goes along; in a hideout the icon goes. All of it is there after a restart.", "What the numbers say: the tests hold them against today's app.", async (p, finds, ctx, s) => {
  const g = ctx.game, want = PRICED[g], tab = () => entry(s, MECHANICS)?.tab
  const lines = (...said) => ctx.logged(s.kept, g, said)
  await must(p, MECHANICS)
  if (!finds.check('it lists the mechanics', await p.wait(() => there(p, MECHANICS, /^mechanic-/).length > 5, 6000), names(p, MECHANICS).join(', '))) return
  await p.keep('mechanics')
  await tapIn(p, MECHANICS, `mechanic-${want}`)
  finds.check('a click on one opens it, and that is saved', await kept(p, s, MECHANICS, w => w.tab === want), String(tab()))
  // Each row goes by its item's name and variant.
  const known = answers(ctx), priced = () => there(p, MECHANICS, /-/).filter(n => known.has(n.replace(/-[^-]*$/, '')))
  finds.check('it has rows of the saved prices', await p.wait(() => has(p, MECHANICS, 'group-0') && priced().length > 1, 9000), names(p, MECHANICS).join(', '))
  await p.act('move 5 5'); await sleep(300)
  await p.keep('mechanics-prices')

  const skip = entry(s, MECHANICS)?.skipThin !== false
  await tapIn(p, MECHANICS, 'skip-thin')
  finds.check('Skip low confidence is turned, and saved', await kept(p, s, MECHANICS, w => (w.skipThin !== false) === !skip), String(entry(s, MECHANICS)?.skipThin))
  const tips = () => has(p, MECHANICS, 'tips-list'), folded = !tips()
  await tapIn(p, MECHANICS, 'tips')
  finds.check('Rules of thumb fold', await p.wait(() => tips() === folded, 3000) && await kept(p, s, MECHANICS, w => (w.tipsOpen === true) === folded), String(tips()))
  const wide = windowOf(p, MECHANICS)[2]
  await tapIn(p, MECHANICS, 'names')
  finds.check('the names beside the pictures make it wider', await p.wait(() => windowOf(p, MECHANICS)?.[2] > wide + 30, 3000), `${wide}, then ${windowOf(p, MECHANICS)?.[2]}`)
  await p.keep('mechanics-names')
  if (!await again(p, finds, MECHANICS)) return
  finds.check('with the same one', tab() === want && await p.wait(() => priced().length > 1, 6000), names(p, MECHANICS).join(', '))
  await shutWindow(p, MECHANICS)
  await p.overlay(false)

  // A voice in the game.
  finds.check('no icon yet', !p.place('dock', 'icon mechanics'))
  const enter = (id, name, level) => lines(`Generating level ${level} area "${id}" with seed ${++seeds}`, g === 2 ? `[SCENE] Set Source [${name}]` : `: You have entered ${name}.`)
  enter(g === 1 ? 'MapWorldsStrand' : 'MapSavannah', g === 1 ? 'Strand' : 'Savannah', 80)
  await sleep(700)
  lines('Strange Voice: Woke test words.')
  if (finds.check('its icon comes when a voice is heard', await p.at('dock', 'icon mechanics', 6000), p.places('dock').map(a => a[0]).join(', '))) {
    await sleep(700)
    await p.act(`move ${middle(p.place('dock', 'icon mechanics')).map(Math.round).join(' ')}`)
    finds.check('its card opens under the mouse', await p.at('dock', 'card mechanics', 3000), p.places('dock').map(a => a[0]).join(', '))
    finds.check('with the game in front', await p.front())
    await sleep(500)
    await p.keep('mechanics-card')
    await p.act('move 5 5')
    finds.check('the tool goes along', await kept(p, s, MECHANICS, w => w.tab === 'delirium'), String(tab()))
    lines(`Generating level 60 area "${g === 1 ? 'HideoutCelestial' : 'HideoutFelled'}" with seed 1`, g === 2 ? '[SCENE] Set Source [Felled Hideout]' : ': You have entered Celestial Hideout.')
    finds.check('in a hideout the icon goes', await p.gone('dock', 'icon mechanics', 6000), p.places('dock').map(a => a[0]).join(', '))
  }
  await sleep(1000)
  const q = await ctx.again()
  await must(q, MECHANICS)
  finds.check('after a restart the same one is open', tab() === 'delirium' && await q.wait(() => has(q, MECHANICS, 'group-0'), 6000), String(tab()))
  // PoE 1's Delirium has no rules of thumb to show: only that they stay unfolded.
  finds.check('as wide, and with its rules of thumb', Math.abs(windowOf(q, MECHANICS)[2] - wide) > 30 && (g === 1 ? entry(s, MECHANICS)?.tipsOpen === true : has(q, MECHANICS, 'tips-list')) === folded, names(q, MECHANICS).join(', '))
  await shutWindow(q, MECHANICS)
  await q.overlay(false)
}, { covers: [] })

const betrayal = part('mechanics-betrayal', 80, 'Betrayal opens on its divisions. A star makes a slot a goal and is saved, and the full board opens beside the window and shuts.', 'Whether its advice is right: the tests hold it against today\'s app.', async (p, finds, ctx, s) => {
  await must(p, MECHANICS)
  // It's the last of them.
  const rail = await spot(p, MECHANICS, 'mechanics')
  if (!rail) throw new NotReached(`no list of mechanics: ${names(p, MECHANICS).join(', ')}`)
  for (let i = 0; i < 12 && !has(p, MECHANICS, 'mechanic-betrayal'); i++) { await p.act(`move ${middle(rail).map(Math.round).join(' ')}`); await p.act('wheel -120'); await sleep(250) }
  await tapIn(p, MECHANICS, 'mechanic-betrayal')
  const slot = await p.wait(() => there(p, MECHANICS, /^slot-/)[0], 6000)
  if (!finds.check('its slots are there', slot, names(p, MECHANICS).join(', '))) return
  await tapIn(p, MECHANICS, 'star')
  finds.check('a star makes it a goal', await kept(p, s, MECHANICS, w => w.betrayalStars?.length === 1) && await p.wait(() => there(p, MECHANICS, /^goal-/).length === 1, 3000), show(entry(s, MECHANICS)?.betrayalStars))
  await tapIn(p, MECHANICS, 'board')
  finds.check('the full board opens beside it', await p.wait(() => there(p, MECHANICS, /^cell-/).length > 20, 4000), names(p, MECHANICS).join(', '))
  await p.act('move 5 5'); await sleep(400)
  await p.keep('betrayal-board')
  await tapIn(p, MECHANICS, 'board-shut')
  finds.check('and shuts', await p.wait(() => !there(p, MECHANICS, /^cell-/).length, 3000))
  await tapIn(p, MECHANICS, 'star')
  finds.check('the star comes off again', await kept(p, s, MECHANICS, w => !w.betrayalStars?.length), show(entry(s, MECHANICS)?.betrayalStars))
  await shutWindow(p, MECHANICS)
  await p.overlay(false)
}, { covers: [] })

// ---- the Regex library ----

const listOf = (s, game) => { const w = entry(s, LIB); return (game === 2 ? w?.poe2?.entries : w?.entries) ?? [] }
const rows = p => there(p, LIB, /^saved-\d+$/)
const idOf = (s, game, name) => listOf(s, game).find(e => e.name === name)?.id
const NEW = 'Woke test rings', SAID = 'rare.*ring'
const regex = part('regex-window', 130, 'A search is added to the Regex library and found by its name. A click sends it to the game once, its copy button puts it on the clipboard. Removed by its bin it comes back with Undo. It is there after a restart.', "That the game's stash finds the item. The tests hold what is sent against today's app.", async (p, finds, ctx, s) => {
  const g = ctx.game
  await must(p, LIB)
  if (!finds.check('it has the searches to start with', await p.wait(() => there(p, LIB, /^(saved|folder)-/).length > 0, 6000), names(p, LIB).join(', '))) return
  await p.keep('regex')
  const had = listOf(s, g).length
  await tapIn(p, LIB, 'new')
  if (!await spot(p, LIB, 'form')) throw new NotReached(`New opens no form: ${names(p, LIB).join(', ')}`)
  await write(p, LIB, 'form-name', NEW)
  await write(p, LIB, 'form-text', SAID)
  await p.keep('regex-form')
  await tapIn(p, LIB, 'form-save')
  finds.check('it is in the settings file', await p.wait(() => listOf(s, g).some(e => e.name === NEW && e.text === SAID), 7000, 150) && listOf(s, g).length === had + 1, show(listOf(s, g).slice(-2)))
  const id = idOf(s, g, NEW), row = () => { const w = windowOf(p, LIB); return w && p.inside(O, w, `saved-${id}`) }
  await write(p, LIB, 'filter', 'woke test')
  finds.check('the filter leaves only that one', await p.wait(() => show(rows(p)) === show([`saved-${id}`]), 3000), rows(p).join(', '))

  if (await p.act('clip something else') !== 'true') throw new NotReached("the clipboard can't be set")
  await p.act(`move ${middle(row()).map(Math.round).join(' ')}`); await sleep(300)
  const inRow = name => p.inside(O, row(), name)
  await p.click(middle(await p.wait(() => row() && inRow('copy'), 2000) || (() => { throw new NotReached('no copy button in its row') })()))
  const copied = ms => p.wait(async () => await p.act('clip') === SAID, ms)
  let took = await copied(500)
  // For a second after the press the button has a tick: with one the press came and the clipboard was not written, without one it never came.
  if (!took) { await p.keep('regex-copy-pressed'); took = await copied(2000) }
  finds.check('its copy button puts it on the clipboard', took, await p.act('clip'))

  await p.got()
  await p.click([row()[0] + 60, middle(row())[1]])
  await p.wait(() => p.front(), 3000)
  await sleep(1300)
  const got = await p.got()
  finds.check('a click on it: the game gets Ctrl + F, the text and Enter, once', got === `Ctrl+F paste[${SAID}] Enter`, got || 'nothing')
  finds.check('and has the keyboard', await p.front())

  await must(p, LIB)
  if (!await p.wait(row, 4000)) { await write(p, LIB, 'filter', 'woke test'); if (!await p.wait(row, 3000)) throw new NotReached(`the search isn't in the list any more: ${rows(p).join(', ')}`) }
  await p.act(`move ${middle(row()).map(Math.round).join(' ')}`)
  const bin = await p.wait(() => row() && inRow('remove'), 3000)
  if (!bin) throw new NotReached(`no bin in its row: ${names(p, LIB).join(', ')}`)
  await p.click(middle(bin))
  finds.check('its bin takes it out', await p.wait(() => !row() && !idOf(s, g, NEW), 6000))
  await p.tap(O, 'note-undo')
  finds.check('Undo brings it back', await p.wait(() => row() && idOf(s, g, NEW) === id, 6000), show(listOf(s, g).slice(-2)))
  await empty(p, LIB, 'filter')
  await shutWindow(p, LIB)
  await sleep(1000)
  const q = await ctx.again()
  await must(q, LIB)
  await write(q, LIB, 'filter', 'woke test')
  finds.check('after a restart it is there', await q.wait(() => show(rows(q)) === show([`saved-${id}`]), 4000), rows(q).join(', '))
  await empty(q, LIB, 'filter')
  await shutWindow(q, LIB)
  await q.overlay(false)
}, { covers: [] })

const arrows = part('regex-window/arrows', 60, 'In the Regex library Down goes from the filter to the first row and on over the next ones, Up goes back, and Enter sends the search it is on to the game, once.', 'The other windows whose rows go the same way: they are walked without Windows in crates/window/tests/arrows.rs.', async (p, finds, ctx, s) => {
  await must(p, LIB)
  const at = n => { const w = windowOf(p, LIB); return (w && p.inside(O, w, n)?.[1]) ?? Infinity }
  const order = () => there(p, LIB, /^(saved-\d+|folder-.+)$/).sort((a, b) => at(a) - at(b))
  if (!await p.wait(() => rows(p).length > 1, 6000)) throw new NotReached(`fewer than two searches in sight: ${names(p, LIB).join(', ')}`)
  const all = order(), to = all.findIndex((n, i) => i > 0 && i < all.length - 1 && /^saved-/.test(n))
  if (to < 0) throw new NotReached(`no search between two rows: ${all.join(', ')}`)
  const text = listOf(s, ctx.game).find(e => `saved-${e.id}` === all[to])?.text
  await tapIn(p, LIB, 'filter')
  // One further than it, then back.
  for (let i = 0; i < to + 2; i++) { await p.key('Down'); await sleep(80) }
  await p.key('Up')
  await sleep(300)
  await p.keep('arrows')
  await p.got()
  await p.key('Enter')
  await p.wait(() => p.front(), 3000)
  await sleep(1300)
  const got = await p.got()
  finds.check(`${to + 2} times Down, Up and Enter: the game gets that row's search, once`, !!text && got === `Ctrl+F paste[${text}] Enter`, `${got || 'nothing'}, wanted ${text} of ${all[to]} in ${all.join(', ')}`)
  await p.overlay(false)
}, { covers: [] })

const HOST = { 1: 'poe.re', 2: 'poe2.re' }
/** As the site has its result: the box, and the heading that gives the name. */
const BUILT = said => `<!doctype html><title>Woke test page</title><body><h1 class="page-header">Vendor Regex</h1><div class="rrb-result-text">${said}</div>`
const site = part('regex-site', 120, "The regex site opens beside the library. What it has built is saved from there with a name and folder that fit, and what only its Copy button gave too. With nothing built it says so. Close leaves the list.", 'The site is a made-up page at its own address, with the same result box.', async (p, finds, ctx, s) => {
  const g = ctx.game, form = () => has(p, LIB, 'site-form')
  await must(p, LIB)
  await tapIn(p, LIB, 'generate')
  if (!finds.check('the site opens beside the list', await spot(p, LIB, 'beside', 6000), names(p, LIB).join(', '))) return
  const page = await sitePage(p, HOST[g], BUILT(''), '/vendor')
  try {
    await p.keep('regex-site')
    const saved = async (name, said) => {
      await tapIn(p, LIB, 'site-save')
      if (!finds.check(`${name}: it asks for a name`, await p.wait(form, 4000), names(p, LIB).join(', '))) return
      await write(p, LIB, 'site-name', name)
      await p.keep(`saving ${name}`)
      await tapIn(p, LIB, 'site-confirm')
      finds.check(`${name}: it is in the settings file`, await p.wait(() => listOf(s, g).some(e => e.name === name && e.text === said && /Vendor|poe\.re|PoE 2/.test(e.category)), 7000, 150), show(listOf(s, g).slice(-2)))
      finds.check(`${name}: and the small form is gone`, await p.wait(() => !form(), 3000))
    }
    await tapIn(p, LIB, 'site-save')
    finds.check('with nothing built it says so, and saves nothing', await p.wait(() => has(p, LIB, 'note'), 3000) && !form(), names(p, LIB).join(', '))
    await page.show(BUILT('woke.*boots'), '/vendor')
    await saved('From the box', 'woke.*boots')
    await page.show('<!doctype html><title>Woke test page</title><h1>Another page</h1>')
    if (await p.act('clip woke.*gloves') !== 'true') throw new NotReached("the clipboard can't be set")
    await saved('From the clipboard', 'woke.*gloves')
    await tapIn(p, LIB, 'site-close')
    finds.check('Close shuts the site and leaves the list', await p.wait(() => !has(p, LIB, 'beside'), 3000) && has(p, LIB, 'list'), names(p, LIB).join(', '))
  } finally { page.shut() }
  await shutWindow(p, LIB)
  await p.overlay(false)
}, { covers: ['save-from-poe-re'] })

// ---- Challenges ----

/** The guide's headings with their ticks, which it keeps itself. */
const TICKS = `<!doctype html><title>Woke test guide</title><body style="height:4000px">${['Slay the first', 'Open the second', 'Find the third'].map((n, i) => `<h1 id="c${i + 1}" style="margin-bottom:900px"><span class="complete" data-challenge="${i + 1}" data-complete="no">&#9744;</span>${i + 1} ${n}</h1>`).join('')}
<script>const all = new Set(JSON.parse(localStorage.getItem('ticks') ?? '[]')); for (const e of document.querySelectorAll('.complete')) { const n = +e.dataset.challenge, put = () => { e.dataset.complete = all.has(n) ? 'yes' : 'no' }; put(); e.onclick = () => { all.has(n) ? all.delete(n) : all.add(n); localStorage.setItem('ticks', JSON.stringify([...all])); put() } }</script>`
const done = (p, s, n, of = 3) => kept(p, s, CHALLENGES, w => w.summary?.done === n && w.summary.total === of)
const rowsOf = p => there(p, CHALLENGES, /^challenge-\d+$/).map(n => +n.slice(10)).sort()
const summary = s => show(entry(s, CHALLENGES)?.summary)
const challenges = part('challenges-window', 120, "Challenges lists the guide's challenges beside the guide. A tick goes to the guide's page, which keeps it, and is counted; Done hides it, the filter finds one, a click shows its place in the guide. It holds after the window was shut and after a restart.", "The guide is a made-up page at its own address: the real one is in challenge-ticks-real. The sync with a profile needs the real site.", async (p, finds, ctx, s) => {
  await must(p, CHALLENGES)
  if (!finds.check('the guide opens beside the list', await spot(p, CHALLENGES, 'beside', 8000), names(p, CHALLENGES).join(', '))) return
  let page = await sitePage(p, GUIDE, TICKS)
  try {
    if (!finds.check("the guide's three are listed", await p.wait(() => show(rowsOf(p)) === '[1,2,3]', 8000), names(p, CHALLENGES).join(', '))) return
    await p.keep('challenges')
    await tapIn(p, CHALLENGES, 'tick-1')
    await p.act('move 5 5')
    finds.check('a tick goes to the guide, which keeps it', await p.wait(async () => (await page.keeps())?.ticks === '[1]', 4000, 150), show(await page.keeps()))
    finds.check('and is counted', await done(p, s, 1), summary(s))
    await tapIn(p, CHALLENGES, 'hide-done')
    finds.check('Done hides it', await p.wait(() => show(rowsOf(p)) === '[2,3]', 4000), show(rowsOf(p)))
    await tapIn(p, CHALLENGES, 'hide-done')
    finds.check('and shows it again', await p.wait(() => show(rowsOf(p)) === '[1,2,3]', 4000), show(rowsOf(p)))
    await write(p, CHALLENGES, 'box Filter challenges', 'second')
    finds.check('the filter leaves one', await p.wait(() => show(rowsOf(p)) === '[2]', 3000), show(rowsOf(p)))
    await empty(p, CHALLENGES, 'box Filter challenges')
    await p.wait(() => rowsOf(p).length === 3, 3000)
    const row = p.inside(O, windowOf(p, CHALLENGES), 'challenge-2')
    await p.click([row[0] + row[2] / 2, middle(row)[1]])
    finds.check('a click shows its place in the guide', await p.wait(async () => await page.js('scrollY') > 300, 3000, 150), String(await page.js('scrollY')))
    await p.keep('challenges-ticked')
    if (!await again(p, finds, CHALLENGES)) return
    // The guide is read again within two seconds.
    await sleep(2500)
    finds.check('with the tick still there and counted', rowsOf(p).length === 3 && (await page.keeps())?.ticks === '[1]' && await done(p, s, 1), `${summary(s)}; ${show(await page.keeps())}`)
    await shutWindow(p, CHALLENGES)
  } finally { page.shut() }
  await sleep(1500)
  const q = await ctx.again()
  finds.check('after a restart it is still counted', await done(q, s, 1), summary(s))
  await must(q, CHALLENGES)
  page = await sitePage(q, GUIDE, TICKS)
  try {
    finds.check('and the guide still has it', (await page.keeps())?.ticks === '[1]', show(await page.keeps()))
    await q.wait(() => rowsOf(q).length === 3, 6000)
    await tapIn(q, CHALLENGES, 'tick-1')
    finds.check('a second click takes the tick off', await done(q, s, 0), summary(s))
  } finally { page.shut() }
  await shutWindow(q, CHALLENGES)
  await q.overlay(false)
}, { covers: [] })

/** The folder of today's app as each start found it. */
const was = new Map()
const broughtOver = part('challenge-ticks', 90, "Ticks made by hand in today's app are in the guide at its first opening here, and are counted. Nothing in the folder of today's app was changed.", 'The guide is a made-up page at its own address: whether the real one keeps its ticks the same way is in challenge-ticks-real.', async (p, finds, ctx, s) => {
  finds.check('the log says they are ready', s.log.some(l => l.includes(`saved on ${GUIDE}: `)), s.log.filter(l => /saved on/.test(l)).join(' | '))
  await must(p, CHALLENGES)
  const page = await sitePage(p, GUIDE, TICKS)
  try {
    finds.check('the guide has both ticks', (await page.keeps())?.ticks === '[1,3]', show(await page.keeps()))
    finds.check('and they are counted', await done(p, s, 2), summary(s))
    finds.check('nothing of a login came with them', !show(await page.keeps()).includes('MADE-UP-SECRET'))
    await p.keep('ticks-of-today')
  } finally { page.shut() }
  untouched(finds, 'after it', was.get(s.kept), old(s.user))
  await shutWindow(p, CHALLENGES)
  await p.overlay(false)
}, { covers: [] })

const real = part('challenge-ticks-real', 200, "The real guide keeps a tick in its page's own storage, and exactly that, put into a made-up folder of today's app, gives the tick back at a first start here.", 'That Guy\'s own folder has it so: no real folder is read.', async (p, finds, ctx, s) => {
  await must(p, CHALLENGES)
  let page = await sitePage(p, GUIDE), n, ticked, total
  try {
    if (!finds.check("the real guide's challenges are listed", await p.wait(() => rowsOf(p).length > 5, 20000, 300), names(p, CHALLENGES).join(', '))) return
    await p.keep('real-guide')
    n = there(p, CHALLENGES, /^tick-\d+$/)[1]
    const before = await page.keeps()
    await tapIn(p, CHALLENGES, n)
    if (!finds.check('a tick is counted', await kept(p, s, CHALLENGES, w => w.summary?.done === 1), summary(s))) return
    total = entry(s, CHALLENGES).summary.total
    await sleep(1000)
    const now = await page.keeps(), news = Object.keys(now).filter(k => now[k] !== before[k])
    const else_ = await page.js("(async () => ({ databases: (await indexedDB.databases?.() ?? []).map(d => d.name), cookies: document.cookie.split(';').map(c => c.split('=')[0].trim()).filter(Boolean) }))()")
    if (!finds.check(`the guide keeps it in its page's own storage${news.length ? `, under ${news.join(', ')}` : ''}`, news.length, `there: ${Object.keys(now).join(', ') || 'nothing'}; besides: ${show(else_)}`)) return
    ticked = Object.fromEntries(news.map(k => [k, now[k]]))
    finds.check('and in few enough letters to bring along', show(ticked).length < 20000, `${show(ticked).length} letters`)
    // Off again, and forgotten here: only what comes from the other folder can bring it back.
    await tapIn(p, CHALLENGES, n)
    if (!await kept(p, s, CHALLENGES, w => w.summary?.done === 0)) throw new NotReached("the tick doesn't come off again")
    await page.js("localStorage.clear(); location.href = 'about:blank'; 0")
  } finally { page.shut() }
  await shutWindow(p, CHALLENGES)
  await sleep(1500)
  const q = await ctx.again({ before: (kept, user) => { fs.rmSync(path.join(kept, 'challenge-guide.json'), { force: true }); onSite(user, GUIDE, ticked) } })
  await must(q, CHALLENGES)
  page = await sitePage(q, GUIDE)
  try {
    await q.wait(() => rowsOf(q).length > 5, 20000, 300)
    finds.check("the tick of today's app is in the real guide", await done(q, s, 1, total), `${summary(s)}; ${show(Object.keys(await page.keeps()))}`)
    await q.keep('real-guide-ticked')
  } finally { page.shut() }
  await shutWindow(q, CHALLENGES)
  await q.overlay(false)
}, { covers: [], live: true, sites: [GUIDE] })

// ---- Scrying ----

const scrying = part('scrying-window', 120, "Scrying lists the maps with the saved cards' prices. A click shows a map's cards, and Pays back sorts another way. Price looks its orb up once, and both choices are there after a restart.", "What the numbers say: the tests hold them against today's app. The orbs' real prices: the trade site is never asked.", async (p, finds, ctx, s) => {
  const maps = q => inBox(q, windowOf(q, SCRYING)).filter(a => a[0].startsWith('map-')).map(a => a[0].slice(4)), open = q => there(q, SCRYING, /^detail-/)[0]?.slice(7)
  await must(p, SCRYING)
  if (!finds.check('it lists maps', await p.wait(() => maps(p).length > 5, 10000), names(p, SCRYING).join(', '))) return
  finds.check('and one is open with its cards', open(p) && there(p, SCRYING, /^card-/).length > 0, names(p, SCRYING).join(', '))
  await p.keep('scrying')
  const first = open(p), other = maps(p).find(m => m !== first)
  await tapIn(p, SCRYING, `map-${other}`)
  finds.check('a click on another shows that one', await p.wait(() => open(p) === other, 4000), `${other}, open is ${open(p)}`)
  finds.check('and it is saved', await kept(p, s, SCRYING, w => w.selected === other), String(entry(s, SCRYING)?.selected))
  const sort = await spot(p, SCRYING, 'sort')
  if (!sort) throw new NotReached(`no way to sort: ${names(p, SCRYING).join(', ')}`)
  await p.click([sort[0] + sort[2] - 20, middle(sort)[1]])
  finds.check('Pays back is picked and saved', await kept(p, s, SCRYING, w => w.sort === 'payback'), String(entry(s, SCRYING)?.sort))
  if (has(p, SCRYING, 'orb-price')) {
    await tapIn(p, SCRYING, 'orb-price')
    finds.check('Price looks its orb up', await p.wait(() => has(p, SCRYING, 'orb'), 25000), names(p, SCRYING).join(', '))
    finds.check('and says how many are on trade', has(p, SCRYING, 'on-trade'), wordsIn(p, windowOf(p, SCRYING)).join(', '))
    finds.check('with that map still open', open(p) === other, String(open(p)))
  } else finds.unproven('this map has a price of its own already, so none is looked up')
  await p.act('move 5 5'); await sleep(400)
  await p.keep('scrying-orb')
  if (!await again(p, finds, SCRYING)) return
  finds.check('with the same map', await p.wait(() => open(p) === other, 5000), String(open(p)))
  const order = show(maps(p))
  await shutWindow(p, SCRYING)
  await sleep(1000)
  const q = await ctx.again()
  await must(q, SCRYING)
  finds.check('after a restart too, sorted the same way', await q.wait(() => open(q) === other && show(maps(q)) === order, 8000), `${open(q)}: ${show(maps(q))}, before ${order}`)
  await shutWindow(q, SCRYING)
  await q.overlay(false)
}, { covers: [] })

// ---- the starts ----

const change = c => {
  c.woke.hints = without
  for (const t of Object.keys(NAME)) wants(c, t, { anchor: { pos: 'tl', x: 14, y: 8 } })
}
const area = (name, parts, more = {}) => ({ name, page: true, start: 60000, parts, open: start(ctx => ({ run: 'tools', title: `Woke small tools ${ctx.game}`, saved: true, page: false, change })), ...more })
/** The first start of a player who had today's app, as it's in parts/import.mjs. */
const first = (name, ticks, part) => area(name, [part], { games: [1], open: start(ctx => ({ run: 'import', saved: true, page: false, before: (kept, user) => { today(ctx, user, newer(ctx)); if (ticks) onSite(user, GUIDE, { ticks }); was.set(kept, sums(old(user))) } })) })
export default [
  area('mechanics-window', [mechanics]), area('mechanics-betrayal', [betrayal], { games: [1] }),
  area('regex-window', [regex, arrows]), area('regex-site', [site]),
  area('challenges-window', [challenges], { games: [1] }), first('challenge-ticks', '[1,3]', broughtOver), first('challenge-ticks-real', null, real),
  area('scrying-window', [scrying], { games: [1] })
]
