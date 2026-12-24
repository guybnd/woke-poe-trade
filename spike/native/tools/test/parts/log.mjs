// What the app does with lines of the game's log: the sessions, the offers, and
// that it goes on with no tool open. The log is a made-up Client.txt of the test's
// own folder, as are the settings.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { cross } from '../png.mjs'
import { sleep } from '../session.mjs'

const TRADES = 'woke-trade', SESSIONS = 'woke-session-analytics', ICON = { sessions: 'icon session-analytics', trades: 'icon trade' }
/** The lines are to show within this. */
const SOON = 1000
const show = v => JSON.stringify(v)

// ---- lines of the game ----

/** How the game says that an area is entered: PoE 2 names it by its scene. */
const enter = (game, id, name, level, seed) => [`Generating level ${level} area "${id}" with seed ${seed}`, game === 2 ? `[SCENE] Set Source [${name}]` : `: You have entered ${name}.`]
const MAPS = {
  1: [['MapWorldsStrand', 'Strand', 83, 3912385001], ['MapWorldsCemetery', 'Cemetery', 83, 4100229978]],
  2: [['MapBastille', 'Bastille', 79, 1604051667], ['MapRiverhold', 'Riverhold', 79, 2811930457]]
}
const map = (game, n) => enter(game, ...MAPS[game][n])
const ITEM = { 1: 'Tabula Rasa Simple Robe listed for 5 chaos', 2: 'Tabula Rasa Garment listed for 5 exalted' }
const whisper = (game, who) => `@From ${who}: Hi, I would like to buy your ${ITEM[game]} in Standard (stash tab "Sale"; position: left 1, top 2)`

// ---- a start with a log ----

/** Trades is there as when a player put it on the toolbar and shut its window: a bare one opens itself at the first start. */
const withTrades = c => { c.widgets.push({ wmId: Math.max(...c.widgets.map(w => w.wmId)) + 1, wmType: TRADES, wmTitle: 'Trades', wmWants: 'hide', wmZorder: null, wmFlags: ['invisible-on-blur'], anchor: { pos: 'tr', x: 98, y: 15 }, stepHotkey: null, busyHotkey: null, skipHotkey: null, ping: true, trackBuying: true, tab: 'offers' }) }
const open = change => start(({ game }) => ({ run: 'log', title: `Woke log ${game}`, change }))
const logOf = (s, game) => path.join(s.kept, `Client${game}.txt`)
const writer = (s, ctx) => (...said) => ctx.logged(s.kept, ctx.game, said)

/** Every line of the log the page is told, from now on, as often as it's told it. */
const listen = p => p.js(`window.__told = []; chrome.webview.addEventListener('message', e => { if (typeof e.data === 'string' && e.data.startsWith('{"name":"MAIN->CLIENT::game-log"')) window.__told.push(...JSON.parse(e.data).payload.lines) }); 0`)
/** How often the page was told each of these. */
const told = (p, lines) => p.js(`${show(lines)}.map(l => window.__told.filter(t => t.endsWith('] ' + l)).length)`)

// ---- the dock over the game ----

/** Writes lines; whether `seen` came true soon enough after it, and after how long. */
async function soon (p, finds, name, happens, seen) {
  const from = Date.now()
  happens()
  const ok = await p.wait(seen, 5000, 25), ms = Date.now() - from
  return finds.check(`${name} within ${SOON / 1000} s`, ok && ms <= SOON, ok ? `${ms} ms` : `not in ${ms} ms. The dock's places: ${p.places('dock').map(a => a[0]).join(', ') || 'none'}`)
}
/** The mouse on an icon until its card is open. */
async function card (p, of) {
  const icon = await p.wait(() => p.place('dock', ICON[of]), 3000)
  if (!icon) throw new Error(`no ${ICON[of]} on the dock. Its places: ${p.places('dock').map(a => a[0]).join(', ') || 'none'}`)
  const name = ICON[of].replace('icon', 'card')
  await p.act(`move ${middle(icon).map(Math.round).join(' ')}`)
  if (!await p.wait(() => p.place('dock', name), 3000)) throw new Error(`${name} didn't open under the mouse`)
  await sleep(400)
}
const wordsOf = (p, of) => { const at = p.place('dock', ICON[of].replace('icon', 'card')); return at ? p.places('dock', 'words').filter(a => { const c = cross(a[1], at); return c[2] > 0 && c[3] > 0 }) : [] }
const text = (p, of) => wordsOf(p, of).map(a => a[0]).join(' ')

