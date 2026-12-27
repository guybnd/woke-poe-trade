// What only a player's own start has: the note that it's ready, Windows' notes by the clock, a second
// start, what comes after a crash, the notices over the game, newer items, and which window is the game's.
// The app goes by the game's own window name here, which the stand-in has. How to write one: ../WRITING-PARTS.md.
import crypto from 'node:crypto'
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { sleep } from '../session.mjs'
import { ask, button, check, config, files, names, of, page, press, saved, show, shut, up, valueOf, without, write } from './settings-page.mjs'
import { openSearch } from './ctrl-space.mjs'

const json = file => { try { return JSON.parse(fs.readFileSync(file, 'utf8')) } catch { return null } }
export const GAME = { 1: 'Path of Exile', 2: 'Path of Exile 2' }
/** `change` gets the settings and the game. */
const area = (name, parts, more = {}) => ({
  name: `desktop-${name}`, page: true, start: 60000, parts, ...(more.games ? { games: more.games } : {}),
  open: start(ctx => ({ run: 'desktop', saved: true, change: c => { c.woke.hints = without; more.change?.(c, ctx.game) }, env: more.env, prefs: more.prefs ?? {}, before: (kept, user) => more.before?.(kept, user, ctx) }))
})
/** The log of this start: a session begun again has that of the ones before it too. */
const run = s => s.log.slice(s.log.lastIndexOf('## the app is started again') + 1)
/** The app's own notes by the clock, in the log by their title: Windows draws them, and nothing here may see its screen. */
const clock = (s, title) => run(s).filter(l => l.endsWith(`app: by the clock: ${title}`)).length
/** The log says that this very window was found: one name begins with the other. */
const found = (p, from, title) => p.session.log.slice(from).some(l => l.endsWith(`app: game: ${title}`))
const upAgain = p => p.wait(() => p.said('ready'), 60000)

// ---- which window is the game's ----

export async function leave (p) {
  await p.overlay(false)
  if (await p.act('leave') !== 'true') throw new NotReached("the stand-in's window didn't shut")
  await sleep(1500)
}
/** The stand-in opens with this title. Whether the app takes it for the game, and is ready. */
export async function enter (p, title, ms = 8000) {
  const from = p.session.log.length
  p.mark()
  if (await p.act(`enter ${title}`) !== 'true') throw new NotReached(`the stand-in didn't open as ${title}`)
  return !!await p.wait(() => found(p, from, title), ms) && !!await p.wait(() => p.said('ready'), 30000)
}
const GAMES = of('Game')
const gameChoice = part('game-choice', 200, 'With the other game picked on Install & updates only its window is taken for the game; on Auto the first one is again.', "The segment shows only with the experimental switch on, as in today's app, so it's on here.", async (p, finds, ctx, s) => {
  const mine = ctx.game, other = 3 - mine, small = () => json(path.join(s.kept, 'apt-data/woke-app.json'))?.game
  const pick = async (word, id) => {
    await page(p, 'Install & updates')
    await press(p, GAMES, word)
    const ok = await p.wait(() => small() === id, 4000)
    finds.check(`${word} is picked and written down`, ok, small())
    return ok
  }
  if (!await pick(`PoE ${other}`, `poe${other}`)) return
  await p.keep('picked')
  await leave(p)
  if (!finds.check(`the window of PoE ${other} is taken for the game`, await enter(p, GAME[other]))) return
  await leave(p)
  finds.check(`the window of PoE ${mine} is not`, !await enter(p, GAME[mine], 6000))
  await leave(p)
  if (!await enter(p, GAME[other])) throw new NotReached(`PoE ${other} wasn't found a second time`)
  await sleep(3000)
  if (!await pick('Auto', 'auto')) return
  await leave(p)
  finds.check(`on Auto the window of PoE ${mine} is taken again`, await enter(p, GAME[mine]))
  await sleep(3000)
  finds.check('and the overlay opens over it', await p.overlay(true))
  await p.overlay(false)
})

