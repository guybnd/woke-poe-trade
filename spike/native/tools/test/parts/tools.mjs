// The tools on the real screen: only what needs Windows itself. One start a game, some 25 seconds each.
// What a tool's window shows and does is tested off the screen, in its own crate: add new tests there, not here.
import fs from 'node:fs'
import path from 'node:path'
import { middle, part, start } from '../player.mjs'
import { NotReached } from '../runner.mjs'
import { Picture } from '../png.mjs'
import { sleep } from '../session.mjs'

const O = 'overlay', FILTER = 'Loot filter (woke)'
const SCAN = {
  1: { type: 'woke-essence-scan', key: 'Alt+V', topic: 'essence-scan', prop: 'hotkey', png: 'essence-real-25' },
  2: { type: 'woke-runeshape-scan', key: 'Alt+Q', topic: 'runeshape-scan', prop: 'scanHotkey', png: 'runeshape-combos-1080p', mouse: '1400 900' }
}

/** A new player's settings with the loot filter's keys and the pin key. The scan is on and was never used. */
function settings (c, game) {
  // A new player has it off: what was copied is put back only for who wants that.
  c.restoreClipboard = true
  c.woke.hints = { done: ['price-check-tour', 'loot-filter-tour'] }
  c.widgets = c.widgets.filter(w => w.wmType !== SCAN[game].type)
  c.widgets.find(w => w.wmType === 'price-check').wokePinKey = 'Ctrl + P'
  c.widgets.push({
    wmId: 90, wmType: 'woke-loot-filter', wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 10, y: 12 },
    sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F', reloadHotkey: 'Alt + L', stricterHotkey: 'Alt + BracketRight', looserHotkey: 'Alt + BracketLeft',
    reloadViaChat: true, reloadWhenSafe: true, folder: ''
  })
}
/** Where the made-up user's game keeps its filters: the app finds it by itself. */
const gameFolder = (kept, game) => path.join(kept, 'user/Documents/My Games', game === 2 ? 'Path of Exile 2' : 'Path of Exile')
const size = file => (fs.existsSync(file) ? `${fs.statSync(file).size} bytes` : 'no file')
/** A filter of ours with all of it there, from its first line to its last rule. */
function whole (file) {
  if (!fs.existsSync(file)) return false
  const t = fs.readFileSync(file, 'utf8'), last = t.slice(t.lastIndexOf('\nShow'))
  return /^# WOKE-LOOT-FILTER-EDITOR\r?\n/.test(t) && (t.match(/^(Show|Hide)\b/gm)?.length ?? 0) > 1000 && last.includes('$type->woke->rest $tier->unknown') && /SetBackgroundColor 100 0 100 255\s*$/.test(last)
}
/** All the game is sent for that long: a second time would come late. */
async function sent (p, ms) {
  let all = ''
  for (const end = Date.now() + ms; Date.now() < end; await sleep(150)) all += ` ${await p.got()}`
  return all.trim().replace(/ +/g, ' ')
}

