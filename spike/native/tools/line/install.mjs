// Puts the build line in cargo's place on this PC, for every worktree and script at once, or takes it out again.
//
//   node tools/turn.mjs node tools/line/install.mjs on       also after a change to turn.mjs or a file in this folder
//   node tools/turn.mjs node tools/line/install.mjs off      cargo as it was
//   node tools/line/install.mjs status
//
// `on` and `off` want a turn, so that no build runs meanwhile. Without one they change nothing (exit code 3).
// Those that wait in the line then needn't start again.
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { line } from '../turn.mjs'

const here = path.dirname(fileURLToPath(import.meta.url)), tools = process.env.WOKE_TOOLS || 'C:\\GitHub\\woke\\tools'
const bin = process.env.WOKE_CARGO_BIN || path.join(tools, 'rust', 'cargo', 'bin'), home = process.env.WOKE_LINE || path.join(tools, 'line')
const tickets = process.env.WOKE_BUILD_LINE || 'C:\\GitHub\\woke\\cache\\build-line'
const at = name => path.join(bin, name), real = path.join(home, 'cargo', 'cargo.exe')
/** Told by its own words, not by a copy of it: an `on` that was cut off mustn't take ours for the real one. */
const isOn = () => fs.readFileSync(at('cargo.exe')).includes('Builds take turns on this PC.')

/** Also when the one that is there is running: Windows lets it be moved, not written. */
function put (from, name) {
  const fresh = at(`${name}.new`), old = path.join(home, 'old')
  fs.copyFileSync(from, fresh)
  fs.mkdirSync(old, { recursive: true })
  if (fs.existsSync(at(name))) fs.renameSync(at(name), path.join(old, `${name}-${Date.now()}`))
  fs.renameSync(fresh, at(name))
  for (const f of fs.readdirSync(old)) { try { fs.rmSync(path.join(old, f)) } catch {} }
}

const what = process.argv[2]
if (what === 'status') console.log(isOn() ? `On: every build takes a turn. The real cargo is ${real}.` : 'Off: cargo is itself, and only what uses turn.mjs takes turns.')
else if (what === 'on' || what === 'off') {
  const busy = fs.existsSync(tickets) ? line(tickets) : []
  let holder
  try { holder = fs.readFileSync(path.join(tickets, 'turn'), 'utf8') } catch {}
  if (busy.length && !(holder && holder === process.env.WOKE_TURN)) { console.error(`${busy.length} in the line, nothing was changed. It wants a turn: node tools/turn.mjs node tools/line/install.mjs ${what}`); process.exit(3) }
  if (what === 'off') {
    if (!isOn()) { console.log('It was off already.'); process.exit(0) }
    put(real, 'cargo.exe')
    for (const n of ['cargo.com', 'cargo']) fs.rmSync(at(n), { force: true })
    console.log('Off: cargo is itself again.')
  } else {
    fs.mkdirSync(path.dirname(real), { recursive: true })
    if (!isOn()) fs.copyFileSync(at('cargo.exe'), real)
    const env = { ...process.env, CARGO_HOME: path.join(tools, 'rust', 'cargo'), RUSTUP_HOME: path.join(tools, 'rust', 'rustup'), PATH: `${path.join(tools, 'llvm-mingw', 'bin')};${process.env.PATH}`, WOKE_LINE: home, WOKE_NODE: path.join(tools, 'node22', 'node.exe') }
    const made = path.join(home, 'made.exe')
    execFileSync(path.join(tools, 'rust', 'cargo', 'bin', 'rustc.exe'), ['--edition', '2024', '-O', '-C', 'panic=abort', '-C', 'target-feature=+crt-static', '-C', 'strip=symbols', path.join(here, 'cargo.rs'), '-o', made], { env, stdio: 'inherit' })
    fs.copyFileSync(path.join(here, '..', 'turn.mjs'), path.join(home, 'turn.mjs'))
    fs.copyFileSync(path.join(here, 'cargo.mjs'), path.join(home, 'cargo', 'cargo.mjs'))
    // The two that wait first: from here on nobody is told to use one that isn't there yet.
    for (const n of ['cargo.com', 'cargo', 'cargo.exe']) put(made, n)
    fs.rmSync(made)
    console.log(`On: every build takes a turn. ${execFileSync(at('cargo.exe'), ['--version'], { env, encoding: 'utf8' }).trim()}`)
  }
} else { console.error('node tools/line/install.mjs on | off | status'); process.exit(2) }
