// Runs a command when it's this one's turn: one native build at a time on Guy's laptop. Elsewhere it runs at once (lineOf).
//
//   node tools/turn.mjs cargo build --profile fast -p woke-app --bin woke-app
//
// Start it in the background and do other work: it ends when the command does, with its exit code.
//
// First come, first served, but a short one goes before a long one that came up to ten minutes earlier. What counts
// as long is told from the command (isLong); --long and --short say it yourself.
// --release-first goes before all of those: only for what the release that is being made waits for. One that runs is
// never interrupted.
// Nothing starts while Path of Exile is open: it waits, and keeps its place. --no-wait ends with exit code 3 instead.
// Nobody holds the line for ever: a command is stopped (exit code 124) after 30 minutes, a long one after 60, and
// one that does nothing at all for 5. --minutes <n> for one that needs more. Time the PC slept doesn't count.
// After two minutes of waiting it says who has the PC and since when, and again every two minutes. --patience <n>: ends
// instead (exit code 4) once it has waited n minutes, for whoever would only hear of it at the end.
// It also waits for builds started without it, but no longer than 15 minutes.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFile, execFileSync, spawn } from 'node:child_process'
import { fileURLToPath } from 'node:url'

const MINUTE = 60_000
const alive = pid => { try { process.kill(pid, 0); return true } catch (e) { return e.code === 'EPERM' } }
/** Older than this without a sign of life, and it's another program that got the same number. */
const SILENT = 10 * MINUTE
/** A living one that silent gets this long to be heard: after the PC slept, everybody looks silent at first. */
const DOUBT = 45_000
/** So much later may a short one come and still go before a long one. A long one never waits for more than those. */
const HEAD_START = 10 * MINUTE
const OUTSIDE = 15 * MINUTE
/** Between two steps of a release no long one starts: it would hold up the next step for an hour. */
const GAP = 3 * MINUTE
/** Nobody waits longer than this without being told for whom. */
const SILENCE = 2 * MINUTE

const read = f => { const m = f.match(/^(\d+)-(\d+)(?:-(short|long))?\.ticket$/); return m && { at: Number(m[1]), pid: Number(m[2]), kind: m[3] } }

const doubted = new Map()
/** The tickets still waiting or running, in order. Those left behind by something that was killed are taken away. */
export function line (dir, now = Date.now(), lives = alive) {
  const out = []
  for (const f of fs.readdirSync(dir).filter(read)) {
    const file = path.join(dir, f), at = fs.statSync(file, { throwIfNoEntry: false })?.mtimeMs
    if (at === undefined) continue
    if (lives(read(f).pid)) {
      if (now - at < SILENT) doubted.delete(file)
      else if (!doubted.has(file)) doubted.set(file, now)
      if (!doubted.has(file) || now - doubted.get(file) < DOUBT) { out.push(f); continue }
    }
    fs.rmSync(file, { force: true })
  }
  // A worktree with the first version of this file writes tickets without a kind and goes by the time alone. Both
  // have to see the same one in front, or each would wait for the other.
  const plain = out.some(f => !read(f).kind)
  const due = f => read(f).at + (!plain && read(f).kind === 'long' ? HEAD_START : 0)
  return out.sort((a, b) => due(a) - due(b) || (a < b ? -1 : 1))
}

/** So much earlier does one for the release seem to have come. As a time, every version of this file understands it. */
const FIRST = 1e12
/** `what`: the command and its worktree, for those who wait. */
export function ticket (dir, pid = process.pid, now = Date.now(), kind = 'short', first = false, what = '') {
  fs.mkdirSync(dir, { recursive: true })
  const name = `${String(first ? now - FIRST : now).padStart(15, '0')}-${pid}-${first ? 'short' : kind}.ticket`
  fs.writeFileSync(path.join(dir, name), what)
  return name
}

const minutes = ms => { const m = Math.round(ms / MINUTE); return m < 1 ? 'less than a minute' : m === 1 ? '1 minute' : `${m} minutes` }
/** Who has the PC, since when, and what one can do about it. */
export function whose (dir, mine, waited, now = Date.now(), lives = alive) {
  const own = f => { try { return fs.readFileSync(path.join(dir, f), 'utf8').trim() } catch { return '' } }
  let holder = '', since = now
  try { holder = fs.readFileSync(path.join(dir, 'turn'), 'utf8'); since = fs.statSync(path.join(dir, 'turn')).mtimeMs } catch {}
  const before = line(dir, now, lives).filter(f => f !== holder), at = before.indexOf(mine)
  return `Waited ${minutes(waited)} for the PC. ${holder ? `${own(holder) || 'A build'} has had it for ${minutes(now - since)}` : 'Nobody has the turn yet'}${at > 0 ? `, and ${at} more ${at === 1 ? 'is' : 'are'} before this one` : ''}. Don't just wait: check it on GitHub, or tell Guy what holds it up.`
}

