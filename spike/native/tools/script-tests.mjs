// The script tests that join.mjs runs on the joined code, whatever changed: they read the source and find what no module's
// own tests can (a lock that stays broken after a panic, a long word a player reads, a module that a release still names). Nothing is built,
// so the laptop does them with the game open too, in 8 s. And a script that changed has its own tests run.
// What plays the on-screen tests (tools/test) is tested by check.mjs, on the devbox: some need links Guy's laptop forbids.
import { existsSync, readdirSync } from 'node:fs'
import { spawnSync } from 'node:child_process'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const native = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..'), HERE = 'spike/native/'
const ALWAYS = ['tools/test/source.test.mjs', 'tools/test/words.test.mjs', 'tools/affected.test.mjs', 'tools/ready.test.mjs']
/** They compile something to try things on: by hand, when the PC is free. */
const COMPILES = /^tools\/(line\/|keep-dates)/
const RUNNER = HERE + 'tools/test/'
/** Read by one of those that run at every join, and by nothing else. */
const WORDS = ['words-kept.json', 'names-owed.json', 'names.mjs', 'words.mjs']

/** `files` as git names them. `there`: is that file there. */
export function scriptTests (files, there = f => existsSync(path.join(native, f))) {
  const tools = files.filter(f => f.startsWith(HERE + 'tools/') && !f.startsWith(RUNNER) && f.endsWith('.mjs')).map(f => f.slice(HERE.length))
  return [...new Set([...ALWAYS, ...tools.map(f => f.endsWith('.test.mjs') ? f : f.replace(/\.mjs$/, '.test.mjs'))])].filter(f => there(f) && !COMPILES.test(f))
}
/** The tests of what plays the on-screen tests, when these files change it: all of them, or only the
    test files that changed. Not those that run at every join. */
export function runnerTests (files, all = () => readdirSync(path.join(native, 'tools/test')).filter(f => f.endsWith('.test.mjs'))) {
  const own = files.filter(f => f.startsWith(RUNNER) && !f.endsWith('.md')).map(f => f.slice(RUNNER.length)).filter(f => !WORDS.includes(f))
  return (own.length ? all() : []).filter(f => own.includes(f) || own.some(x => !x.endsWith('.test.mjs'))).map(f => `tools/test/${f}`).filter(f => !ALWAYS.includes(f))
}
export const args = tests => ['--test', '--test-reporter=tap', ...tests]
/** What failed, from what they printed. */
export const failed = lines => lines.flatMap((l, i) => /^\s*not ok/.test(l) ? [lines.slice(i, i + 30).join('\n')] : []).join('\n\n')
/** 0 when they pass. */
export function runScriptTests (files, say = console.log) {
  const tests = scriptTests(files), r = spawnSync(process.execPath, args(tests), { cwd: native, encoding: 'utf8', maxBuffer: 1 << 28 })
  if (!r.status) return 0
  say(`${failed(r.stdout.split('\n')) || r.stderr}\nFAILED: node --test ${tests.join(' ')}\nIf it names a file you didn't touch, the release branch was broken before you: say so to whoever changed that file last.`)
  return 1
}
