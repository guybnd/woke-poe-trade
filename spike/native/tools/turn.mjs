// Runs a command when it's this one's turn: one native build at a time on a PC, first come, first served.
//
//   node tools/turn.mjs cargo build --profile fast -p woke-app --bin woke-app
//
// Start it in the background and do other work: it ends when the command does, with its exit code.
// It also waits for builds started without it, and won't start while Path of Exile is open (exit code 3).
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync, spawn } from 'node:child_process'
import { fileURLToPath } from 'node:url'

const alive = pid => { try { process.kill(pid, 0); return true } catch (e) { return e.code === 'EPERM' } }
/** Older than this without a sign of life, and it's another program that got the same number. */
const SILENT = 10 * 60_000

/** The tickets still waiting or running, in order. Those left behind by something that was killed are taken away. */
export function line (dir, now = Date.now(), lives = alive) {
  const out = []
  for (const f of fs.readdirSync(dir).filter(f => f.endsWith('.ticket')).sort()) {
    const file = path.join(dir, f), at = fs.statSync(file, { throwIfNoEntry: false })?.mtimeMs
    if (at === undefined) continue
    if (lives(Number(f.split('-')[1].split('.')[0])) && now - at < SILENT) out.push(f)
    else fs.rmSync(file, { force: true })
  }
  return out
}

export function ticket (dir, pid = process.pid, now = Date.now()) {
  fs.mkdirSync(dir, { recursive: true })
  const name = `${String(now).padStart(15, '0')}-${pid}.ticket`
  fs.writeFileSync(path.join(dir, name), '')
  return name
}

/** True once: for the first in line, when nobody holds the turn. */
export function take (dir, mine, lives = alive) {
  if (line(dir, Date.now(), lives)[0] !== mine) return false
  const lock = path.join(dir, 'turn')
  try { fs.writeFileSync(lock, mine, { flag: 'wx' }); return true } catch (e) { if (e.code !== 'EEXIST') throw e }
  const holder = fs.readFileSync(lock, 'utf8')
  // Gone without giving it back. An empty one is being written this moment.
  if (holder && !line(dir, Date.now(), lives).includes(holder)) fs.rmSync(lock, { force: true })
  return false
}

export function leave (dir, mine) {
  const lock = path.join(dir, 'turn')
  try { if (fs.readFileSync(lock, 'utf8') === mine) fs.rmSync(lock) } catch {}
  fs.rmSync(path.join(dir, mine), { force: true })
}

function programs () {
  if (process.platform !== 'win32') return []
  return execFileSync('tasklist', ['/fo', 'csv', '/nh'], { encoding: 'utf8' }).split('\n').map(l => l.split('"')[1] ?? '')
}
const wait = ms => new Promise(resolve => setTimeout(resolve, ms))

async function main ([command, ...args]) {
  if (!command) { console.error('node tools/turn.mjs <command>'); return 2 }
  const dir = process.env.WOKE_BUILD_LINE || 'C:\\GitHub\\woke\\cache\\build-line'
  const mine = ticket(dir), began = Date.now()
  const beat = setInterval(() => { const t = new Date(); try { fs.utimesSync(path.join(dir, mine), t, t) } catch {} }, 30_000)
  const out = code => { clearInterval(beat); leave(dir, mine); return code }
  for (const s of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.on(s, () => process.exit(out(1)))
  let said
  try {
    for (;;) {
      const first = take(dir, mine)
      if (first) {
        // Now nobody in the line starts one; what still runs came from outside it.
        while (programs().some(p => /^(cargo|rustc)\.exe$/i.test(p))) { if (said !== 'outside') { console.log('First in line. A build started outside the line is still running.'); said = 'outside' } await wait(3000) }
        if (programs().some(p => /^PathOfExile/i.test(p))) { console.error('Path of Exile is open: no builds here now.'); return out(3) }
        break
      }
      const before = line(dir).indexOf(mine)
      if (before !== said) { console.log(`${before} before this one.`); said = before }
      await wait(2000)
    }
    const waited = Math.round((Date.now() - began) / 1000), start = Date.now()
    const code = await new Promise((resolve, reject) => spawn(command, args, { stdio: 'inherit' }).on('error', reject).on('exit', c => resolve(c ?? 1)))
    console.log(`Waited ${waited} s, ran ${Math.round((Date.now() - start) / 1000)} s.`)
    return out(code)
  } catch (e) { console.error(e.message); return out(1) }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) process.exitCode = await main(process.argv.slice(2))