const check = part('price-check-window', 40, "The check key over an item opens the price check with listings, the clipboard is put back for who wants that, Escape goes back to the game, and a pinned check stays over the game until its key. The game gets only the copy.", 'What the window says and does: the tests of crates/panel.', async (p, finds, ctx) => {
  const { w, h } = ctx.screen
  if (await p.act('clip MINE') !== 'true') throw new NotReached("the clipboard doesn't take what is put there")
  await p.item(ctx.game === 2 ? 'poe2/RareRingResLife.txt' : 'items/rare-body-armour-tiers.txt')
  await p.act(`move ${Math.round(w * 0.8)} ${Math.round(h * 0.55)}`)
  await p.got()
  p.mark()
  await p.key('Ctrl+D')
  if (!finds.check('the check key opens the window', await p.at(O, 'close', 6000))) return
  finds.check('the item was read', p.said('check: copied'))
  // Where Windows says no at first, the app asks again.
  const open = performance.now(), has = await p.wait(async () => !await p.front(), 1000)
  finds.note(has ? `the overlay had the keyboard ${Math.round(performance.now() - open)} ms after its window was seen` : "the overlay didn't have the keyboard a second after its window was seen")
  finds.check('the overlay has the keyboard within a second', has)
  finds.check('the clipboard is as it was', await p.wait(async () => await p.act('clip') === 'MINE', 2000), `${(await p.act('clip')).length} characters`)
  // Some items list at once, others wait for Search.
  if (!await p.at(O, 'listing-0', 1000) && p.place(O, 'search')) await p.tap(O, 'search')
  finds.check('its listings come', await p.at(O, 'listing-0', 8000))
  await p.key('Escape')
  finds.check('Escape shuts it', await p.gone(O, 'close'))
  finds.check('and the game is in front', await p.wait(() => p.front(), 2000))
  await p.key('Ctrl+D')
  if (!finds.check('it opens again', await p.at(O, 'close', 6000))) return
  // The pin key is the window's own: pressed 40 ms after it opened, before the keyboard was there, it once pinned nothing.
  finds.check('and has the keyboard again within a second', await p.wait(async () => !await p.front(), 1000))
  const got = await p.got()
  finds.check('the game got only the copy', got.includes('Ctrl+C') && got.split(' ').every(k => !k || k === 'Ctrl+C'), got)
  await p.key('Ctrl+P')
  await sleep(300)
  await p.act(`move ${Math.round(w / 2)} ${h - 4}`)
  await sleep(300)
  await p.key('Escape')
  finds.check('pinned, Escape gives the game the keyboard', await p.wait(() => p.front(), 2000))
  await p.act(`click ${Math.round(w / 2)} ${h - 40}`)
  await sleep(500)
  finds.check('and the window stays, also after a click beside it', p.place(O, 'close'))
  await p.key('Ctrl+P')
  finds.check('the pin key again, in the game, shuts it', await p.gone(O, 'close'))
})

const filter = part('filter-first-save', 60, "The loot filter's key opens its window. The first Save writes the whole filter to the made-up game's folder, and only after \"I've done it\" the line that loads it is typed into the game, once.", 'What the real game makes of the file. All else of the filter: the tests of crates/filter-ui and crates/loot.', async (p, finds, ctx, s) => {
  // Asked before the save: any other folder than this start's own ends the whole run.
  const file = path.join(await p.filters(gameFolder(s.kept, ctx.game)), `${FILTER}.filter`)
  if (fs.existsSync(file)) throw new NotReached('a filter was there before the first save')
  await p.got()
  await p.key('Alt+Shift+F')
  if (!finds.check('its key opens the window', await p.at(O, 'loot-filter', 8000))) return
  if (!finds.check('the filter is read', await p.at(O, 'ladder', 20000))) return
  await sleep(700)
  finds.check('opening it writes nothing', !fs.existsSync(file), size(file))
  await p.tap(O, 'save')
  if (!finds.check('Save writes the whole filter', await p.wait(() => whole(file), 30000, 200), size(file))) return
  if (!finds.check('the steps for a new file show', await p.at(O, 'new-file', 5000))) return
  const early = await sent(p, 1000)
  finds.check('nothing is typed before they are done', !early, early)
  await p.tap(O, 'done')
  const got = await sent(p, 2500)
  finds.check('then the line is typed, once', got.split('paste[').length === 2 && got.includes(`paste[/itemfilter ${FILTER}]`), got)
  // The runner's tidying leaves the filter's window alone.
  if (!p.place(O, 'loot-filter')) await p.overlay(true)
  if (await p.at(O, 'loot-filter', 1200)) { await p.tap(O, 'close'); finds.check('its cross shuts it', await p.gone(O, 'loot-filter')) }
  await p.overlay(false)
}, { covers: [] })

/**
 * At rest: ms of processor time in ten seconds, and MB of memory of its own, all processes of the app together. Measured on
 * GitHub's machines (see README.md) with room above it. Raise one only for something that is worth it to a player.
 */
