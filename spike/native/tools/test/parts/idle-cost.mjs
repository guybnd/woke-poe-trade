// What the app costs while nothing happens: a minute with the stand-in game in front, after the start and
// again after a tool and a price check were used and closed. WOKE_WAKES has the app write a line a minute
// with its processor time and what woke it (crates/app/src/wakes.rs).
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { part, start } from '../player.mjs'
import { sleep } from '../session.mjs'

/**
 * Today's app, measured on the laptop: ms of processor time in such a minute, all its processes together.
 * Never raised. By Windows' clock, which counts in steps of 15.6 ms: there is no figure by cycles for today's
 * app, so the native app's is only told.
 */
export const TODAY = { 1: { start: 78, tools: 188 }, 2: { start: 31, tools: 78 } }
const ITEM = { 1: 'items/rare-belt-catalysed.txt', 2: 'poe2/RareWaystoneT15Corrupted.txt' }
const LIB = 'woke-regex-library'

/** The app's line, or null: `{ ms, cycles, split, counts }`. */
export function read (line) {
  const m = /wakes in (\d+) s: (\d+) ms, by cycles ([\d.]+) \((.*?)\); (.*)$/.exec(line)
  if (!m) return null
  const counts = {}
  if (m[5] !== 'nothing woke') for (const c of m[5].split(', ')) { const at = c.lastIndexOf(' '); counts[c.slice(0, at)] = Number(c.slice(at + 1)) }
  return { seconds: Number(m[1]), ms: Number(m[2]), cycles: Number(m[3]), split: m[4], counts }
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

const lines = s => s.log.filter(l => l.includes('app: wakes in ')).length
/** The `n`th minute's line from now on. The one under way has what was done before in it, so 2 is the first whole one. */
async function minute (p, s, n) {
  const from = lines(s)
  if (!await p.wait(() => lines(s) >= from + n, (n + 1) * 60000, 500)) throw new NotReached("the app didn't write what woke it: a build from before WOKE_WAKES")
  return read(s.log.filter(l => l.includes('app: wakes in ')).at(-1))
}

export default [{
  name: 'idle-cost', page: true, start: 60000,
  open: start(({ game }) => ({ run: 'check', title: `Woke idle ${game}`, saved: true, env: { WOKE_WAKES: '1' } })),
  parts: [
    part('idle-cost', 720, "With nothing open and the game in front, all processes of the app use no more processor time in a minute than today's app, and draw nothing: after the start, and after a tool and a price check were used and closed.",
      "The game itself was a stand-in, without a log being written. The first process, that starts the app again after a crash, isn't there in a test: it only waits.", async (p, finds, ctx, s) => {
        const said = []
        const rests = async (when, n, most) => {
          await p.act('move 5 5')
          if (!await p.front()) throw new NotReached("the game isn't in front")
          const r = await minute(p, s, n)
          said.push(`PoE ${ctx.game}, ${when}: ${r.ms} ms, by cycles ${r.cycles} (${r.split}). ${Object.entries(r.counts).map(([what, k]) => `${what} ${k}`).join(', ')}`)
          for (const c of judge(when, r, most)) finds.check(...c)
        }
        await rests('after the start', 2, TODAY[ctx.game].start)

        await p.must(LIB, 'regex library')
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
      }, { covers: [] })
  ]
}]
