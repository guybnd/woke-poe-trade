// A place in line for joining (join.mjs). Whoever comes first goes in first: a feature that is being tested isn't overtaken
// by the next one, which made it test again. Those behind test their own code meanwhile, and wait only before they push.
//
// - A place is a file on Guy's devbox, in native-line: who, since when, and which modules. It goes when that join ends,
//   however it ends, and counts for 20 minutes at most: longer nobody waits, neither for it nor in it.
// - What says --behind (clean-up) lets every feature go first.
// - What tests nothing and changes nothing that others test, as most tools, waits for nobody: it costs the others seconds,
//   and waited 13 minutes itself, as each new feature went first.
// - A feature goes past others when neither changes anything the other has to test.
// - Who joins another release's branch (--into) has nothing to do with it.
// - No devbox, or it doesn't answer: there is no line, and joining goes as it did without one.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { spawn } from 'node:child_process'
import { devbox, reach } from './devbox.mjs'

const LIMIT = 20 * 60_000, QUIET = 40_000
const wait = ms => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms)

/** Who goes before `me`, of all in line. It is sent to the devbox as text, as is `hold`: they use nothing from outside. */
export function ahead (me, others, now, limit) {
  const hit = (a, b) => a.length && b.length && (a.includes('*') || b.includes('*') || a.some(m => b.includes(m)))
  const before = (a, b) => a.behind !== b.behind ? !a.behind : a.since !== b.since ? a.since < b.since : a.pid < b.pid
  if (now - me.since > limit || !(me.tests.length + me.reaches.length)) return []
  return others.filter(o => o.pid !== me.pid && o.into === me.into && now - o.since <= limit && before(o, me) && (me.behind || hit(o.tests, me.reaches) || hit(me.tests, o.reaches)))
}
/** Runs there as long as the join does: when that ends, stdin does too. Says who is ahead, every 5 s and when it changes. */
function hold ({ dir, limit, ...me }, ahead) {
  const fs = require('fs'), path = require('path')
  fs.mkdirSync(dir, { recursive: true })
  Object.assign(me, { pid: process.pid, since: Date.now() })
  const mine = path.join(dir, `${me.pid}.json`), end = () => { fs.rmSync(mine, { force: true }); process.exit() }
  fs.writeFileSync(`${mine}.new`, JSON.stringify(me)); fs.renameSync(`${mine}.new`, mine)
  for (const e of ['end', 'close', 'error']) process.stdin.on(e, end)
  for (const s of ['SIGTERM', 'SIGINT', 'SIGHUP']) process.on(s, end)
  process.stdout.on('error', end); process.stdin.resume()
  const there = f => {
    try {
      const o = JSON.parse(fs.readFileSync(path.join(dir, f), 'utf8'))
      try { process.kill(o.pid, 0) } catch (e) { if (e.code === 'ESRCH') { fs.rmSync(path.join(dir, f), { force: true }); return [] } }
      return [o]
    } catch { return [] }
  }
  let last, said = 0
  const look = () => {
    const line = JSON.stringify(ahead(me, fs.readdirSync(dir).filter(f => f.endsWith('.json')).flatMap(there), Date.now(), limit).map(o => [o.branch, o.since]))
    if (line !== last || Date.now() - said > 5000) { process.stdout.write(line + '\n'); last = line; said = Date.now() }
  }
  look(); setInterval(look, 500)
}

/** `me`: { branch, into, behind, tests, reaches }. Null without a line. `turn` waits until nobody is ahead: true when it had to. */
export function takePlace (cwd, me, { box = devbox(cwd), say = console.log, limit = LIMIT, patience = 12_000, pause = wait } = {}) {
  if (!box) return null
  const got = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-line-')), file = path.join(got, 'line'), out = fs.openSync(file, 'w')
  const code = `(${hold})(${JSON.stringify({ ...me, dir: `${box.work}/native-line`, limit })}, ${ahead})`
  // As one word without quotes or spaces, for the shell there.
  const [program, args] = box.host ? ['ssh', [...reach(box), '-o', 'ServerAliveInterval=15', box.host, `node -e "eval(Buffer.from('${Buffer.from(code).toString('base64')}','base64').toString())"`]] : [process.execPath, ['-e', code]]
  const child = spawn(program, args, { stdio: ['pipe', out, 'ignore'], windowsHide: true })
  child.on('error', () => {}); child.stdin.on('error', () => {}); child.unref(); child.stdin.unref?.()
  fs.closeSync(out)
  const done = () => { child.kill(); try { fs.rmSync(got, { recursive: true, force: true, maxRetries: 5 }) } catch {} }
  const last = () => { const lines = fs.readFileSync(file, 'utf8').split('\n').slice(0, -1); return { n: lines.length, who: lines.length ? JSON.parse(lines.at(-1)) : null } }
  const from = Date.now()
  while (!last().n) if (Date.now() - from > patience) { say('The line for joining can\'t be reached: this goes on without a place in it.'); done(); return null } else pause(100)
  const names = who => who.map(([branch, since]) => `${branch} (since ${new Date(since).toTimeString().slice(0, 5)})`).join(', ')
  if (last().who.length) say(`In line behind ${names(last().who)}. The tests of this one run meanwhile.`)
  return {
    done,
    turn () {
      const began = Date.now(); let seen = 0, heard = began, told, waited = false
      while (Date.now() - began <= limit) {
        const { n, who } = last()
        if (!who.length) return waited
        if (n !== seen) { seen = n; heard = Date.now() } else if (Date.now() - heard > QUIET) return say('The line for joining went away: not waiting any longer.'), true
        waited = true
        if (names(who) !== told) say(`Waiting for ${told = names(who)}. Then only what theirs reaches is tested again.`)
        pause(500)
      }
      return true
    }
  }
}
