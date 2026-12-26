// Runs a command when it's this one's turn: one native build at a time on a PC.
//
//   node tools/turn.mjs cargo build --profile fast -p woke-app --bin woke-app
//
// Start it in the background and do other work: it ends when the command does, with its exit code.
//
// First come, first served, but a short one goes before a long one that came up to ten minutes earlier. What counts
// as long is told from the command (isLong); --long and --short say it yourself.
// Nothing starts while Path of Exile is open: it waits, and keeps its place. --no-wait ends with exit code 3 instead.
// Nobody holds the line for ever: a command is stopped (exit code 124) after 30 minutes, a long one after 60, and
// one that does nothing at all for 5. --minutes <n> for one that needs more. Time the PC slept doesn't count.
// It also waits for builds started without it, but no longer than 15 minutes.
import fs from 'node:fs'
import path from 'node:path'
import { execFile, execFileSync, spawn } from 'node:child_process'
import { fileURLToPath } from 'node:url'

const MINUTE = 60_000
const alive = pid => { try { process.kill(pid, 0); return true } catch (e) { return e.code === 'EPERM' } }
/** Older than this without a sign of life, and it's another program that got the same number. */
const SILENT = 10 * MINUTE
/** So much later may a short one come and still go before a long one. A long one never waits for more than those. */
const HEAD_START = 10 * MINUTE
const OUTSIDE = 15 * MINUTE

const read = f => { const m = f.match(/^(\d+)-(\d+)(?:-(short|long))?\.ticket$/); return m && { at: Number(m[1]), pid: Number(m[2]), kind: m[3] } }

/** The tickets still waiting or running, in order. Those left behind by something that was killed are taken away. */
export function line (dir, now = Date.now(), lives = alive) {
  const out = []
  for (const f of fs.readdirSync(dir).filter(read)) {
    const file = path.join(dir, f), at = fs.statSync(file, { throwIfNoEntry: false })?.mtimeMs
    if (at === undefined) continue
    if (lives(read(f).pid) && now - at < SILENT) out.push(f)
    else fs.rmSync(file, { force: true })
  }
  // A worktree with the first version of this file writes tickets without a kind and goes by the time alone. Both
  // have to see the same one in front, or each would wait for the other.
  const plain = out.some(f => !read(f).kind)
  const due = f => read(f).at + (!plain && read(f).kind === 'long' ? HEAD_START : 0)
  return out.sort((a, b) => due(a) - due(b) || (a < b ? -1 : 1))
}

export function ticket (dir, pid = process.pid, now = Date.now(), kind = 'short') {
  fs.mkdirSync(dir, { recursive: true })
  const name = `${String(now).padStart(15, '0')}-${pid}-${kind}.ticket`
  fs.writeFileSync(path.join(dir, name), '')
  return name
}

/** True once: for the first in line, when nobody holds the turn. */
export function take (dir, mine, lives = alive) {
  // Woken from sleep, the others may have taken this one for gone.
  if (!fs.existsSync(path.join(dir, mine))) fs.writeFileSync(path.join(dir, mine), '')
  if (line(dir, Date.now(), lives)[0] !== mine) return false
  const lock = path.join(dir, 'turn')
  try { fs.writeFileSync(lock, mine, { flag: 'wx' }); return true } catch (e) { if (e.code !== 'EEXIST') throw e }
  let holder
  try { holder = fs.readFileSync(lock, 'utf8') } catch { return false }
  // Gone without giving it back. An empty one is being written this moment.
  if (holder && !line(dir, Date.now(), lives).includes(holder)) fs.rmSync(lock, { force: true })
  return false
}

export function leave (dir, mine) {
  const lock = path.join(dir, 'turn')
  try { if (fs.readFileSync(lock, 'utf8') === mine) fs.rmSync(lock) } catch {}
  fs.rmSync(path.join(dir, mine), { force: true })
}

/** Everything of the app optimised, or the tests of many modules. */
export function isLong (words) {
  if (words.some(w => /^(--release|--workspace|--all)$/.test(w) || /(^|[\\/])(affected|warm)\.mjs$/.test(w))) return true
  return words.includes('test') && words.filter(w => w === '-p' || w === '--package').length > 2
}

export function options (argv) {
  const o = { wait: true }, rest = [...argv]
  while (rest[0]?.startsWith('--')) {
    const f = rest.shift()
    if (f === '--long' || f === '--short') o.kind = f.slice(2)
    else if (f === '--no-wait') o.wait = false
    else if (f === '--minutes' && Number(rest[0]) > 0) o.minutes = Number(rest.shift())
    else throw new Error(`${f}: not an option of turn.mjs, or no number behind it`)
  }
  o.kind ??= isLong(rest) ? 'long' : 'short'
  o.minutes ??= o.kind === 'long' ? 60 : 30
  return { ...o, command: rest }
}

/** The processor time of a program and all it started, by number: rows of [pid, parent, ms]. */
export function tree (rows, root) {
  const out = new Map(), todo = [root]
  while (todo.length) {
    const pid = todo.pop()
    for (const [p, parent, ms] of rows) {
      if (p === pid && !out.has(p)) out.set(p, ms)
      if (parent === pid && p !== pid && !out.has(p)) todo.push(p)
    }
  }
  return out
}
/** Did anything happen between the two? Something new started, or more than a second of work a minute. */
export function worked (before, after) {
  let ms = 0
  for (const [pid, now] of after) { if (!before.has(pid)) return true; ms += now - before.get(pid) }
  return ms > 1000
}

