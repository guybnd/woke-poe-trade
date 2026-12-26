// What `cargo` starts on Guy's laptop for everything that compiles: it takes a turn first. See cargo.rs.
import path from 'node:path'
import { spawn } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import { main } from '../turn.mjs'

const VALUE = new Set(['-p', '--package', '--bin', '--example', '-F', '--features', '--target', '--target-dir', '--manifest-path', '--lockfile-path', '--profile', '-j', '--jobs', '--message-format', '--color', '--config', '-Z', '-C'])
/**
 * What takes a turn, and what goes after it without one. A program that `cargo run` starts may stay open for hours:
 * only its build takes a turn.
 */
export function plan (args) {
  let at = 0
  while (at < args.length && /^[-+]/.test(args[at])) at += VALUE.has(args[at]) ? 2 : 1
  if (args[at] !== 'run' && args[at] !== 'r') return { turn: args }
  let end = at + 1
  while (end < args.length && args[end] !== '--' && args[end].startsWith('-')) end += VALUE.has(args[end]) ? 2 : 1
  return { turn: [...args.slice(0, at), 'build', ...args.slice(at + 1, end)], after: args }
}

const here = fileURLToPath(import.meta.url)
if (process.argv[1] && path.resolve(process.argv[1]) === here) {
  const real = path.join(path.dirname(here), 'cargo.exe'), { turn, after } = plan(process.argv.slice(2))
  let code = await main([real, ...turn])
  if (code === 0 && after) code = await new Promise(resolve => spawn(real, after, { stdio: 'inherit' }).on('error', e => { console.error(e.message); resolve(1) }).on('exit', c => resolve(c ?? 1)))
  process.exit(code)
}