/** True once: for the first in line, when nobody holds the turn. */
export function take (dir, mine, lives = alive) {
  // The others may have taken this one for gone.
  if (!fs.existsSync(path.join(dir, mine))) fs.writeFileSync(path.join(dir, mine), '')
  if (line(dir, Date.now(), lives)[0] !== mine) return false
  if (read(mine).kind === 'long' && Date.now() - (fs.statSync(path.join(dir, 'release'), { throwIfNoEntry: false })?.mtimeMs ?? 0) < GAP) return false
  const lock = path.join(dir, 'turn')
  try { fs.writeFileSync(lock, mine, { flag: 'wx' }); return true } catch (e) { if (e.code !== 'EEXIST') throw e }
  let holder, since
  try { holder = fs.readFileSync(lock, 'utf8'); since = fs.statSync(lock).mtimeMs } catch { return false }
  // Gone without giving it back. An empty one is being written this moment, or was when the PC went off.
  if (holder ? !line(dir, Date.now(), lives).includes(holder) : Date.now() - since > MINUTE) fs.rmSync(lock, { force: true })
  return false
}

export function leave (dir, mine) {
  const lock = path.join(dir, 'turn')
  try { if (fs.readFileSync(lock, 'utf8') === mine) fs.rmSync(lock) } catch {}
  fs.rmSync(path.join(dir, mine), { force: true })
}

/** Everything of the app optimised, or the tests of many modules. */
export function isLong (words) {
  if (words.some(w => /(^|[\\/])((affected|warm)\.mjs|make\.sh)$/.test(w))) return true
  if (!words.some(w => /(^|[\\/])cargo(\.exe)?$/.test(w))) return false
  if (words.some((w, i) => /^(--release|-r|--profile=release|--workspace|--all)$/.test(w) || (w === '--profile' && words[i + 1] === 'release'))) return true
  const named = words.filter(w => /^(-p|--package)(=|$)/.test(w)).length
  return words.includes('test') && (named === 0 || named > 2)
}

export function options (argv) {
  const o = { wait: true }, rest = [...argv]
  while (rest[0]?.startsWith('--')) {
    const f = rest.shift()
    if (f === '--long' || f === '--short') o.kind = f.slice(2)
    else if (f === '--release-first') o.first = true
    else if (f === '--no-wait') o.wait = false
    else if (f === '--minutes' && Number(rest[0]) > 0) o.minutes = Number(rest.shift())
    else if (f === '--patience' && Number(rest[0]) > 0) o.patience = Number(rest.shift())
    else throw new Error(`${f}: not an option of turn.mjs, or no number behind it`)
  }
  // For cargo.exe, which has no room for these before its own words.
  if (!o.patience && Number(process.env.WOKE_TURN_PATIENCE) > 0) o.patience = Number(process.env.WOKE_TURN_PATIENCE)
  if (process.env.WOKE_TURN_NO_WAIT) o.wait = false
  o.kind ??= isLong(rest) ? 'long' : 'short'
  o.minutes ??= o.kind === 'long' ? 60 : 30
  return { ...o, command: rest }
}

/**
 * The processor time of a program and all it started, by number: rows of [pid, parent, ms, when it began].
 * `more`: [pid, parent] that Windows doesn't know of. A script started by a script in Git Bash has a parent there
 * that is gone, but Git Bash itself still knows.
 */
export function tree (rows, root, more = []) {
  const all = new Map(rows.map(r => [r[0], r])), out = new Map(), todo = [root]
  while (todo.length) {
    const pid = todo.pop(), own = all.get(pid)
    if (!own || out.has(pid)) continue
    out.set(pid, own[2])
    // Older than its parent: another program had that number before.
    for (const [p, parent, , began] of rows) if (parent === pid && !(began < own[3])) todo.push(p)
    for (const [p, parent] of more) if (parent === pid) todo.push(p)
  }
  return out
}
/** What `ps` of Git Bash says, as [pid, parent] in Windows' own numbers. */
export function links (text) {
  const all = text.split(/\r?\n/).slice(1).map(l => l.replace(/^[A-Z ]/, ' ').trim().split(/\s+/).map(Number)).filter(r => r[3] > 0)
  const real = new Map(all.map(r => [r[0], r[3]]))
  return all.filter(r => real.has(r[1])).map(r => [r[3], real.get(r[1])])
}
/** Did anything happen between the two? Something new started, or more than a second of work a minute. */
export function worked (before, after) {
  let ms = 0
  for (const [pid, now] of after) { if (!before.has(pid)) return true; ms += now - before.get(pid) }
  return ms > 1000
}