/** An offer as the page has it, or null: its steps with where each is, how often it's listed in one place, and what it says. */
const offer = (p, who) => p.js(`(() => {
  const all = [...document.querySelectorAll('[data-offer="${who}"]')], one = all.find(e => e.querySelector('[data-step-state]')) ?? all[0]
  if (!one) return null
  return { steps: Object.fromEntries([...one.querySelectorAll('[data-step-state]')].map(b => [b.dataset.reply, b.dataset.stepState])), here: !!one.querySelector('[data-status="here"]'), listed: Math.max(...all.map(e => [...e.parentElement.children].filter(c => c.dataset.offer === '${who}').length)), text: one.textContent.replace(/\\s+/g, ' ').trim() }
})()`)
const now = async (p, who) => Object.entries((await offer(p, who))?.steps ?? {}).find(e => e[1] === 'now')?.[0] ?? null
/** The chat lines the game was given since last time, and whatever else it got. */
async function chat (p) {
  const got = await p.got()
  return { lines: [...got.matchAll(/paste\[(.*?)\](?= |$)/g)].map(m => m[1]), clicks: /\b(click|right|wheel)\b/.test(got.replace(/paste\[.*?\](?= |$)/g, '')), got }
}

// ---- the sessions ----

const two = v => String(v).padStart(2, '0')
const stamp = ms => { const d = new Date(ms); return `${d.getFullYear()}/${two(d.getMonth() + 1)}/${two(d.getDate())} ${two(d.getHours())}:${two(d.getMinutes())}:${two(d.getSeconds())}` }
/** The lines of a saved evening, moved so that the last one is written now. */
function evening (repo, game) {
  const file = fs.readFileSync(path.join(repo, 'testing/fixtures/client-logs', game === 1 ? 'mapping-session.txt' : 'poe2-real-nights.txt'), 'utf8')
  const lines = (game === 1 ? file : file.split(/^# NIGHT \d\r?$/m)[1]).split(/\r?\n/).filter(l => l && !l.startsWith('#'))
  // Days and hours as if there were no summer time, so that no stretch grows or shrinks by an hour.
  const at = l => { const [y, mo, d, h, mi, s] = l.slice(0, 19).split(/[/ :]/).map(Number); return Date.UTC(y, mo - 1, d, h, mi, s) }
  const d = new Date(), by = Date.UTC(d.getFullYear(), d.getMonth(), d.getDate(), d.getHours(), d.getMinutes(), d.getSeconds()) - at(lines.at(-1))
  return lines.map(l => new Date(at(l) + by).toISOString().slice(0, 19).replaceAll('-', '/').replace('T', ' ') + l.slice(19))
}
/**
 * What today's code makes of those files (session-story's MapLog and NightTracker), newest map first. The last
 * map isn't in the list: it comes there once the next one starts. The session's card has it.
 */
const EVENING = {
  1: { card: '11m · 2 maps', avg: '3:05', rows: ['Strand 3:50'] },
  2: {
    card: '7h 03m · 22 maps', avg: '14:15',
    rows: ['Grazed Prairie 10:15', 'Grazed Prairie 7:03', 'Scorched Cay 27:18', 'Lush Isle 11:18', 'Frigid Bluffs 31:35', 'The Assembly 27:36', 'Secluded Temple 1:42', 'Marrow 8:09', 'Overgrown 41:13', 'Obscure Island 1:18', 'Bastille 8:22', 'Snowfall 46:24', 'Riverhold 25:36', 'The Assembly 4:53', 'Sump 6:39', 'Razed Fields 5:54', 'Riverhold 6:36', 'Stagnant Basin 7:49', 'Lush Isle 8:31', 'Barren Atoll 9:15', 'Frigid Bluffs 15:38'].reverse()
  }
}
/** Opens every day of Map history: only the newest starts open, and a long evening goes past midnight. */
async function openDays (p) {
  const day = '[data-map-history] [data-history-day]', folded = `${day}[data-folded]`
  const left = () => p.js(`(() => { const all = [...document.querySelectorAll('#overlay-window > [data-wm-type="${SESSIONS}"] ${folded}')]; all[0]?.scrollIntoView({ block: 'center' }); return all.length })()`)
  if (!await p.wait(() => p.box(day, SESSIONS), 6000)) return
  for (let n = await left(); n; n = await left()) {
    await p.press(folded, SESSIONS)
    if (!await p.wait(async () => await left() < n, 2000)) throw new Error("a day of Map history doesn't open with a click")
  }
}
/** The Sessions window's Map history, as it reads. */
const history = p => p.js(`(() => {
  const w = document.querySelector('#overlay-window > [data-wm-type="${SESSIONS}"]'), words = e => (e?.textContent ?? '').replace(/\\s+/g, ' ').trim()
  return {
    days: [...w?.querySelectorAll('[data-history-day]') ?? []].map(d => +/(\\d+) maps?\\b/.exec(words(d.lastElementChild))?.[1]),
    card: words(w?.querySelector('[data-night-span]')?.nextElementSibling), avg: words(w?.querySelector('[data-night-tile="avgMap"]')?.lastElementChild),
    rows: [...w?.querySelectorAll('[data-map-row]') ?? []].map(r => \`\${r.children[1].firstChild.data.trim()} \${words(r.querySelector('[data-pace] .w-num') ?? r.lastElementChild.firstElementChild)}\`)
  }
})()`)
async function sameEvening (p, finds, want, when) {
  await p.must(SESSIONS, 'sessions')
  await p.press('[role="tab"]', SESSIONS, 'Map history')
  await openDays(p)
  let seen
  await p.wait(async () => { seen = await history(p); return ['card', 'avg', 'rows'].every(k => show(seen[k]) === show(want[k])) }, 6000, 200)
  finds.check(`the session's time and number of maps are right${when}`, seen.card === want.card, `${seen.card}; it should be ${want.card}`)
  finds.check(`the average map is right${when}`, seen.avg === want.avg, `${seen.avg}; it should be ${want.avg}`)
  const wrong = want.rows.map((r, i) => (seen.rows[i] === r ? null : `${i + 1}: ${seen.rows[i] ?? 'nothing'}, not ${r}`)).filter(Boolean)
  finds.check(`Map history has each map once, with its time${when}`, !wrong.length && seen.rows.length === want.rows.length, `${seen.rows.length} of ${want.rows.length} maps. ${wrong.slice(0, 6).join('; ')}`)
  finds.check(`the days' own counts add up to them${when}`, seen.days.reduce((a, b) => a + b, 0) === want.rows.length, `${seen.days.join(' and ')} of ${want.rows.length}`)
}

const log = [
  part('game-log', 90, 'An area, a level, a whisper and an accepted trade each show within a second. After the log gets shorter, new lines still come, and nothing is counted twice.', 'The log is shortened by the test: whether the game ever does that is not looked at.', async (p, finds, ctx, s) => {
    const g = ctx.game, who = 'Log_buyer', next = 'Log_second', file = logOf(s, g), write = writer(s, ctx)
    await listen(p)
    const level = ': Log_exile (Witch) is now level 92'
    await soon(p, finds, 'an area shows on the dock', () => write(...map(g, 0)), () => p.place('dock', ICON.sessions))
    const short = fs.statSync(file).size
    await card(p, 'sessions')
    finds.check('the session has one map', await p.wait(() => /\b1 map\b/.test(text(p, 'sessions')), 2000), text(p, 'sessions'))
    await soon(p, finds, "a level shows on the session's card", () => write(level), () => /91 → 92/.test(text(p, 'sessions')))
    await p.act('move 5 5')
    await soon(p, finds, 'a whisper shows on the dock', () => write(whisper(g, who)), () => p.place('dock', ICON.trades))
    await card(p, 'trades')
    write(`: ${who} has joined the area.`)
    await p.wait(async () => await now(p, who) === 'trade', 3000)
    await soon(p, finds, 'an accepted trade shows on the offer', () => write(': Trade accepted.'), async () => await now(p, who) === 'thanks')
    const first = [level, whisper(g, who), `: ${who} has joined the area.`, ': Trade accepted.']
    finds.check('the page was told each line once', (await told(p, first)).every(n => n === 1), show(await told(p, first)))
    await p.keep('before-short')

    // The start and the first map stay in it: they are read again, as today, and must not count again.
    fs.truncateSync(file, short)
    await sleep(1500)
    await card(p, 'sessions')
    finds.check('the shorter log adds no map and no level', /\b1 map\b/.test(text(p, 'sessions')) && /91 → 92/.test(text(p, 'sessions')), text(p, 'sessions'))
    finds.check('nothing that is gone from it came again', (await told(p, first)).every(n => n === 1), show(await told(p, first)))
    await soon(p, finds, 'the next area is added after that', () => write(...map(g, 1)), () => /\b2 maps\b/.test(text(p, 'sessions')))
    await p.act('move 5 5')
    await sleep(500)
    await card(p, 'trades')
    await soon(p, finds, 'the next whisper is added after that', () => write(whisper(g, next)), () => offer(p, next))
    const [a, b] = [await offer(p, who), await offer(p, next)]
    finds.check('each buyer has one offer, that says nothing of a second whisper', a?.listed === 1 && b?.listed === 1 && !/×/.test(a.text + b.text), `${show(a)}, ${show(b)}`)
    const after = [...map(g, 1), whisper(g, next)]
    finds.check('the page was told each new line once', (await told(p, after)).every(n => n === 1), show(await told(p, after)))
    await p.keep('after-short')
  }),
  part('trades', 120, 'An offer goes on by itself as the buyer comes and the trade is accepted. Invite, Trade and Thanks on the dock\'s card write one chat line each, and the trade is in the log of Trades after.', 'The game is a stand-in: it takes the lines, nobody is invited. A finished trade is in the Log tab; History holds offers that ended without one, as today.', async (p, finds, ctx, s) => {
    const g = ctx.game, who = 'Trade_buyer', by = 'Trade_second', write = writer(s, ctx)
    write(whisper(g, who))
    await card(p, 'trades')
    // Another offer may be open above it.
    if (!await now(p, who)) { const row = wordsOf(p, 'trades').find(a => a[0].includes(who)); if (row) await p.click(middle(row[1])); await sleep(500) }
    finds.check('the offer is there, and Invite is next', await p.wait(async () => await now(p, who) === 'invite', 2000), show(await offer(p, who)))
    await p.got()
    const press = async (word, line) => {
      const at = wordsOf(p, 'trades').find(a => a[0].trim() === word)
      if (!at) throw new Error(`no ${word} on the card: ${text(p, 'trades')}`)
      await p.click(middle(at[1]))
      // Two presses within half a second count as one. A line written twice has come by then too.
      await sleep(1200)
      const { lines, clicks, got } = await chat(p)
      finds.check(`${word} writes "${line}" once`, show(lines) === show([line]), got || 'nothing')
      finds.check(`the click on ${word} doesn't reach the game, which stays in front`, !clicks && await p.front(), got)
    }
    await press('Invite', `/invite ${who}`)
    finds.check('after Invite, Trade is next', await now(p, who) === 'trade', show(await offer(p, who)))
    write(`: ${who} has joined the area.`)
    finds.check('the buyer is seen to be here', await p.wait(async () => (await offer(p, who))?.here, 2000), show(await offer(p, who)))
    await press('Trade', `/tradewith ${who}`)
    write(': Trade accepted.')
    finds.check('once the trade is accepted, Thanks is next', await p.wait(async () => await now(p, who) === 'thanks', 2000), show(await offer(p, who)))
    await p.keep('accepted')
    await press('Thanks', `@${who} Thanks, have fun!`)
    write(`: ${who} has left the area.`)
    finds.check('the buyer leaves, and the offer is done', await p.wait(async () => { const o = await offer(p, who); return !o || !Object.keys(o.steps).length }, 3000), show(await offer(p, who)))

    write(whisper(g, by))
    await p.wait(async () => await now(p, by) === 'invite', 3000)
    write(`: ${by} has joined the area.`)
    finds.check('one who comes uninvited: Trade is next, with nothing pressed', await p.wait(async () => await now(p, by) === 'trade', 2000), show(await offer(p, by)))
    const { got } = await chat(p)
    finds.check('the log alone writes nothing to the game', !got, got)

    await p.must(TRADES, 'trades')
    await p.press('[role="tab"]', TRADES, 'Log')
    const rows = () => p.js(`[...document.querySelectorAll('[data-wm-type="${TRADES}"] [data-log-row]')].map(e => e.textContent.replace(/\\s+/g, ' ').trim())`)
    await p.wait(async () => (await rows()).some(r => r.includes(who)), 3000)
    const all = await rows()
    finds.check('the trade is in the log once, with its price', all.filter(r => r.includes(who)).length === 1 && new RegExp(`Tabula Rasa.*${who}.*\\+5 ${g === 1 ? 'c' : 'ex'}`).test(all.find(r => r.includes(who))), show(all))
    finds.check('the one that never traded is not', !all.some(r => r.includes(by)), show(all))
    await p.keep('trades-log')
  })
]

const sessions = [
  part('sessions', 150, "An evening of maps, line by line: the number of maps, their names and times are what today's app makes of the same log. After a restart with an empty log they are still there.", "The log is written faster than the game would.", async (p, finds, ctx, s) => {
    const g = ctx.game, lines = evening(ctx.repo, g), file = logOf(s, g), at = fs.statSync(file).size, each = g === 1 ? 1 : 20
    for (let i = 0; i < lines.length; i += each) { fs.appendFileSync(file, lines.slice(i, i + each).map(l => l + '\r\n').join('')); await sleep(g === 1 ? 60 : 110) }
    await sleep(1500)
    await sameEvening(p, finds, EVENING[g], '')
    await p.keep('sessions')
    await p.overlay(false)
    // Started again without the lines: what is there after can only come from what was saved.
    const p2 = await ctx.again({ before: () => fs.truncateSync(file, at) })
    await sameEvening(p2, finds, EVENING[g], ' after a restart')
    await p2.keep('sessions-restart')
  })
]

const quiet = [
  // Its 6 minutes are what it is about: on purpose the longest part.
  part('work-with-no-tool-open', 600, 'After 6 minutes with no tool open, an area and a whisper show on the dock within a second. After the game was closed and opened again it goes on, with no tool opened.', '', async (p, finds, ctx, s) => {
    const g = ctx.game, title = `Woke log ${g}`, write = writer(s, ctx)
    // From the settings: over the game the page says of no tool that it shows.
    const shown = () => { try { return JSON.parse(fs.readFileSync(path.join(s.kept, 'apt-data/config.json'), 'utf8')).widgets.filter(w => w.wmType.startsWith('woke-') && w.wmWants === 'show').map(w => w.wmType) } catch { return ['the settings are unread'] } }
    await p.act('move 5 5')
    const end = Date.now() + 6 * 60_000
    while (Date.now() < end && !p.session.over) await sleep(1000)
    if (!finds.check('the app ran all the time', !p.session.over)) return
    finds.check('no tool was open, and the game in front', !shown().length && await p.front(), shown().join(', '))
    await soon(p, finds, 'an area shows on the dock', () => write(...map(g, 0)), () => p.place('dock', ICON.sessions))
    await soon(p, finds, 'a whisper shows on the dock', () => write(whisper(g, 'Quiet_buyer')), () => p.place('dock', ICON.trades))
    await p.keep('quiet')
    p.mark()
    if (await p.act('leave') !== 'true') throw new NotReached("the stand-in's window didn't shut")
    await sleep(3000)
    await p.act(`enter ${title}`)
    finds.check('the app finds the game again', await p.wait(() => p.said(`game: ${title}`), 8000))
    await sleep(3000)
    write(...map(g, 1), whisper(g, 'Quiet_second'))
    await card(p, 'sessions')
    finds.check('the next map is added to the session', await p.wait(() => /\b2 maps\b/.test(text(p, 'sessions')), 3000), text(p, 'sessions'))
    await p.act('move 5 5')
    await sleep(500)
    await card(p, 'trades')
    finds.check('both buyers are on the card', await p.wait(() => /Quiet_buyer/.test(text(p, 'trades')) && /Quiet_second/.test(text(p, 'trades')), 3000), text(p, 'trades'))
    await p.keep('quiet-again')
    await p.act('move 5 5')
    // Settings are written a moment later.
    await sleep(3000)
    finds.check('no tool was opened for it, and the game is in front', !shown().length && await p.front(), shown().join(', '))
  })
]

export default [
  { name: 'log', page: true, start: 90000, open: open(withTrades), parts: log },
  { name: 'log-sessions', page: true, start: 90000, open: open(), parts: sessions },
  { name: 'log-quiet', page: true, start: 90000, open: open(withTrades), parts: quiet }
]