export const REST = { ms: 60, mb: 100 }
/** The app's line of a stretch at rest, by `WOKE_WAKES` (crates/app/src/wakes.rs), or null. By cycles: Windows' own clock counts in steps of 15.6 ms. */
export const atRest = line => { const m = /app: wakes in (\d+) s: \d+ ms, by cycles ([\d.]+) \((.*)$/.exec(line ?? ''); return m && { seconds: +m[1], ms: +m[2], by: m[3] } }
const idle = part('idle-over-the-game', 60, 'With the price check and the loot filter used and shut, the app sits still over the game: in ten seconds it takes next to no processor time, and its memory is within its limit.', "Animations, and memory that grows over hours. Nor how much a tool takes while it's open.", async (p, finds, ctx, s) => {
  await p.overlay(false)
  await p.act('move 5 5')
  if (!await p.front()) throw new NotReached("the game isn't in front")
  const lines = () => s.log.filter(l => atRest(l)), from = lines().length
  // The stretch that is under way began before this. One with too much is looked at once more: waste goes on, a slow moment doesn't.
  let rest = null
  for (const n of [2, 3]) {
    if (!await p.wait(() => lines().length >= from + n, 25000, 500)) throw new NotReached("the app didn't write what it took")
    rest = atRest(lines()[from + n - 1])
    finds.note(`at rest it took ${rest.ms} ms in ${rest.seconds} s`)
    if (rest.ms <= REST.ms) break
  }
  finds.check(`it takes ${REST.ms} ms or less in ${rest.seconds} s`, rest.ms <= REST.ms, `${rest.ms} ms: ${rest.by}`)
  const mb = Number((await p.act('memory')).split(' ')[1])
  if (!(mb > 0)) throw new NotReached('no memory was read')
  finds.note(`at rest it holds ${mb} MB`)
  finds.check(`it holds ${REST.mb} MB or less`, mb <= REST.mb, `${mb} MB`)
  finds.check('and the game is still in front', await p.front())
}, { covers: [] })

// Last: its picture stays the game's from then on.
const scan = part('scan-key-from-the-start', 30, "A scan that is on and was never used has its key: Essence scan in PoE 1, Expedition Solver in PoE 2. The key reads what the game shows, and the game doesn't get it.", 'What is read off a picture: the tests of crates/screen and crates/reads.', async (p, finds, ctx, s) => {
  const { type, key, topic, prop, png, mouse } = SCAN[ctx.game], screens = path.join(ctx.repo, 'testing/fixtures/screens')
  const entries = () => { try { return JSON.parse(fs.readFileSync(path.join(s.kept, 'apt-data/config.json'), 'utf8')).widgets.filter(w => w.wmType === type) } catch { return [] } }
  finds.check('its entry is saved, once, with its key', await p.wait(() => entries().length === 1 && entries()[0][prop] === key.replace('+', ' + '), 7000, 150), JSON.stringify(entries()))
  await p.overlay(false)
  // PoE 1's was taken at 2560x1440, and a machine of GitHub's has 1920x1080: the game draws all of it as much smaller there.
  const { w, h } = ctx.screen, whole = path.join(screens, `${png}.png`), big = Picture.read(whole), k = Math.min(1, w / big.w, h / big.h), fits = k < 1 ? path.join(s.kept, 'shots/fits.png') : whole
  if (k < 1) big.shrunk(Math.round(big.w * k), Math.round(big.h * k)).write(fits)
  const told = await p.act(`scene ${fits}`)
  if (told.startsWith('none')) throw new NotReached(`the picture can't be the game: ${told.slice(6)}`)
  const at = () => { const { x, y } = JSON.parse(fs.readFileSync(path.join(screens, `${png}.json`), 'utf8')).cursor; return `${Math.round(x * k)} ${Math.round(y * k)}` }
  await p.act(`move ${mouse ?? at()}`)
  await p.got()
  p.mark()
  await p.key(key)
  finds.check(`${key} reads the screen`, await p.wait(() => p.said(`marks read ${topic} `), 6000))
  const got = await p.got()
  finds.check("the key is not the game's, which stays in front", !got.includes(key.at(-1)) && await p.front(), got)
}, { covers: [] })

export default [{
  name: 'tools', page: true, start: 60000,
  // Every answer is a saved one, so a check may search by itself, as a player's does.
  open: start(({ game }) => ({
    run: 'check', title: `Woke tools ${game}`, saved: true, change: c => settings(c, game), env: { WOKE_NO_SEARCH: undefined, WOKE_WAKES: '10' },
    before: kept => fs.mkdirSync(gameFolder(kept, game), { recursive: true })
  })),
  parts: [check, filter, idle, scan]
}]