const NEW = 'Woke renamed window', FIELD = of('Game window title')
const ownTitle = part('own-window-title', 200, "Typing a title in Settings changes nothing while the app runs: the overlay stays open, and the game stays the game. From the next start the window with that title is the game and the game's own isn't. The old title brings the old window back, from the start after.", 'The game stays the one played last: a title of your own says nothing of it.', async (p, finds, ctx, s) => {
  const type = async (q, title) => {
    await page(q, 'Look & icon row')
    await write(q, FIELD, title)
    const kept = finds.check(`"${title}" is typed and saved`, await saved(files(q, s), c => c.windowTitle === title), show(config(s)?.windowTitle))
    await sleep(700)
    return finds.check('and the overlay stays open', up(q) && !await q.front()) && kept
  }
  const starts = q => run(q.session).filter(l => / {2}app: game: /.test(l)).map(l => l.split('app: game: ')[1])
  if (!await type(p, NEW)) return
  await p.keep('typed')
  await leave(p)
  finds.check('until the next start a window with that title is not the game', !await enter(p, NEW, 6000))
  await leave(p)
  finds.check("and the game's own still is", await enter(p, GAME[ctx.game]))
  const q = await ctx.again({ title: NEW })
  if (!finds.check('after a restart it is found by that title', starts(q).includes(NEW) && await q.overlay(true), show(starts(q)))) return
  await leave(q)
  finds.check("and the game's own is not any more", !await enter(q, GAME[ctx.game], 6000))
  await leave(q)
  if (!await enter(q, NEW)) throw new NotReached(`${NEW} wasn't found a second time`)
  if (!await type(q, 'Path of Exile')) return
  const r = await ctx.again({ title: GAME[ctx.game] })
  finds.check("with the old title back the game's own window is, from the next start", starts(r).includes(GAME[ctx.game]) && await r.overlay(true), show(starts(r)))
})

// ---- the first seconds, and by the clock ----

const READY = [0.3, 0.66, 0.4, 0.16]
const readyNote = part('ready-note', 90, "Once the game is in front and the app is ready, a note comes in the lower middle, goes after 3 seconds and doesn't come again when the overlay was open.", 'That it has the overlay key in words: see the picture. A start with the game behind another window.', async (p, finds, ctx) => {
  const differs = (a, b) => a.changed(b, READY.map((v, i) => Math.round(v * (i % 2 ? a.h : a.w))))
  // From the start the page of a test waits out: the game closes and comes again, which is as good as a start.
  await sleep(4500)
  await leave(p)
  if (!await enter(p, GAME[ctx.game])) throw new NotReached('the game came again and the app was not ready')
  await sleep(500)
  const with_ = await p.shot('ready')
  if (!await p.front()) throw new NotReached('the stand-in is not in front')
  await sleep(4500)
  const after = await p.shot('ready-gone'), came = differs(with_, after)
  finds.check('the note was there', came.all > 5000 && came.share > 0.02, `${Math.round(came.share * 1000) / 10} % of the place changed`)
  await p.overlay(true)
  await sleep(500)
  await p.overlay(false)
  await sleep(700)
  const again = differs(await p.shot('ready-not-again'), after)
  finds.check('it does not come again', came.share > 0.02 && again.share < 0.005, `${Math.round(again.share * 1000) / 10} %`)
  finds.unproven('the note came and went; that it names the overlay key is for a person to see in the picture ready, and a start behind another window is not played')
})

const ALREADY = 'Woke PoE Trade is already running'
const second = part('second-start', 60, 'A second start ends within 2 seconds, the first goes on and says by the clock that it runs.', "Windows' own drawing of that note: its title is in the app's log.", async (p, finds, ctx, s) => {
  const none = clock(s, ALREADY), told = await p.second(), ms = Number(/^ended after (\d+) ms$/.exec(told)?.[1] ?? NaN)
  finds.check('the second one ends by itself within 2 s', ms <= 2000, told)
  finds.check('the first says that it runs, once', none === 0 && await p.wait(() => clock(s, ALREADY) === 1, 4000), `${clock(s, ALREADY)} times`)
  finds.check('and goes on', await p.overlay(true) && await p.at('overlay', 'all-tools', 4000), names(p))
  await p.overlay(false)
})

