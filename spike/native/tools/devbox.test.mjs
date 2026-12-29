// node --test tools/devbox.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { compiled, devbox, onDevbox, programsFor } from './devbox.mjs'

function place (t) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'devbox-')), main = path.join(dir, 'main')
  t.after(() => fs.rmSync(dir, { recursive: true, force: true, maxRetries: 5 }))
  Object.assign(process.env, { GIT_AUTHOR_NAME: 't', GIT_AUTHOR_EMAIL: 't@t', GIT_COMMITTER_NAME: 't', GIT_COMMITTER_EMAIL: 't@t' })
  const git = (cwd, ...a) => execFileSync('git', a, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim()
  git(dir, 'init', '-q', main); fs.writeFileSync(path.join(main, 'a'), '1'); git(main, 'add', '.'); git(main, 'commit', '-qm', '1')
  return { dir, main, git }
}
test('it is found beside the worktrees, and a PC without that file has none', t => {
  const { dir, main } = place(t)
  assert.equal(devbox(main), null); assert.equal(onDevbox(main, { say: assert.fail }), 3)
  fs.mkdirSync(path.join(dir, 'cache')); fs.writeFileSync(path.join(dir, 'cache/devbox.json'), '{"host":"h","key":"k"}')
  assert.deepEqual(devbox(main), { host: 'h', key: 'k' })
})
test('a worktree that has compiled nothing is told from one that has, also when that was broken off', t => {
  const { main } = place(t), ui = path.join(main, 'target/quick/build/woke-ui/0123456789abcdef/out')
  assert.equal(compiled(main), false); fs.mkdirSync(ui, { recursive: true }); fs.writeFileSync(path.join(ui, 'libwoke_ui.rmeta'), ''); assert.equal(compiled(main), false)
  fs.writeFileSync(path.join(ui, 'libwoke_ui.rlib'), ''); assert.equal(compiled(main), true)
})
test('no answer: nothing is known, loose files stay as they are', t => {
  const { main, git } = place(t), said = []
  fs.writeFileSync(path.join(main, 'a'), '2')
  assert.equal(onDevbox(main, { box: { host: 'nobody@127.0.0.1', key: 'none', work: '/w' }, onto: git(main, 'rev-parse', 'HEAD'), say: x => said.push(x) }), 3)
  assert.match(said[0], /doesn't answer/); assert.equal(git(main, 'status', '--porcelain'), 'M a')
})
test('a send that fails once is sent again, and what went wrong is said', t => {
  const { dir, main, git } = place(t), work = dir.replaceAll('\\', '/'), said = [], hook = path.join(dir, 'native-checks/.git/hooks/pre-receive')
  git(dir, 'clone', '-q', main, 'native-checks'); fs.mkdirSync(path.join(dir, 'rust')); fs.writeFileSync(path.join(dir, 'rust/env.sh'), 'exit 0\n')
  fs.mkdirSync(path.dirname(hook), { recursive: true }); fs.writeFileSync(hook, '#!/bin/sh\n[ -f ../once ] || [ -f ../../once ] || { touch ../../once; echo busy >&2; exit 1; }\n', { mode: 0o755 })
  assert.equal(onDevbox(main, { box: { work }, onto: git(main, 'rev-parse', 'HEAD'), say: x => said.push(x) }), 0)
  assert.match(said[0], /once more: .*busy/); assert.ok(!said[0].includes(work)); assert.match(said.at(-1), /Fine on the devbox/)
})
test('on the devbox itself there is no host: the same script, without ssh', t => {
  const { dir, main, git } = place(t), work = dir.replaceAll('\\', '/'), said = []
  git(dir, 'clone', '-q', main, 'native-checks'); fs.mkdirSync(path.join(dir, 'rust'))
  fs.writeFileSync(path.join(dir, 'rust/env.sh'), 'git -C $repo show $commit:a > $work/seen; exit 1\n'); fs.writeFileSync(path.join(main, 'a'), 'loose')
  assert.equal(onDevbox(main, { box: { work }, onto: git(main, 'rev-parse', 'HEAD'), say: x => said.push(x) }), 1)
  assert.equal(fs.readFileSync(path.join(dir, 'seen'), 'utf8'), 'loose'); assert.match(said[0], /FAILED on the devbox/)
  assert.equal(git(path.join(dir, 'native-checks'), 'for-each-ref', 'refs/checks'), '')
})
/** A devbox of its own: no compiler, only a note of each time it is asked, and in which folder. */
function compiler (t) {
  const { dir, main, git } = place(t), work = dir.replaceAll('\\', '/'), asked = path.join(dir, 'asked')
  git(dir, 'clone', '-q', main, 'native-checks'); fs.mkdirSync(path.join(dir, 'rust')); fs.writeFileSync(asked, '')
  fs.writeFileSync(path.join(dir, 'rust/env.sh'), 'flock () { :; }; rustc () { echo 1; }\n')
  fs.writeFileSync(path.join(dir, 'heavy'), '#!/usr/bin/env bash\nbasename "$(git rev-parse --show-toplevel)" >> "$(dirname "$0")/asked"\n! grep -q wrong ../../spike/native/crates/a.rs\n', { mode: 0o755 })
  const put = (cwd, f, text) => { fs.mkdirSync(path.dirname(path.join(cwd, f)), { recursive: true }); fs.writeFileSync(path.join(cwd, f), text) }
  const said = [], onto = git(main, 'rev-parse', 'HEAD')
  put(main, 'spike/native/crates/a.rs', '1')
  return { dir, main, git, put, said, check: (cwd = main) => onDevbox(cwd, { box: { work }, onto, args: ['--compile'], say: x => said.push(x) }), asked: () => fs.readFileSync(asked, 'utf8').trim().split('\n').filter(Boolean) }
}
test('the same code is compiled once; words and scripts beside the app change nothing, code does', t => {
  const { main, put, check, asked } = compiler(t)
  assert.deepEqual([check(), check()], [0, 0]); assert.equal(asked().length, 1)
  put(main, 'release-notes/x.md', '- x'); put(main, 'spike/native/tools/join.mjs', '1'); check(); assert.equal(asked().length, 1)
  // Tests take these in when they are compiled.
  put(main, 'spike/native/tools/test/x.mjs', '1'); check(); assert.equal(asked().length, 2)
  put(main, 'spike/native/crates/a.rs', '2'); check(); assert.equal(asked().length, 3)
})
test('what did not compile is compiled again', t => {
  const { main, put, check, asked } = compiler(t)
  put(main, 'spike/native/crates/a.rs', 'wrong')
  assert.deepEqual([check(), check()], [1, 1]); assert.equal(asked().length, 2)
})
test('a workspace compiles in the folder it had last, others in others', t => {
  const { dir, main, git, put, check, asked } = compiler(t), other = path.join(dir, 'other')
  git(main, 'worktree', 'add', '-q', '--detach', other, 'HEAD'); put(other, 'spike/native/crates/a.rs', 'b')
  check(); check(other); put(main, 'spike/native/crates/a.rs', '3'); check(); put(other, 'spike/native/crates/a.rs', 'c'); check(other)
  const [a, b, c, d] = asked(); assert.notEqual(a, b); assert.deepEqual([c, d], [a, b])
})
test('the programs for Windows come back packed; when they do not compile there are none, and GitHub compiles them', t => {
  const { dir, main, git, put, said, check, asked } = compiler(t), to = path.join(dir, 'got.tgz'), ask = () => programsFor(main, 'app', { box: { work: dir.replaceAll('\\', '/') }, onto: git(main, 'rev-parse', 'HEAD'), to, say: x => said.push(x) })
  fs.mkdirSync(path.join(dir, 'rust/cargo')); process.env.WOKE_NEUTRAL = `${dir.replaceAll('\\', '/')}/neutral`; t.after(() => delete process.env.WOKE_NEUTRAL)
  // As built.mjs does, but with one file for a program.
  put(main, 'spike/native/tools/built.mjs', "import fs from 'node:fs'; if (process.argv[2] === '--pack') { fs.writeFileSync('app.exe', process.argv[3]); console.log('app.exe') } else console.log('-p woke-app')")
  assert.equal(ask(), to); assert.equal(execFileSync('tar', ['-xzOf', path.basename(to)], { cwd: dir, encoding: 'utf8' }), 'app'); assert.match(said.at(-1), /programs are ready/)
  // The whole is compiled by the check beside it, in this workspace's folder; the programs in one that says nothing about anybody.
  assert.equal(check(), 0); const [a, b] = asked(); assert.deepEqual([a, b], ['1', 'native-checks']); assert.equal(asked().length, 2)
  assert.ok(fs.existsSync(path.join(dir, 'neutral', a, 'spike/native/crates/a.rs')))
  // Nor does the archive say whose files they were.
  assert.match(execFileSync('tar', ['-tvzf', path.basename(to)], { cwd: dir, encoding: 'utf8' }), /\s0[\s/]+0\s/)
  put(main, 'spike/native/crates/a.rs', 'wrong'); assert.equal(ask(), null); assert.match(said.at(-1), /GitHub compiles them itself/)
})
test('after a merge the programs are compiled in all three folders, once, the one a newcomer gets first', t => {
  const { dir, main, git, put, asked, said } = compiler(t), env = path.join(dir, 'rust/env.sh'), go = () => onDevbox(main, { box: { work: dir.replaceAll('\\', '/') }, onto: git(main, 'rev-parse', 'HEAD'), args: ['--ahead'], say: x => said.push(x) })
  fs.appendFileSync(env, 'fuser () { :; }; slots () { echo "Waiting: nobody"; }; setsid () { "$@"; }; sleep () { command sleep 0.1; }\n')
  process.env.WOKE_NEUTRAL = `${dir.replaceAll('\\', '/')}/neutral`; t.after(() => delete process.env.WOKE_NEUTRAL); fs.mkdirSync(path.join(dir, 'rust/cargo'))
  fs.mkdirSync(process.env.WOKE_NEUTRAL, { recursive: true }); fs.writeFileSync(path.join(process.env.WOKE_NEUTRAL, '1.last'), 'somebody')
  const log = () => fs.readFileSync(path.join(process.env.WOKE_NEUTRAL, 'ahead.log'), 'utf8')
  go(); assert.deepEqual(asked(), ['2', '3', '1'], log()); go(); assert.equal(asked().length, 3)
  put(main, 'spike/native/crates/a.rs', '2'); go(); assert.equal(asked().length, 6); assert.match(log(), /\/1 has \w+: code 0/)
  assert.equal(fs.readFileSync(path.join(process.env.WOKE_NEUTRAL, '1.last'), 'utf8'), 'somebody', 'the folders stay whose they were')
})
