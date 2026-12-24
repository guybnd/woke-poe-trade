// The loot filter in the made-up user's own game folder, the app started as a player does: what it warns of,
// its page in Settings, and the sounds it puts beside the filter. How to write one: ../WRITING-PARTS.md.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { real } from '../safe.mjs'
import { sleep } from '../session.mjs'
import { whole, withFilter } from './loot-filter.mjs'
import { IN, TOP, config, files, page, saved, seen, show, turn, within, without } from './settings-page.mjs'

const NAME = 'Loot filter (woke)', FILE = `${NAME}.filter`, LINE = `paste[/itemfilter ${NAME}]`
const home = (user, game) => path.join(user, 'Documents/My Games', game === 2 ? 'Path of Exile 2' : 'Path of Exile')
const bytes = f => { try { return fs.readFileSync(f) } catch { return null } }
const same = (f, was) => !!was && !!bytes(f)?.equals(was)
const size = f => { const b = bytes(f); return b ? `${b.length} bytes` : 'no file' }
/** The filter picked in the made-up game's options, and the one it says it loaded last. */
const picks = (user, game, name, loaded = name) => fs.writeFileSync(path.join(home(user, game), game === 2 ? 'poe2_production_Config.ini' : 'production_Config.ini'), `[UI]\r\nitem_filter=${name}\r\nitem_filter_loaded_successfully=${loaded}\r\n`)

const area = (name, one, { change, before, ...more } = {}) => ({
  name, page: true, start: 60000, parts: [one],
  open: start(ctx => ({
    run: 'filter-in-game', title: `Woke filter ${ctx.game}`, page: false, saved: true,
    change: c => { c.woke.hints = without; withFilter(c); change?.(c, ctx.game) },
    before: (kept, user) => { fs.mkdirSync(home(user, ctx.game), { recursive: true }); before?.(kept, user, ctx) },
    ...more
  }))
})

// ---- its window ----

async function open (p) {
  if (!p.place('overlay', 'loot-filter')) await p.key('Alt+Shift+F')
  if (!await p.at('overlay', 'loot-filter', 8000)) throw new NotReached("the filter's window didn't open by its key")
  if (!await p.at('overlay', 'ladder', 20000)) throw new NotReached("the filter wasn't read in 20 s")
  await sleep(700)
  if (p.place('overlay', 'tour-done')) { await p.tap('overlay', 'tour-done'); await p.gone('overlay', 'tour-done') }
}
async function shut (p) {
  if (!p.place('overlay', 'loot-filter')) { await p.overlay(true); await p.at('overlay', 'loot-filter', 1200) }
  if (p.place('overlay', 'loot-filter')) { await p.tap('overlay', 'close'); await p.gone('overlay', 'loot-filter') }
  await p.overlay(false)
}
/** All the game is sent for that long: a second time would come late. */
async function sent (p, ms = 3500) {
  let all = ''
  for (const end = Date.now() + ms; Date.now() < end; await sleep(150)) all += ` ${await p.got()}`
  return all.trim().replace(/ +/g, ' ')
}
const once = got => got.split('paste[').length === 2 && got.includes(LINE)
/** Save, in the open window, until the whole filter is in this folder; and its steps done, if they show. */
async function save (p, folder) {
  const file = path.join(folder, FILE)
  await p.tap('overlay', 'save')
  if (!await p.wait(() => whole(file), 30000, 200)) return false
  if (await p.at('overlay', 'new-file', 4000)) await p.tap('overlay', 'done')
  return true
}
const bars = p => p.places('overlay', 'words').flatMap(w => (w[0].startsWith('bar: ') ? [w[0].slice(5)] : []))

// ---- the warnings ----

const TOWN = { 1: '1_1_town', 2: 'G1_town' }
let seed = 5000
/** The app reads the game's settings again in town. */
const town = (ctx, s) => ctx.logged(s.kept, ctx.game, [`Generating level 1 area "${TOWN[ctx.game]}" with seed ${++seed}`])
/** The card of its icon while you play: its words, or none with no icon there. */
async function card (p) {
  const icon = p.place('dock', 'icon loot-filter')
  if (!icon) return []
  await p.act(`move ${middle(icon).map(Math.round).join(' ')}`)
  const b = await p.wait(() => p.place('dock', 'card loot-filter'), 3000)
  await sleep(500)
  // The dock's cards tell their words with the overlay's.
  return b ? p.places('overlay', 'words').filter(w => within(b, w[1])).map(w => w[0]) : []
}
const away = async p => { await p.act('move 5 5'); await p.wait(() => !p.place('dock', 'card loot-filter'), 3000) }
/** Rests on the icon until its card says that: the app reads the game's settings a moment after the town. */
async function warns (p, says) {
  let all = []
  for (const end = Date.now() + 12000; Date.now() < end; await sleep(400)) {
    all = await card(p)
    if (all.some(w => w.includes(says))) return { ok: true, all }
    await away(p)
  }
  return { ok: false, all }
}
const FAILED = "The game couldn't load your filter", OTHER = "Somebody else's", USES = `The game is using "${OTHER}.filter"`, INSTEAD = `it's using "${OTHER}.filter"`, OUTSIDE = 'Your filter file was changed outside this app'