const FULL = "The overlay can't show over this game"
/** The file that this start's own settings name (`settings` in run.mjs). One in the made-up Documents is never looked for. */
const ini = (kept, game, borderless) => fs.writeFileSync(path.join(kept, `game${game}.ini`), `[DISPLAY]\r\nfullscreen=true\r\nborderless_windowed_fullscreen=${borderless}\r\n[ACTION_KEYS]\r\nopen_chat=13\r\n`)
const fullscreen = part('fullscreen-warning', 120, "With the game's own settings on Fullscreen, a note by the clock says that nothing can show over it: once a run, also when the game starts again. None on Windowed Fullscreen, till the same file says Fullscreen.", "Windows' own drawing of that note: its title is in the app's log. The stand-in isn't in true fullscreen itself.", async (p, finds, ctx, s) => {
  const gameAgain = async q => {
    await leave(q)
    if (!await enter(q, GAME[ctx.game])) throw new NotReached("the game came again and the app didn't find it")
  }
  finds.check('it is said once', await p.wait(() => clock(s, FULL) === 1, 6000), `${clock(s, FULL)} times`)
  await gameAgain(p)
  await sleep(3000)
  finds.check('and not again in the same run', clock(s, FULL) === 1, `${clock(s, FULL)} times`)
  const q = await ctx.again({ before: kept => ini(kept, ctx.game, true) })
  await sleep(4000)
  const quiet = clock(q.session, FULL)
  // Silence alone says nothing: the same run has to speak up once that very file says Fullscreen.
  ini(s.kept, ctx.game, false)
  await gameAgain(q)
  const heard = await q.wait(() => clock(q.session, FULL) > quiet, 6000)
  finds.check('on Windowed Fullscreen it is not said, and once the file says Fullscreen it is', quiet === 0 && !!heard, `${quiet} times, then ${clock(q.session, FULL)}`)
})

// ---- after a crash ----

const reports = s => { const dir = path.join(s.kept, 'crash-reports'); return fs.existsSync(dir) ? fs.readdirSync(dir).filter(f => f.endsWith('.json') && f !== 'session.json').map(f => json(path.join(dir, f))).filter(Boolean) : [] }
const kinds = s => reports(s).map(r => `${r.kind} ${r.game}`).join(', ') || 'none'
async function offered (p, finds, when) {
  await p.overlay(true)
  const there = finds.check(`${when}: the overlay offers the report`, await p.at('overlay', 'notice-crash', 6000) && p.place('overlay', 'crash-report'), names(p))
  await p.keep(`offered-${when.replaceAll(' ', '-')}`)
  if (!there) return false
  await p.tap('overlay', 'crash-dismiss')
  const gone = finds.check(`${when}: Dismiss takes it away`, await p.gone('overlay', 'notice-crash'))
  await p.overlay(false)
  return gone
}
const crash = part('crash-reports', 240, "A crash of the app starts it again and leaves a report that names the game; so does one of the tools' page. The next start offers it, and once dismissed it stays away.", "Report… isn't pressed: it would open GitHub.", async (p, finds, ctx, s) => {
  if (reports(s).length) throw new NotReached('there are reports before anything broke')
  p.mark()
  if (await p.crash() !== 'true') throw new NotReached("the app's process couldn't be ended as by a fault")
  if (!finds.check('it starts again by itself', await upAgain(p))) return
  const one = reports(s)
  finds.check('one report of it, with the game', one.length === 1 && one[0].kind === 'process-gone' && one[0].game === `poe${ctx.game}`, kinds(s))
  await sleep(3000)
  if (!await offered(p, finds, 'after a crash')) return

  const tools = await ask(p, url => url.includes('woke.invalid') && !url.includes('#setup'))
  if (!tools) throw new NotReached("the tools' page never came up")
  tools.tell('Page.crash')
  finds.check("the tools' page broke: a second report, with the game", await p.wait(() => reports(s).some(r => r.kind === 'overlay-gone' && r.game === `poe${ctx.game}`), 10000), kinds(s))
  tools.close()
  await sleep(2000)
  finds.check('and the overlay still opens', await p.overlay(true) && await p.at('overlay', 'all-tools', 5000), names(p))
  await p.overlay(false)
  const q = await ctx.again()
  if (!await offered(q, finds, 'after the page broke')) return
  const last = await ctx.again()
  await last.overlay(true)
  finds.check('the start after offers nothing', await last.at('overlay', 'all-tools', 5000) && !await last.at('overlay', 'notice-crash', 2000), names(last))
  await last.overlay(false)
})