const windows = process.platform === 'win32'
/** By its full path: whoever calls this may have any PATH. */
const system = name => path.join(process.env.SystemRoot || 'C:\\Windows', 'System32', name)
const ask = (file, args) => new Promise(resolve => execFile(file, args, { encoding: 'utf8', maxBuffer: 1 << 26, timeout: MINUTE, windowsHide: true }, (e, out) => resolve(e ? null : out)))
/** The command and all it started, or null when that can't be told. */
async function started (pid) {
  if (!windows) return null
  const [cim, ps] = await Promise.all([
    ask(system('WindowsPowerShell\\v1.0\\powershell.exe'), ['-NoProfile', '-NonInteractive', '-Command', 'Get-CimInstance Win32_Process -Property ProcessId,ParentProcessId,KernelModeTime,UserModeTime,CreationDate,Name,ExecutablePath | % { "$($_.ProcessId) $($_.ParentProcessId) $([long](($_.KernelModeTime+$_.UserModeTime)/10000)) $(if ($_.CreationDate) { $_.CreationDate.ToFileTimeUtc() } else { 0 }) $($_.Name)|$($_.ExecutablePath)" }']),
    ask('ps', [])
  ])
  if (!cim) return null
  const rows = cim.trim().split(/\r?\n/).map(l => { const p = l.split(' '); return [...p.slice(0, 4).map(Number), p.slice(4).join(' ')] })
  const out = tree(rows, pid, ps ? links(ps) : [])
  const shell = !ps && rows.find(r => out.has(r[0]) && /^(ba|da)?sh\.exe\|/i.test(r[4]))
  if (!shell) return out
  // Without Git Bash's own list, what its scripts started is out of sight. It is beside the shell, or in usr/bin.
  const at = path.dirname(shell[4].split('|')[1])
  const own = await ask(path.join(at, 'ps.exe'), []) ?? await ask(path.join(at, '..', 'usr', 'bin', 'ps.exe'), [])
  return own && tree(rows, pid, links(own))
}
/** The command with all it started. */
async function stopAll (child) {
  if (windows) for (const pid of [child.pid, ...(await started(child.pid) ?? new Map()).keys()]) { try { execFileSync(system('taskkill.exe'), ['/T', '/F', '/PID', String(pid)], { stdio: 'ignore' }) } catch {} }
  child.kill('SIGKILL')
}

function programs () {
  if (!windows || process.env.WOKE_TURN_ALONE) return []
  // The tests show it a list of their own.
  const [file, ...args] = process.env.WOKE_TURN_LIST ? [process.execPath, process.env.WOKE_TURN_LIST] : [system('tasklist.exe'), '/fo', 'csv', '/nh']
  for (let i = 0; i < 3; i++) { try { return execFileSync(file, args, { encoding: 'utf8', windowsHide: true }).split('\n').map(l => l.split('"')[1] ?? '') } catch {} }
  // No reason to build nothing at all.
  return []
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
      if (spent >= minutes * MINUTE) { console.error(`Stopped: it ran for ${minutes} minutes and held up the line. More time: --minutes <n>.`); await stopAll(child); return 124 }
      const after = await started(child.pid)
      if (done || !after) { before = null; still = 0; continue }
      still = before && !worked(before, after) ? still + 1 : 0
      before = after
      if (still >= 5) { console.error('Stopped: it hangs. Nothing it started did any work for 5 minutes.'); await stopAll(child); return 124 }
    }
  })()
  const code = await ended
  return await watch ?? code
}

/**
 * Asks whether this was started by a command that has the turn: it would wait for itself. Its ticket says so, not the
 * file `turn`: that may be another's after the PC slept. The first version of this file doesn't tell what it starts, so
 * for a holder with that one it is looked up. Asked again and again, as a ticket can be gone for half a minute.
 */
