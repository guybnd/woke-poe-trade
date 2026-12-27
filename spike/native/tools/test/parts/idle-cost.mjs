// What the app costs while nothing happens: a minute with the stand-in game in front, after the start and
// again after a tool and a price check were used and closed. WOKE_WAKES has the app write a line a minute
// with its processor time and what woke it (crates/app/src/wakes.rs).
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { part, start } from '../player.mjs'
import { before, settings } from '../rounds.mjs'
import { sleep } from '../session.mjs'
import { round as everyTool } from './memory-rounds.mjs'
import { LIB, mustLibrary } from './library-window.mjs'
import { allShut } from './tool-windows.mjs'
import { shutWindow } from './trades-read.mjs'

/**
 * Today's app, measured on the laptop: ms of processor time in such a minute, all its processes together.
 * Never raised. By Windows' clock, which counts in steps of 15.6 ms: there is no figure by cycles for today's
 * app, so the native app's is only told.
 */
export const TODAY = { 1: { start: 78, tools: 188 }, 2: { start: 31, tools: 78 } }
const ITEM = { 1: 'items/rare-belt-catalysed.txt', 2: 'poe2/RareWaystoneT15Corrupted.txt' }
const LONG = 10

/** The app's line, or null: `{ ms, cycles, split, counts }`. */
export function read (line) {
  const m = /wakes in (\d+) s: (\d+) ms, by cycles ([\d.]+) \((.*?)\); (.*)$/.exec(line)
  if (!m) return null
  const counts = {}
  if (m[5] !== 'nothing woke') for (const c of m[5].split(', ')) { const at = c.lastIndexOf(' '); counts[c.slice(0, at)] = Number(c.slice(at + 1)) }
  return { seconds: Number(m[1]), ms: Number(m[2]), cycles: Number(m[3]), split: m[4], counts }
}
/** Processor ms by process and by thread out of a line's split: `{ 'app': [30, 25], 'thread main': [0, 5] }`, by the clock and by cycles. */
export function shares (split) {
  const of = (words, before) => words.split(', ').flatMap(w => { const m = /^(.+) ([\d.]+)\/([\d.]+)$/.exec(w); return m ? [[before + m[1], [Number(m[2]), Number(m[3])]]] : [] })
  const [processes, threads = ''] = split.split('; threads: ')
  return Object.fromEntries([...of(processes, ''), ...of(threads, 'thread ')])
}
/**
 * Several minutes as one, each figure for a minute. Windows' clock counts in steps of 15.6 ms: of one minute it can't
 * tell 16 from 5, of ten it nearly can. Cycles can in one.
 */
export function mean (minutes) {
  const n = minutes.length, sum = f => minutes.reduce((all, m) => all + f(m), 0) / n, round = v => Math.round(v * 10) / 10
  const split = minutes.map(m => shares(m.split))
  const by = [...new Set(split.flatMap(s => Object.keys(s)))].map(k => [k, [0, 1].map(i => round(split.reduce((all, s) => all + (s[k]?.[i] ?? 0), 0) / n))]).toSorted((a, b) => b[1][1] - a[1][1])
  return {
    seconds: 60, ms: round(sum(m => m.ms)), cycles: round(sum(m => m.cycles)),
    split: by.map(([k, [ms, cycles]]) => `${k} ${ms}/${cycles}`).join(', '),
    counts: Object.fromEntries([...new Set(minutes.flatMap(m => Object.keys(m.counts)))].map(k => [k, round(sum(m => m.counts[k] ?? 0))]))
  }
}
/** What is said of a minute: `[name, ok, what was seen]`. */
export function judge (when, r, most) {
  const drawn = Object.entries(r.counts).filter(([what]) => what.startsWith('frame drawn')), missed = r.counts['frame nobody asked for'] ?? 0
  const all = Object.entries(r.counts).toSorted((a, b) => b[1] - a[1]).map(([what, n]) => `${what} ${n}`).join(', ')
  return [
    [`${when}: ${most} ms or less in a minute, as today's app`, r.seconds === 60 && r.ms <= most, `${r.ms} ms, by cycles ${r.cycles} (${r.split}). Woken by: ${all || 'nothing'}`],
    [`${when}: no frame is drawn`, !drawn.length, drawn.map(([what, n]) => `${what} ${n}`).join(', ')],
    [`${when}: no window needed a frame that nobody asked for`, !missed, `${missed}`]
  ]
}

const tell = (when, r) => `${when}: ${r.ms} ms, by cycles ${r.cycles} (${r.split}). ${Object.entries(r.counts).map(([what, k]) => `${what} ${k}`).join(', ')}.`
const lines = s => s.log.filter(l => l.includes('app: wakes in ')).length
/** The `n`th minute's line from now on. The one under way has what was done before in it, so 2 is the first whole one. */
async function minute (p, s, n) {
  const from = lines(s)
  if (!await p.wait(() => lines(s) >= from + n, (n + 1) * 60000, 500)) throw new NotReached("the app didn't write what woke it: a build from before WOKE_WAKES")
  return read(s.log.filter(l => l.includes('app: wakes in ')).at(-1))
}