// ---- notices over the game ----

const WHY = 'Made up: its settings could not be read.'
const notices = part('app-notices', 200, "An open overlay says that the old settings didn't come over, and that the settings file was damaged; each goes with its Dismiss and doesn't come back.", "An update that waits: a copy built from source never has one. Try again's work is in taking-over-your-settings.", async (p, finds, ctx, s) => {
  finds.check('nothing over the game while the overlay is shut', !p.place('overlay', 'notice-takeover'), names(p))
  await p.overlay(true)
  if (!finds.check('open, it says that they did not come over', await p.at('overlay', 'notice-takeover', 6000) && p.place('overlay', "Your old settings didn't come over", 'words'), names(p))) return
  finds.check('with Try again', p.place('overlay', 'takeover-again'), names(p))
  await p.keep('takeover')
  await p.tap('overlay', 'takeover-dismiss')
  finds.check('Dismiss takes it away', await p.gone('overlay', 'notice-takeover'))
  finds.check('which is written down', await p.wait(() => json(path.join(s.kept, 'takeover.json'))?.closed === true, 2000), show(json(path.join(s.kept, 'takeover.json'))))
  await p.overlay(false)

  let good
  const q = await ctx.again({ before: kept => { const at = path.join(kept, 'apt-data/config.json'); good = json(at); if (!good) throw new NotReached('no settings to damage'); fs.copyFileSync(at, path.join(kept, 'apt-data/config.backup.json')); fs.writeFileSync(at, '{"widgets":[') } })
  await q.overlay(true)
  if (!finds.check('a damaged settings file is told', await q.at('overlay', 'notice-config', 6000) && q.places('overlay', 'words').some(w => w[0].startsWith('Your settings file was damaged, so settings came back from a backup.')), names(q))) return
  finds.check('the old one of before stays away', !q.place('overlay', 'notice-takeover'), names(q))
  await q.keep('damaged')
  await q.tap('overlay', 'config-dismiss')
  finds.check('Dismiss takes that away too', await q.gone('overlay', 'notice-config'))
  await q.overlay(false)
  finds.check('the settings are back from the copy', await q.wait(() => config(s)?.widgets?.length === good.widgets.length, 4000), `${config(s)?.widgets?.length} tools, ${good.widgets.length} before`)
  const last = await ctx.again()
  await last.overlay(true)
  finds.check('the next start says nothing of either', await last.at('overlay', 'all-tools', 5000) && !await last.at('overlay', 'notice-config', 2000) && !last.place('overlay', 'notice-takeover'), names(last))
  await last.overlay(false)
  finds.unproven("both notices work; one of an update that waits can't be made in a copy built from source")
})

const reminders = part('reminders', 90, 'With Settings left open and the game in front, a reminder says how to go on; back once, it is not said again.', 'Reset overlay key is only in the menu of the icon by the clock, which nothing here may press.', async (p, finds) => {
  const LEFT = 'settings-left-open'
  await page(p, 'Look & icon row')
  finds.check('not while the overlay is open', !p.place('overlay', LEFT), names(p))
  await p.overlay(false)
  if (!finds.check('in the game it comes', await p.at('overlay', LEFT, 4000), names(p))) return
  await p.keep('left-open')
  finds.check('the game stays in front', await p.front())
  await p.overlay(true)
  finds.check('back in the overlay it goes, and Settings is there', await p.gone('overlay', LEFT) && await p.wait(() => up(p), 3000))
  await p.overlay(false)
  await sleep(1500)
  finds.check('in the game again it is not said twice', await p.front() && !p.place('overlay', LEFT), names(p))
  finds.unproven("the reminder works; the note of Reset overlay key needs a click in the tray's menu")
})