export function above (dir) {
  const ticket = process.env.WOKE_TURN
  let seen, sure = false, next = 0, unsure = 0
  return async () => {
    if (ticket && read(ticket) && fs.existsSync(path.join(dir, ticket))) return true
    let holder
    try { holder = fs.readFileSync(path.join(dir, 'turn'), 'utf8') } catch { return false }
    if (!read(holder) || read(holder).kind) return false
    if (holder !== seen) { seen = holder; sure = false; next = 0; unsure = 0 }
    if (sure || Date.now() < next) return false
    const all = await started(read(holder).pid)
    if (all) { sure = true; return all.has(process.pid) }
    // Can't tell. That version has no time limit: rather two builds at once than a line that never moves.
    unsure ||= Date.now(); next = Date.now() + 30_000
    return Date.now() - unsure > 10 * MINUTE
  }
}

/** Beside the worktree's own git files, for times.mjs: what a feature waited and built. */
function keep (from, waited, words) {
  try {
    const f = execFileSync('git', ['rev-parse', '--git-path', 'woke-times'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'], windowsHide: true, timeout: 5000 }).trim()
    fs.appendFileSync(f, JSON.stringify({ what: 'build', from, to: Date.now(), waited, words }) + '\n')
  } catch {}
}

/** `refuse`: without a turn already, it only says this. */
const LINE = 'C:\\GitHub\\woke\\cache\\build-line'
/**
 * The folder of the line; none on a machine that needs no line. It is for Guy's laptop, whose 16 GB hold one build at a
 * time, and none beside the game. The devbox, the PC at home and GitHub's machines build at once, as many as come.
 */
export function lineOf (env = process.env, memory = os.totalmem(), there = windows && fs.existsSync(path.dirname(LINE))) {
  return env.WOKE_BUILD_LINE || (there && memory < 24 * 2 ** 30 ? LINE : null)
}

export async function main (argv, refuse) {
  let o
  try { o = options(argv) } catch (e) { console.error(e.message); return 2 }
  if (!o.command.length) { console.error('node tools/turn.mjs [--short | --long | --release-first] [--minutes <n>] [--patience <n>] [--no-wait] <command>'); return 2 }
  const dir = lineOf(), look = Number(process.env.WOKE_TURN_LOOK) || MINUTE
  const what = `${o.command.map(w => path.basename(w)).join(' ').slice(0, 120)} (${process.cwd().replaceAll('\\', '/').match(/\/wt\/([^/]+)/)?.[1] ?? process.cwd()})`
  if (!dir) {
    const start = Date.now()
    try { const code = await run(o.command, o.minutes, {}, look); keep(start, 0, what); return code } catch (e) { console.error(e.message); return 1 }
  }
  const has = above(dir)
  try { if (await has()) return await run(o.command, o.minutes, {}, look) } catch (e) { console.error(e.message); return 1 }
  if (refuse) { console.error(refuse); return 2 }

  const mine = ticket(dir, process.pid, Date.now(), o.kind, o.first, what), began = Date.now()
  const beat = setInterval(() => { try { fs.writeFileSync(path.join(dir, mine), what) } catch {} }, 30_000)
  const out = code => {
    clearInterval(beat); leave(dir, mine)
    if (o.first) try { fs.writeFileSync(path.join(dir, 'release'), '') } catch {}
    return code
  }
  let told = 0
  /** Says for whom it waits, and whether that was long enough. */
  const enough = () => {
    const waited = Date.now() - began, over = o.patience && waited >= o.patience * MINUTE
    if (over || waited - told >= SILENCE) { told = waited; console.error(whose(dir, mine, waited)) }
    if (over) keep(began, waited, what)
    return over
  }
  for (const s of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.on(s, () => process.exit(out(1)))
  let said
  const say = (key, text) => { if (said !== key) { console.error(text); said = key } }
  const playing = () => programs().some(p => /^PathOfExile/i.test(p))
  try {
    if (o.wait && playing()) console.error('Path of Exile is open: nothing starts here until it is closed. In a hurry, use GitHub.')
    while (!take(dir, mine)) {
      if (await has()) return out(await run(o.command, o.minutes, {}, look))
      const before = line(dir).indexOf(mine)
      say(before, before > 0 ? `${before} before this one.` : 'Next. Another one is still running.')
      if (!o.wait && playing()) { console.error('Path of Exile is open: no builds here now.'); return out(3) }
      if (enough()) return out(4)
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
      if (enough()) return out(4)
      await wait(3000)
    }
    const start = Date.now(), waited = Math.round((start - began) / 1000)
    const code = await run(o.command, o.minutes, { WOKE_TURN: mine }, look)
    keep(began, start - began, what)
    console.error(`Waited ${waited} s, ran ${Math.round((Date.now() - start) / 1000)} s.`)
    return out(code)
  } catch (e) { console.error(e.message); return out(1) }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) process.exit(await main(process.argv.slice(2)))