const windows = process.platform === 'win32'
const rows = () => new Promise(resolve => {
  if (!windows) return resolve(null)
  const ask = 'Get-CimInstance Win32_Process -Property ProcessId,ParentProcessId,KernelModeTime,UserModeTime | % { "$($_.ProcessId) $($_.ParentProcessId) $([long](($_.KernelModeTime+$_.UserModeTime)/10000))" }'
  execFile('powershell', ['-NoProfile', '-NonInteractive', '-Command', ask], { encoding: 'utf8', maxBuffer: 1 << 26, timeout: MINUTE, windowsHide: true }, (e, out) => resolve(e ? null : out.trim().split(/\r?\n/).map(l => l.split(' ').map(Number))))
})
/** The command with all it started. */
function stopAll (child) {
  if (windows) { try { execFileSync('taskkill', ['/T', '/F', '/PID', String(child.pid)], { stdio: 'ignore' }) } catch {} }
  child.kill('SIGKILL')
}

function programs () {
  if (!windows || process.env.WOKE_TURN_ALONE) return []
  return execFileSync('tasklist', ['/fo', 'csv', '/nh'], { encoding: 'utf8', windowsHide: true }).split('\n').map(l => l.split('"')[1] ?? '')
}
const wait = ms => new Promise(resolve => setTimeout(resolve, ms))

/** Runs it, and stops it when its time is up or it hangs. `look` is the time between two looks. */
async function run ([command, ...args], minutes, env, look) {
  const child = spawn(command, args, { stdio: 'inherit', env: { ...process.env, ...env } })
  const ended = new Promise((resolve, reject) => child.on('error', reject).on('exit', c => resolve(c ?? 1)))
  let done = false, spent = 0, still = 0, before = null, last = Date.now()
  ended.catch(() => {}).finally(() => { done = true })
  const watch = (async () => {
    while (!done) {
      await Promise.race([wait(look), ended.catch(() => {})])
      if (done) return
      // A PC that slept: only one look's time counts.
      const now = Date.now(); spent += Math.min(now - last, 2 * look); last = now
      if (spent >= minutes * MINUTE) { console.error(`Stopped: it ran for ${minutes} minutes and held up the line. More time: --minutes <n>.`); stopAll(child); return 124 }
      const all = await rows()
      if (done || !all) { before = null; still = 0; continue }
      const after = tree(all, child.pid)
      still = before && !worked(before, after) ? still + 1 : 0
      before = after
      if (still >= 5) { console.error('Stopped: it hangs. Nothing it started did any work for 5 minutes.'); stopAll(child); return 124 }
    }
  })()
  const code = await ended
  return await watch ?? code
}

async function main (argv) {
  let o
  try { o = options(argv) } catch (e) { console.error(e.message); return 2 }
  if (!o.command.length) { console.error('node tools/turn.mjs [--short | --long] [--minutes <n>] [--no-wait] <command>'); return 2 }
  const dir = process.env.WOKE_BUILD_LINE || 'C:\\GitHub\\woke\\cache\\build-line'
  const look = Number(process.env.WOKE_TURN_LOOK) || MINUTE
  // Started by a command that has the turn: it would wait for itself.
  const above = process.env.WOKE_TURN
  try { if (above && fs.readFileSync(path.join(dir, 'turn'), 'utf8') === above) return await run(o.command, o.minutes, {}, look) } catch (e) { if (e.code !== 'ENOENT') { console.error(e.message); return 1 } }

  const mine = ticket(dir, process.pid, Date.now(), o.kind), began = Date.now()
  const beat = setInterval(() => { try { fs.writeFileSync(path.join(dir, mine), '') } catch {} }, 30_000)
  const out = code => { clearInterval(beat); leave(dir, mine); return code }
  for (const s of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.on(s, () => process.exit(out(1)))
  let said
  const say = (key, text) => { if (said !== key) { console.log(text); said = key } }
  try {
    while (!take(dir, mine)) {
      const before = line(dir).indexOf(mine)
      say(before, `${before} before this one.`)
      if (!o.wait && programs().some(p => /^PathOfExile/i.test(p))) { console.error('Path of Exile is open: no builds here now.'); return out(3) }
      await wait(2000)
    }
    // Now nobody in the line starts one; what still runs came from outside it.
    let since = Date.now(), closed = 2
    for (;;) {
      const now = programs()
      if (now.some(p => /^PathOfExile/i.test(p))) {
        if (!o.wait) { console.error('Path of Exile is open: no builds here now.'); return out(3) }
        say('game', 'First in line. Path of Exile is open: this starts when it is closed. In a hurry, use GitHub.')
        since = Date.now(); closed = 0
      } else if (closed < 2) closed++ // Twice in a row: it may only be starting again.
      else if (now.some(p => /^(cargo|rustc)\.exe$/i.test(p)) && Date.now() - since < OUTSIDE) say('outside', 'First in line. A build started outside the line is still running.')
      else break
      await wait(3000)
    }
    const waited = Math.round((Date.now() - began) / 1000), start = Date.now()
    const code = await run(o.command, o.minutes, { WOKE_TURN: mine }, look)
    console.log(`Waited ${waited} s, ran ${Math.round((Date.now() - start) / 1000)} s.`)
    return out(code)
  } catch (e) { console.error(e.message); return out(1) }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) process.exit(await main(process.argv.slice(2)))
