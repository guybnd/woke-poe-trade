// Throwaway: runs the fix check and the fault 2 logging, and writes one summary.
//   node electron/windows/laptop.mjs     (from testing/)
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
const out = 'overlay-traces'
fs.mkdirSync(out, { recursive: true })
const summary = []
const say = (l) => { console.log(l); summary.push(l) }
const clean = (t) => t.replace(/[A-Z]:[\\/][^\s)"]*[\\/]/g, '')
const RUNS = [['check-1', {}], ['check-2', {}], ['check-3', {}], ['stress-idle', { STRESS: '1', LOAD: '0' }], ['stress-busy', { STRESS: '1', LOAD: '12' }]]
let shown = 0
for (const [name, env] of RUNS) {
  const r = spawnSync(process.execPath, ['electron/windows/game-test.mjs'], { env: { ...process.env, ...env }, encoding: 'utf8', maxBuffer: 1 << 29, timeout: 900000 })
  const text = clean(r.stdout + r.stderr)
  fs.writeFileSync(`${out}/${name}.txt`, text)
  const lines = text.split(/\r?\n/)
  say(`== ${name}: exit ${r.status}`)
  if (r.status === 2) { say(text.slice(0, 500)); break }
  for (const l of lines) if (/WRONG|all right|wrong$|NOT CHECKED|^Path of Exile/.test(l) || (!env.STRESS && /ok .*(still|refuses|takes clicks again|brings it back)/.test(l))) say('  ' + l.slice(0, 260))
  const count = (re) => lines.filter(l => re.test(l)).length
  say(`  C module: ${count(/ C event [0-9a-f]+ /)} events, ${count(/ C event dropped/)} dropped, ${count(/ C timer sees/)} seen by the timer only (${count(/ C timer sees.*msaa=0/)} of them with msaa=0)`)
  // Around the first few misses and dropped events: everything, in order of time.
  const ev = lines.map(l => /^@(\d+) (.*)/.exec(l)).filter(Boolean).map(m => [Number(m[1]), m[2]]).sort((a, b) => a[0] - b[0])
  const marks = ev.filter(([, l]) => /^WRONG HIDE|^C event dropped|^WRONG another program/.test(l)).sort((a, b) => /WRONG/.test(b[1]) - /WRONG/.test(a[1])).slice(0, 4)
  for (const [t, l] of marks) {
    if (shown++ >= 6) break
    say(`  -- ${l.slice(0, 80)}`)
    const before = /WRONG/.test(l) ? 2400 : 300
    for (const [a, b] of ev) if (a > t - before && a < t + 300 && !/MOVERESIZE|done vis|isFocused/.test(b)) say(`  ${a - t} ${b.slice(0, 150)}`)
  }
}
fs.writeFileSync(`${out}/summary.txt`, summary.join('\n'))
console.log(`\nSaved ${out}/summary.txt`)
