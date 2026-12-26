// What `cargo` starts on Guy's laptop for everything that compiles: it takes a turn first. See cargo.rs.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { spawn } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { main } from '../turn.mjs'

const here = fileURLToPath(import.meta.url)
const VALUE = new Set(['--color', '--config', '-Z', '-C'])
/**
 * A program that `cargo run` starts may stay open for hours, and cargo.exe with it, which counts as a build. So cargo
 * only gets to build it and to note how it would start it, in the file `to`. It's started from here, after the turn.
 */
export function plan (args, to) {
  let at = 0
  while (at < args.length && /^[-+]/.test(args[at])) at += VALUE.has(args[at]) ? 2 : 1
  if (args[at] !== 'run' && args[at] !== 'r') return args
  const runner = [process.execPath, path.join(path.dirname(here), 'keep.mjs'), to]
  // The way JSON writes text, TOML reads it too.
  return [...args.slice(0, at + 1), '--config', `target.'cfg(all())'.runner=${JSON.stringify(runner)}`, ...args.slice(at + 1)]
}

if (process.argv[1] && path.resolve(process.argv[1]) === here) {
  const { WOKE_REAL_CARGO: real, WOKE_BY_EXE: exe, WOKE_NODE_OPTIONS: options } = process.env, to = path.join(os.tmpdir(), `woke-run-${process.pid}.json`)
  for (const n of ['WOKE_REAL_CARGO', 'WOKE_BY_EXE', 'WOKE_NODE_OPTIONS']) delete process.env[n]
  const args = process.argv.slice(2), words = plan(args, to)
  // keep.mjs runs in the same node as this: what the caller's node was told isn't for it.
  if (options !== undefined && words === args) process.env.NODE_OPTIONS = options
  let code, kept
  try {
    code = await main([real, ...words], exe && 'Builds take turns on this PC. Call it as `cargo`, not `cargo.exe`: then it waits for its turn.')
    if (code === 0 && fs.existsSync(to)) kept = JSON.parse(fs.readFileSync(to, 'utf8'))
  } finally { fs.rmSync(to, { force: true }) }
  if (kept) {
    const { WOKE_TURN, ...env } = kept.env
    if (options !== undefined) env.NODE_OPTIONS = options
    // Ctrl+C is the program's from here on.
    for (const s of ['SIGINT', 'SIGTERM', 'SIGHUP']) { process.removeAllListeners(s); process.on(s, () => {}) }
    code = await new Promise(resolve => spawn(kept.command, kept.args, { cwd: kept.cwd, env, stdio: 'inherit' }).on('error', e => { console.error(e.message); resolve(1) }).on('exit', c => resolve(c ?? 1)))
  }
  process.exit(code)
}
