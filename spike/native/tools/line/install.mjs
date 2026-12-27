// Puts the build line in cargo's place on this PC, for every worktree and script at once, or takes it out again.
//
//   node tools/turn.mjs node tools/line/install.mjs on     also after a change to turn.mjs or a file in this folder
//   node tools/line/install.mjs off                        cargo as it was
//   node tools/line/install.mjs status
//
// `on` wants a turn, so that no build runs meanwhile; without one it changes nothing (exit code 3). `off` always works:
// it needs no turn, and either of the two repairs what one that was cut off left. Those that wait needn't start again.
// By hand: in rust\cargo\bin, delete `cargo` and `cargo.com`, and put a copy of rustup.exe in cargo.exe's place.
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { line } from '../turn.mjs'

const here = path.dirname(fileURLToPath(import.meta.url)), tools = process.env.WOKE_TOOLS || 'C:\\GitHub\\woke\\tools'
const bin = process.env.WOKE_CARGO_BIN || path.join(tools, 'rust', 'cargo', 'bin'), home = process.env.WOKE_LINE || path.join(tools, 'line')
const tickets = process.env.WOKE_BUILD_LINE || 'C:\\GitHub\\woke\\cache\\build-line'
const env = { ...process.env, CARGO_HOME: path.join(tools, 'rust', 'cargo'), RUSTUP_HOME: path.join(tools, 'rust', 'rustup'), PATH: `${path.join(tools, 'llvm-mingw', 'bin')};${process.env.PATH}`, WOKE_LINE: home, WOKE_NODE: path.join(tools, 'node22', 'node.exe') }
/** Not in the line's own folder: without that one, cargo still builds. */
const real = path.join(bin, '..', 'real', 'cargo.exe'), old = path.join(bin, '..', 'real', 'old')
const OURS = ['cargo.com', 'cargo', 'cargo.exe'], at = name => path.join(bin, name)

const ours = file => fs.existsSync(file) && fs.readFileSync(file).includes('Builds take turns on this PC')
const works = file => { if (!fs.existsSync(file) || ours(file)) return false; try { execFileSync(file, ['--version'], { env, stdio: 'ignore', timeout: 60_000 }); return true } catch { return false } }
const state = () => {
  const n = OURS.filter(n => ours(at(n))).length
  return n === 3 ? 'on' : n === 0 && fs.existsSync(at('cargo.exe')) ? 'off' : 'half'
}

/** Windows, or what looks for viruses, may hold a new file for a moment. */
function patient (does) {
  for (let i = 0; ; i++) { try { return does() } catch (e) { if (i === 20 || !['EPERM', 'EBUSY', 'EACCES'].includes(e.code)) throw e; Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 250) } }
}
/** Windows lets a program that runs be moved, not written or deleted. */
function away (file) {
  fs.mkdirSync(old, { recursive: true })
  if (fs.existsSync(file)) patient(() => fs.renameSync(file, path.join(old, `${path.basename(file)}-${Date.now()}-${process.pid}`)))
  for (const f of fs.readdirSync(old)) { try { fs.rmSync(path.join(old, f)) } catch {} }
}
/** Whole or not at all, also when the one that is there is running. */
function put (from, to) {
  if (fs.existsSync(to) && fs.readFileSync(to).equals(fs.readFileSync(from))) return
  fs.mkdirSync(path.dirname(to), { recursive: true })
  patient(() => fs.copyFileSync(from, `${to}.new`)); away(to); patient(() => fs.renameSync(`${to}.new`, to))
}

/** The real cargo, in its place. rustup.exe is the same program: it goes by the name it's called by. */
function keepReal () {
  if (works(at('cargo.exe'))) put(at('cargo.exe'), real)
  if (works(real)) return
  if (fs.existsSync(at('rustup.exe'))) put(at('rustup.exe'), real)
  if (works(real)) return
  if (!fs.existsSync(real) || ours(real)) throw new Error(`There is no real cargo left: neither ${real} nor ${at('rustup.exe')}.`)
  console.error('`cargo --version` fails with the real cargo too: the toolchain itself is broken.')
}
function off () {
  if (!fs.existsSync(at('cargo.exe')) || ours(at('cargo.exe'))) { keepReal(); put(real, at('cargo.exe')) }
  for (const n of ['cargo.com', 'cargo']) away(at(n))
}

const what = process.argv[2]
try {
  if (what === 'status') console.log({ on: 'On: every build takes a turn.', off: 'Off: cargo is itself, and only what uses turn.mjs takes turns.', half: 'Half: `on` or `off` was cut off. Run either one again.' }[state()])
  else if (what === 'off') { const was = state(); off(); console.log(was === 'off' ? 'It was off already.' : 'Off: cargo is itself again.') } else if (what === 'on') {
    const turn = process.env.WOKE_TURN
    if (fs.existsSync(tickets) && line(tickets).length && !(turn && fs.existsSync(path.join(tickets, turn)))) { console.error('Others are in the line, nothing was changed. It wants a turn: node tools/turn.mjs node tools/line/install.mjs on'); process.exit(3) }
    keepReal()
    const made = path.join(home, 'made.exe'); fs.mkdirSync(home, { recursive: true })
    execFileSync(path.join(tools, 'rust', 'cargo', 'bin', 'rustc.exe'), ['--edition', '2024', '-O', '-C', 'panic=abort', '-C', 'target-feature=+crt-static', '-C', 'strip=symbols', path.join(here, 'cargo.rs'), '-o', made], { env, stdio: 'inherit' })
    put(path.join(here, '..', 'turn.mjs'), path.join(home, 'turn.mjs'))
    // With this file: `off` is there for everybody.
    for (const f of ['cargo.mjs', 'keep.mjs', 'cargo.rs', 'install.mjs']) if (here !== path.join(home, 'cargo')) put(path.join(here, f), path.join(home, 'cargo', f))
    // The two that wait first: from here on nobody is told to use one that isn't there yet.
    for (const n of OURS) put(made, at(n))
    patient(() => fs.rmSync(made))
    try { console.log(`On: every build takes a turn. ${execFileSync(at('cargo.exe'), ['--version'], { env, encoding: 'utf8' }).trim()}`) } catch (e) { off(); throw new Error(`It didn't work, so it's off again. ${e.message}`) }
  } else { console.error('node tools/line/install.mjs on | off | status'); process.exitCode = 2 }
} catch (e) { console.error(e.message); process.exitCode = 1 }