const REPORT = 'report-title'
const boxes = part('pop-ups-with-no-tool-open', 120, 'With no tool open, Report an issue opens from Ctrl + Space, takes typing, and Escape and the overlay key give the keyboard back to the game. PoE 2: Set scan area opens its box from the icon, Cancel shuts it.', 'Nothing is sent: Open on GitHub is not pressed.', async (p, finds, ctx) => {
  const there = () => p.place('overlay', REPORT)
  const keys = async when => {
    await p.overlay(false)
    if (!await p.front()) return finds.check(`${when}: the game is in front`, false)
    await p.got()
    await p.key('K')
    await sleep(300)
    const got = await p.got()
    finds.check(`${when}: a key goes to the game`, /K/i.test(got), got || 'nothing')
  }
  await p.overlay(true)
  const open = p.tools()
  if (open.length) throw new NotReached(`a tool is open: ${open.join(', ')}`)
  // From the game: the hotkeys are off while the overlay has the keyboard, in today's app too.
  await openSearch(p, 'report an issue')
  await sleep(600)
  await p.key('Enter')
  if (!finds.check('the box comes', await p.wait(there, 5000))) return
  await sleep(400)
  await p.click(middle(there()))
  const empty = await p.shot('report-empty')
  await p.act('type a made up title')
  await sleep(300)
  finds.check('it takes typing', (await p.shot('report-typed')).changed(empty, there()).share > 0.01)
  await p.keep('report')
  await p.key('Escape')
  finds.check('Escape shuts it', await p.wait(() => !there(), 2000))
  await keys('after it')
  if (ctx.game !== 2) return

  const ID = 'runeshape-scan', icon = await p.wait(() => p.place('dock', `icon ${ID}`), 5000)
  if (!icon) throw new NotReached(`no icon of Expedition Solver. The dock has: ${p.places('dock').map(a => a[0]).join(', ')}`)
  await p.act(`right ${middle(icon).map(Math.round).join(' ')}`)
  const word = await p.wait(() => [...p.places('overlay', 'words'), ...p.places('dock', 'words')].find(a => a[0] === 'Set scan area'), 3000)
  if (!word) throw new NotReached(`its menu has no Set scan area: ${[...p.places('overlay', 'words'), ...p.places('dock', 'words')].map(a => a[0]).join(' | ')}`)
  await p.click(middle(word[1]))
  finds.check('the scan box comes', await p.at('overlay', 'scan-area-box', 5000))
  await p.keep('scan-area')
  await p.tap('overlay', 'scan-area-cancel')
  finds.check('Cancel shuts it', await p.gone('overlay', 'scan-area-box'))
  await keys('after the scan box')
})

// ---- newer items ----

