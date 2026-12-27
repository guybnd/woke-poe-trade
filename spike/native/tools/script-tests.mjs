// The script tests that join.mjs runs on the joined code, whatever changed: two of them read every source file and find
// what no module's own tests can (a lock that stays broken after a panic, a long word a player reads). Nothing is built,
// so the laptop does them with the game open too, in 8 s. And a script that changed has its own tests run.
import { existsSync, readdirSync } from 'node:fs'
import { spawnSync } from 'node:child_process'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const native = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..'), HERE = 'spike/native/'
const ALWAYS = ['tools/test/source.test.mjs', 'tools/test/words.test.mjs']
/** They compile something to try things on: by hand, when the PC is free. */
const COMPILES = /^tools\/(line\/|keep-dates)/

/** `files` as git names them. `there`: is that file there, `all`: the tests in tools/test. */
export function scriptTests (files, there = f => existsSync(path.join(native, f)), all = () => readdirSync(path.join(native, 'tools/test')).filter(f => f.endsWith('.test.mjs')).map(f => `tools/test/${f}`)) {
  const tools = files.filter(f => f.startsWith(HERE + 'tools/') && f.endsWith('.mjs')).map(f => f.slice(HERE.length))
  const own = tools.map(f => f.endsWith('.test.mjs') ? f : f.replace(/\.mjs$/, '.test.mjs')), parts = tools.some(f => f.startsWith('tools/test/') && !f.endsWith('.test.mjs')) ? all() : []
  return [...new Set([...ALWAYS, ...own, ...parts])].filter(f => there(f) && !COMPILES.test(f))
}
/** 0 when they pass. */
export function runScriptTests (files, say = console.log) {
  const tests = scriptTests(files), r = spawnSync(process.execPath, ['--test', '--test-reporter=tap', ...tests], { cwd: native, encoding: 'utf8', maxBuffer: 1 << 28 })
  if (!r.status) return 0
  const lines = r.stdout.split('\n'), at = lines.map((l, i) => /^\s*not ok/.test(l) ? i : -1).filter(i => i >= 0)
  say(`${at.map(i => lines.slice(i, i + 30).join('\n')).join('\n\n') || r.stderr}\nFAILED: node --test ${tests.join(' ')}\nIf it names a file you didn't touch, the release branch was broken before you: say so to whoever changed that file last.`)
  return 1
}