const warnings = part('filter-warnings', 240, "The filter's icon and window warn that the game couldn't load the filter, and that it uses another one, which Use mine in game puts right. A file changed from outside is told in the window and left as it is.", "The toolbar's icon says nothing of a file changed from outside, as in today's app: that picture is of the window.", async (p, finds, ctx, s) => {
  const folder = home(s.user, ctx.game), file = path.join(folder, FILE)
  await p.filters(folder)
  await open(p)
  if (!await save(p, folder)) throw new NotReached(`the first save made no whole filter: ${size(file)}`)
  await sent(p)
  await shut(p)
  town(ctx, s)
  await sleep(2500)
  const calm = await card(p)
  finds.check('with the game on this filter it warns of nothing', !calm.some(w => w.includes(FAILED) || w.includes('The game is using')), calm.join(' | '))
  await away(p)

  picks(s.user, ctx.game, FILE, '')
  town(ctx, s)
  let w = await warns(p, FAILED)
  finds.check("one the game couldn't load is told on its icon", w.ok, w.all.join(' | ') || 'no card')
  await p.keep('not-loaded')
  await away(p)
  await open(p)
  finds.check('and in the window', await p.wait(() => bars(p).some(b => b.startsWith(FAILED)), 4000), bars(p).join(' | '))
  await p.keep('not-loaded-window')
  await shut(p)

  picks(s.user, ctx.game, `${OTHER}.filter`)
  town(ctx, s)
  w = await warns(p, USES)
  finds.check('another filter picked in the game is told on its icon', w.ok, w.all.join(' | ') || 'no card')
  finds.check('and the first warning is gone', !w.all.some(x => x.includes(FAILED)), w.all.join(' | '))
  await p.keep('another')
  await away(p)
  await open(p)
  finds.check('and in the window', await p.wait(() => bars(p).some(b => b.includes(INSTEAD)), 4000), bars(p).join(' | '))
  await p.keep('another-window')
  await p.got()
  if (finds.check('with a button for it', await p.at('overlay', 'use-mine', 2000))) {
    await p.tap('overlay', 'use-mine')
    const got = await sent(p)
    finds.check('which has the game load this one, once', once(got), got)
    await open(p)
    finds.check('and the warning goes', await p.wait(() => !bars(p).some(b => b.includes(INSTEAD)), 4000), bars(p).join(' | '))
  }
  await shut(p)

  let mine
  const q = await ctx.again({ before: (_, user) => {
    picks(user, ctx.game, FILE)
    fs.appendFileSync(file, '\r\n# a line of my own\r\n')
    mine = bytes(file)
  } })
  await q.filters(folder)
  await open(q)
  finds.check('a file changed from outside is told in the window', await q.wait(() => bars(q).some(b => b.startsWith(OUTSIDE)), 6000), bars(q).join(' | '))
  await q.keep('changed-outside')
  await shut(q)
  town(ctx, s)
  await sleep(6000)
  finds.check('and is left as it is', same(file, mine), `${mine.length} bytes, now ${size(file)}`)
})

// ---- its page in Settings ----

const FOLDER = 'input[placeholder^="Documents"]', RELOAD = 'After saving, type'
/** The folder in the settings for this game: each game has its own. */
const folderIn = (c, game) => {
  const w = c.widgets.find(w => w.wmType === 'woke-loot-filter'), id = `poe${game}`
  return ((w.fieldsGame ?? 'poe1') === id ? w : w.byGame?.[id])?.folder ?? ''
}
const settingsPage = part('filter-settings-page', 240, 'With another folder on the Loot filter page of Settings and the reload switched on, both are in config.json, the next save goes there and has the game read it once, and the file in the old folder stays as it was.', 'The folder is put in the box in one go, as pasted: typed letter by letter each part of it would be a folder for a moment.', async (p, finds, ctx, s) => {
  const folder = home(s.user, ctx.game), other = path.join(s.user, 'Documents', 'Filters of mine')
  await p.filters(folder)
  await p.got()
  await open(p)
  if (!await save(p, folder)) throw new NotReached(`the first save made no whole filter: ${size(path.join(folder, FILE))}`)
  let got = await sent(p)
  finds.check('with the reload off a save types nothing', !got, got)
  await shut(p)
  const was = bytes(path.join(folder, FILE))

  await page(p, 'Loot filter editor')
  await seen(p, FOLDER)
  await p.js(`(() => { const e = ${TOP}.querySelector(${show(FOLDER)}); e.focus(); e.value = ${show(other)}; e.dispatchEvent(new Event('input', { bubbles: true })) })()`)
  // Its switches have no names: the one with these words is marked, to be found again.
  await seen(p, 'button.w-toggle', RELOAD)
  await p.js(`[...${TOP}.querySelectorAll('button.w-toggle')].find(e => e.textContent.includes(${show(RELOAD)})).dataset.test = 'reload'`)
  finds.check('the reload switch goes on', await turn(p, '[data-test="reload"]', true))
  await p.keep('page')
  const wrote = await saved(files(p, s), c => real(folderIn(c, ctx.game) || '.') === real(other) && c.widgets.find(w => w.wmType === 'woke-loot-filter').reloadViaChat === true)
  if (!finds.check('config.json has both', wrote, show({ folder: folderIn(config(s), ctx.game) }))) return
  // The app itself has to say it saves there before anything is saved.
  await p.wait(() => p.session.filters && real(p.session.filters) === real(other), 6000)
  await p.filters(other)
  await p.press('button[title="Close"]', IN)
  await p.overlay(false)

  await p.got()
  await open(p)
  if (!finds.check('the next save goes to the new folder', await save(p, other), size(path.join(other, FILE)))) return
  got = await sent(p)
  finds.check('and the line that loads it is typed once', once(got), got)
  finds.check('the file in the old folder is unchanged', same(path.join(folder, FILE), was), `${was.length} bytes, now ${size(path.join(folder, FILE))}`)
  await p.keep('saved')
  await shut(p)
})

