// Throwaway: replays the starts that missed the game coming to the front, with
// the C module's decisions logged from launch, and writes one summary.
//   node electron/windows/laptop.mjs [rounds]     (from testing/)
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { summarise } from './laptop-summary.mjs'
const out = path.resolve('overlay-replay')
const rounds = Number(process.argv[2]) || 80
const testFile = process.env.WOKE_REPLAY_TEST ?? 'electron/windows/game-test.mjs'
fs.rmSync(out, { recursive: true, force: true })
fs.mkdirSync(out, { recursive: true })
const summary = []
const say = (l) => { console.log(l); summary.push(l); fs.writeFileSync(path.join(out, 'summary.txt'), summary.join('\n') + '\n') }
const total = { missed: 0, events: 0, dropped: 0, timer: 0, timerNo: 0, other: 0 }
let shown = 0
const began = Date.now()
for (let n = 1; n <= rounds; n++) {
  // Both misses were PoE 2 starts: three of those for each PoE 1 one.
  const game = n % 4 ? 'poe2' : 'poe1'
  const cLog = path.join(out, `${n}-${game}-c.log`) // straight to a kept folder, line by line
  const r = spawnSync(process.execPath, [testFile, game], { env: { WOKE_TEST_TITLE: 'Woke overlay test', ...process.env, REPLAY: '1', WOKE_C_LOG: cLog }, encoding: 'utf8', maxBuffer: 1 << 29, timeout: 120000 })
  const text = (r.stdout + r.stderr).replace(/[A-Z]:[\\/][^\s)"]*[\\/]/g, '')
  fs.writeFileSync(path.join(out, `${n}-${game}.txt`), text)
  const c = fs.existsSync(cLog) ? fs.readFileSync(cLog, 'utf8') : ''
  const s = summarise(text, c)
  for (const k in total) total[k] += s[k]
  if (r.status === 2) { say(text.slice(0, 500)); break }
  if (!s.events) { say(`STOPPED at round ${n}: the C module logged nothing (log ${c.length} bytes, exit ${r.status}). Nothing after this would count.\n${text.slice(-1500)}`); process.exitCode = 3; break }
  if (s.wrong.length || r.status) say(`== round ${n} ${game}: exit ${r.status}\n${s.wrong.join('\n')}`)
  for (const m of s.shots) if (m.missed || shown < 3) { if (!m.missed) shown++; say(`-- round ${n} ${game}, ${m.what}\n${m.lines.join('\n')}`) }
  if (n % 10 === 0) console.log(`${n} of ${rounds}, ${Math.round((Date.now() - began) / 1000)} s, ${total.missed} missed`)
  // Two misses caught with their log are enough.
  if (total.missed >= 2) { say(`Enough: ${total.missed} missed by round ${n}`); break }
}
say(`TOTAL ${JSON.stringify(total)} in ${Math.round((Date.now() - began) / 1000)} s`)