const ORB = 'Woke Test Orb'
const orb = game => ['Item Class: Stackable Currency', 'Rarity: Currency', ORB, '--------', `Stack Size: 1/${game === 2 ? 20 : 10}`, '--------', 'Made up for a test', ''].join('\n')
/** A download of newer data, as the app itself puts one there: the app's own with one more item. */
export function newer (data, kept, game, damaged = false) {
  const sheet = JSON.parse(fs.readFileSync(path.join(data, 'data-version.json'), 'utf8')), items = game === 2 ? 'poe2/en' : 'en', to = path.join(kept, 'live-data', game === 2 ? 'poe2' : 'en')
  const all = fs.readFileSync(path.join(data, items, 'items.ndjson'), 'utf8').replaceAll('\r\n', '\n').split('\n'), at = all.findIndex(l => l.includes('"refName":"Divine Orb"'))
  if (at < 0) throw new Error('no Divine Orb in the items')
  const { tradeTag, exchangeable, ...one } = JSON.parse(all[at])
  all.splice(at + 1, 0, JSON.stringify({ ...one, name: ORB, refName: ORB }))
  const text = all.join('\n')
  sheet.version++
  sheet.files[items].items = crypto.createHash('sha256').update(text).digest('hex')
  fs.mkdirSync(to, { recursive: true })
  fs.writeFileSync(path.join(to, 'items.ndjson'), damaged ? text.slice(0, text.length / 2) : text)
  fs.writeFileSync(path.join(to, 'sheet.json'), JSON.stringify(sheet))
  fs.writeFileSync(path.join(to, 'version.json'), JSON.stringify({ version: sheet.version }))
  return sheet.version
}
const PUBLIC = ctx => path.join(ctx.repo, 'renderer/public/data')
const items = part('new-league-items', 200, 'Newer items that were downloaded are taken up while nothing is open, and one that only they have can be checked, also after a restart. A damaged download is refused, and the app goes on with its own.', "The download itself: it's put there as the app leaves it, for no site is asked.", async (p, finds, ctx, s) => {
  const file = path.join(p.shots, 'orb.txt')
  fs.writeFileSync(file, orb(ctx.game))
  /** The new item under the mouse: whether it is known. */
  const knows = async q => {
    await shut(q)
    await q.act(`item ${file}`)
    q.mark()
    await q.key('Ctrl+D')
    await q.wait(() => q.said('not priced:') || q.place('overlay', 'name'), 6000)
    await sleep(500)
    const no = q.said('not priced:'), yes = !!q.place('overlay', 'name')
    if (!no && !yes) throw new NotReached(`the key gave neither a price check nor a reason: ${names(q)}`)
    return !no
  }
  finds.check('the damaged download is told', await p.wait(() => p.said('new data: the download is given up: items.ndjson is damaged or missing'), 20000), s.log.filter(l => /app: (new )?data/.test(l)).join(' | '))
  finds.check('and nothing of it is used', !p.said('data: version ') && !await knows(p))
  finds.check('while other items are checked as before', await check(p, ctx, 'ring') === 'window', names(p))
  await shut(p)
  let version
  const q = await ctx.again({ before: kept => { fs.rmSync(path.join(kept, 'live-data'), { recursive: true, force: true }); version = newer(PUBLIC(ctx), kept, ctx.game) } })
  if (!finds.check('a whole one is taken up with nothing open', await q.wait(() => q.said(`data: version ${version}`), 40000), q.session.log.filter(l => /app: (new )?data/.test(l)).join(' | '))) return
  await sleep(1000)
  finds.check('the item only it has can be checked', await knows(q))
  await q.keep('new-item')
  await shut(q)
  const last = await ctx.again(), fromStart = log => { const v = log.findIndex(l => l.endsWith(`app: data: version ${version}`)); return v >= 0 && v < log.findIndex(l => l.endsWith('app: ready')) }
  finds.check('after a restart it is there from the start', fromStart(run(last.session)) && await knows(last), run(last.session).filter(l => /app: (new )?data/.test(l)).join(' | '))
  await shut(last)
})

// The icon is there once the solver was used: `iconOn` is what that leaves.
const scan = c => { if (!c.widgets.some(w => w.wmType === 'woke-runeshape-scan')) c.widgets.push({ wmId: Math.max(...c.widgets.map(w => w.wmId)) + 1, wmType: 'woke-runeshape-scan', wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 30, y: 15 }, iconOn: true }) }
export default [
  area('game', [gameChoice], { prefs: { experimental: true } }),
  area('title', [ownTitle], { prefs: { game: 'auto' } }),
  area('start', [readyNote, second]),
  area('fullscreen', [fullscreen], { before: (kept, user, ctx) => ini(kept, ctx.game, false) }),
  // The page of today's app is one of those that break.
  area('crash', [crash], { env: { WOKE_BROWSER: 'loaded' } }),
  area('notices', [notices], { before: kept => fs.writeFileSync(path.join(kept, 'takeover.json'), JSON.stringify({ why: WHY, partly: false })) }),
  area('page', [reminders, boxes], { change: (c, game) => { if (game === 2) scan(c) } }),
  area('items', [items], { before: (kept, user, ctx) => newer(PUBLIC(ctx), kept, ctx.game, true) })
]