// ---- the sounds ----

const PACK = ['2currency.mp3', '6veryvaluable.mp3'], THERE = Buffer.from('a sound of my own, of the same name')
/** The app's own sounds, wherever under its files they are. */
function packs (repo) {
  const all = path.join(repo, 'renderer/public/sounds'), dir = fs.readdirSync(all).map(d => path.join(all, d)).find(d => fs.existsSync(path.join(d, PACK[0])))
  if (!dir) throw new NotReached(`no sounds of the app under ${all}`)
  return dir
}
const look = (id, tier, sound) => ({ id, type: 'woke->currency', kind: 'style', tier, patch: { sound: { id: sound, volume: 200 } } })
const sounds = part('sound-packs', 120, "A save puts the app's sounds the filter plays beside it, whole, before the game reads it, and leaves a file of that name that was there.", "Both sounds are put on two steps of currency in the filter's settings, not picked by hand. Nothing here hears them.", async (p, finds, ctx, s) => {
  const folder = home(s.user, ctx.game), [there, missing] = PACK.map(f => path.join(folder, f)), pack = packs(ctx.repo)
  await p.filters(folder)
  await open(p)
  finds.check('before the save nothing is put there', !bytes(missing) && !bytes(path.join(folder, FILE)), fs.readdirSync(folder).join(', '))
  if (!await save(p, folder)) throw new NotReached(`the save made no whole filter: ${size(path.join(folder, FILE))}`)
  await sent(p)
  await p.keep('saved')
  await shut(p)
  const played = [...new Set([...whole(path.join(folder, FILE)).matchAll(/^\s*CustomAlertSound(?:Optional)? "([^"]+)"/gm)].map(m => m[1]))]
  if (!PACK.every(f => played.includes(f))) throw new NotReached(`the filter plays ${played.join(', ') || 'no file'}, not the two put on it`)
  finds.check('the missing sound is beside it, whole', same(missing, bytes(path.join(pack, PACK[1]))), size(missing))
  finds.check('the file that was there is unchanged', same(there, THERE), size(there))
  const own = played.filter(f => fs.existsSync(path.join(pack, f)))
  finds.check('every sound of the app that it plays is there', own.every(f => bytes(path.join(folder, f))), `it plays ${played.join(', ')}; there: ${fs.readdirSync(folder).join(', ')}`)
  const more = fs.readdirSync(folder).filter(f => f.endsWith('.mp3') && !played.includes(f))
  finds.check('and none that it does not', !more.length, more.join(', '))
})

export default [
  area('filter-warnings', warnings, { before: (_, user, { game }) => picks(user, game, FILE) }),
  area('filter-settings-page', settingsPage, {
    page: true,
    change: c => { c.widgets.find(w => w.wmType === 'woke-loot-filter').reloadViaChat = false },
    before: (_, user) => fs.mkdirSync(path.join(user, 'Documents', 'Filters of mine'), { recursive: true })
  }),
  area('sound-packs', sounds, {
    before: (kept, user, { game }) => {
      fs.writeFileSync(path.join(home(user, game), PACK[0]), THERE)
      const dir = path.join(kept, 'loot', `poe${game}`)
      fs.mkdirSync(dir, { recursive: true })
      fs.writeFileSync(path.join(dir, 'settings.json'), JSON.stringify({ ownBase: true, presets: { currency: { on: true }, weights: { on: true } }, edits: [look(1, 's5', PACK[0]), look(2, 's4', PACK[1])] }))
    }
  })
]