const open = start(({ game }) => ({ run: 'check', title: `Woke idle ${game}`, saved: true, env: { WOKE_WAKES: '1' } }))
const rest = async (p, finds, ctx, s) => {
  const said = []
  const rests = async (when, n, most) => {
    await p.act('move 5 5')
    if (!await p.front()) throw new NotReached("the game isn't in front")
    const r = await minute(p, s, n)
    said.push(tell(`PoE ${ctx.game}, ${when}`, r))
    for (const c of judge(when, r, most)) finds.check(...c)
  }
  await rests('after the start', 2, TODAY[ctx.game].start)

  await mustLibrary(p)
  await shutWindow(p, LIB)
  await p.tidy()
  await p.item(ITEM[ctx.game])
  await p.mark().act('move 600 500')
  await p.key('Ctrl+D')
  const up = await p.wait(() => p.said('check: copied') && (p.place('overlay', 'close') || p.place('overlay', 'instant-name')), 6000)
  if (!finds.check('the price check comes', up)) return
  await sleep(1500)
  await p.act('move 5 5')
  await p.key('Escape')
  await sleep(500)
  await p.tidy()
  if (!finds.check('it is closed again', !p.place('overlay', 'close') && !p.place('overlay', 'instant-name'))) return
  // The tools' page gives back its memory after half a minute, and the app says what it holds after another: once.
  await rests('after a tool and a price check', 3, TODAY[ctx.game].tools)
  fs.appendFileSync(path.join(ctx.results, 'idle-cost.md'), `${said.join('\n\n')}\n\n`)
}

const ROUNDS = [1, 4]
/** What wakes the app more often after more rounds: something each opening leaves behind. `[name, ok, what was seen]`. */
export function grown (few, many) {
  const more = Object.keys(many.counts).filter(k => many.counts[k] > (few.counts[k] ?? 0) * 1.1 + 1)
  return [`nothing wakes the app more often after ${ROUNDS[1]} rounds than after ${ROUNDS[0]}`, !more.length, more.map(k => `${k}: ${few.counts[k] ?? 0} and then ${many.counts[k]}`).join(', ')]
}
const long = async (p, finds, ctx, s) => {
  const said = [], seen = {}
  const rests = async (when, n, most) => {
    await p.act('move 5 5')
    if (!await p.front()) throw new NotReached("the game isn't in front")
    const each = [await minute(p, s, n)]
    while (each.length < LONG) each.push(await minute(p, s, 1))
    const r = mean(each)
    // Each minute's own sum too: what still ends in the first of them isn't rest.
    said.push(tell(`PoE ${ctx.game}, ${when}, a minute of ${LONG}`, r) + ` The app's own, minute by minute, by cycles: ${each.map(m => shares(m.split).app?.[1] ?? 0).join(', ')}`)
    for (const c of judge(when, r, most)) finds.check(...c)
    return r
  }
  await allShut(p)
  await rests('after the start', 2, TODAY[ctx.game].start)
  await p.item(ITEM[ctx.game])
  for (let n = 1; n <= ROUNDS.at(-1); n++) {
    await everyTool(p, finds, ctx.game, n)
    // After the last tool closes the page gives back its memory, is weighed, and a new one takes its place.
    if (ROUNDS.includes(n)) seen[n] = await rests(`after ${n} rounds of every tool`, 4, TODAY[ctx.game].tools)
  }
  finds.check(...grown(seen[ROUNDS[0]], seen[ROUNDS[1]]))
  fs.appendFileSync(path.join(ctx.results, 'idle-cost.md'), `${said.join('\n\n')}\n\n`)
}

export default [{
  name: 'idle-cost', page: true, start: 60000, open,
  parts: [
    part('idle-cost', 720, "With nothing open and the game in front, all processes of the app use no more processor time in a minute than today's app, and draw nothing: after the start, and after a tool and a price check were used and closed.",
      "The game itself was a stand-in, without a log being written. The first process, that starts the app again after a crash, isn't there in a test: it only waits.", rest, { covers: [] })
  ]
}, {
  name: 'idle-cost-long', page: true, start: 90000,
  open: start(({ game }) => ({ run: 'tools', title: `Woke idle ${game}`, saved: true, env: { WOKE_WAKES: '1' }, before, change: c => settings(c, game) })),
  parts: [
    part('idle-cost-long', 60 * (3 * LONG + 30), `Over ${LONG} minutes at rest the app costs no more than today's, after the start and after every tool was opened and closed ${ROUNDS[0]} and ${ROUNDS[1]} times, and nothing wakes it more often for it.`,
      'As idle-cost. Played only when asked for by name.', long, { covers: [], named: true })
  ]
}]
