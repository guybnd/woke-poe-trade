// Whether the app keeps more memory each time its windows are opened and closed. Some 40 minutes a game, so it
// is played only when asked for by name: node tools/test/run.mjs --only memory-rounds
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { part, start } from '../player.mjs'
import { sleep } from '../session.mjs'
import { before, check, round as everyWindow, settings, windowsOf } from '../rounds.mjs'
import { allShut } from './tool-windows.mjs'

export const ITEM = { 1: 'items/rare-belt-catalysed.txt', 2: 'poe2/RareWaystoneT15Corrupted.txt' }
/** Weighed after these. After each a new page takes the old one's place, so the first three also say what that leaves behind. */
export const WEIGHED = [1, 2, 3, 10]
/** What ten rounds may leave more than one does, in MB: the same state differs by 2 or 3 from one start to the next. */
export const MOST = 8

/** The app's line of `WOKE_MEMORY`, or null: `{ all, app, page, used, held, rest }` in MB. */
export function read (line) {
  const m = /memory now: (\d+) MB \((.*?)\); app: heaps (\d+) of (\d+),.*? rest (\d+),/.exec(line)
  if (!m) return null
  const of = kind => m[2].split(', ').filter(w => w.startsWith(`${kind} `)).reduce((n, w) => n + Number(w.slice(kind.length + 1)), 0)
  return { all: Number(m[1]), app: of('app'), page: of('page'), used: Number(m[3]), held: Number(m[4]), rest: Number(m[5]) }
}
/** `[name, ok, what was seen]`. `seen`: what was read, by the number of rounds before it. */
export function judge (seen) {
  const last = WEIGHED.at(-1), more = seen[last].app - seen[1].app
  return [`the app's own process holds no more than ${MOST} MB more after ${last} rounds than after one`, more <= MOST, `${more} MB more: ${Object.entries(seen).map(([n, r]) => `${r.app} after ${n}`).join(', ')}`]
}

/** Every window of the game, whoever draws it, and the price check, opened and shut once. */
export async function round (p, finds, game, n) {
  // After a rest a new page may have taken the old one's place.
  await p.look()
  const hand = { act: l => p.act(l), js: c => p.js(c).catch(() => null), places: () => p.places('overlay'), dpi: p.ctx.screen.dpi }
  const { opened, wrong } = await everyWindow(hand, game)
  finds.check(`round ${n}: all ${windowsOf(game).length} windows open and shut`, !wrong.length, `${opened} opened. ${wrong.join('; ')}`)
  p.mark()
  if (!await check(hand, () => p.wait(() => p.said('check: copied'), 6000))) finds.check(`the price check comes in round ${n}`, false)
  await p.tidy()
  p.mark()
}
const data = part('tool-data', 300, 'Every window of the app opens from All tools and shuts by its own cross, one after the other, and a price check after them; and all of it once more.', 'What is in them: each has parts of its own.', async (p, finds, ctx) => {
  await allShut(p)
  await p.item(ITEM[ctx.game])
  for (const n of [1, 2]) await round(p, finds, ctx.game, n)
}, { covers: ['tool-data'] })

export default [{
  name: 'memory-rounds', page: true, start: 90000,
  open: start(({ game }) => ({ run: 'tools', title: `Woke memory ${game}`, saved: true, env: { WOKE_MEMORY: '10' }, before, change: c => settings(c, game) })),
  parts: [
    part('memory-rounds', 3000, "With every tool, the price check and the loot filter opened and closed ten times, the app's own process holds as much as after one time.",
      "What the first time leaves is only written down, in memory-rounds.md, and so is the page's.", async (p, finds, ctx, s) => {
        const seen = {}, told = []
        const weigh = async n => {
          await p.act('move 5 5')
          if (!await p.front()) throw new NotReached("the game isn't in front")
          // It gives back what it can 50 s after the price check closed, the loot filter's window may do so before that.
          if (n && !await p.wait(() => p.said('memory: spare parts given back'), 150000, 500)) throw new NotReached("the app didn't give back its memory after the last window")
          await sleep(n ? 50000 : 75000)
          const from = s.log.length, line = await p.wait(() => s.log.slice(from).find(l => read(l)), 30000, 500)
          if (!line) throw new NotReached("the app didn't write what it holds: a build from before WOKE_MEMORY")
          seen[n] = read(line)
          told.push(`After ${n} rounds: ${line.slice(line.indexOf('memory now: ') + 12)}`)
          // Said once: which blocks our heaps hold then, by size.
          const blocks = s.log.findLast(l => l.includes('heap blocks under '))
          if (blocks) told.push(blocks.slice(blocks.indexOf('heap blocks under ')))
        }
        await allShut(p)
        await weigh(0)
        await p.item(ITEM[ctx.game])
        for (let n = 1; n <= WEIGHED.at(-1); n++) {
          await round(p, finds, ctx.game, n)
          if (WEIGHED.includes(n)) await weigh(n)
        }
        fs.appendFileSync(path.join(ctx.results, 'memory-rounds.md'), `PoE ${ctx.game}\n\n${told.join('\n\n')}\n\n`)
        finds.check(...judge(seen))
      }, { covers: [], named: true })
  ]
}, {
  name: 'tool-data', page: true, start: 60000, parts: [data],
  open: start(({ game }) => ({ run: 'tools', title: `Woke tools ${game}`, saved: true, before, change: c => settings(c, game) }))
}]
