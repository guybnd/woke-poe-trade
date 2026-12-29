// node --test tools/join.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { join, placeOf } from './join.mjs'

function place (t) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'join-')), far = path.join(dir, 'far.git')
  t.after(() => fs.rmSync(dir, { recursive: true, force: true, maxRetries: 5 }))
  const env = { ...process.env, GIT_AUTHOR_NAME: 't', GIT_AUTHOR_EMAIL: 't@t', GIT_COMMITTER_NAME: 't', GIT_COMMITTER_EMAIL: 't@t' }
  Object.assign(process.env, env)
  const run = (cwd, ...a) => execFileSync('git', a, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim()
  run(dir, 'init', '-q', '--bare', far)
  const clone = name => { const at = path.join(dir, name); run(dir, 'clone', '-q', far, at); run(at, 'config', 'core.hooksPath', ''); return at }
  const write = (at, file, text, message = file) => { fs.writeFileSync(path.join(at, file), text); run(at, 'add', '.'); run(at, 'commit', '-q', '-m', message) }
  const other = clone('other'); run(other, 'checkout', '-q', '-b', 'master'); write(other, 'a.txt', '1'); run(other, 'push', '-q', 'origin', 'master')
  const here = clone('here'); run(here, 'checkout', '-q', '-b', 'map-box', 'origin/master')
  const said = [], go = more => join(here, { test: () => 0, say: x => said.push(x), ...more })
  return { run, write, other, here, said, go, tip: () => run(far, 'log', '-1', '--format=%s', 'master'), far }
}

test('a feature is joined with what others did, tested once, and its own branch goes', t => {
  const p = place(t); let tests = 0
  p.write(p.here, 'b.txt', '1', 'Map box: tighter'); p.run(p.here, 'push', '-q', 'origin', 'map-box')
  p.write(p.other, 'c.txt', '1'); p.run(p.other, 'push', '-q', 'origin', 'master')
  assert.equal(p.go({ test: () => { tests++; return 0 } }), 0, p.said.join('\n'))
  assert.equal(p.tip(), 'Map box: tighter'); assert.equal(tests, 1)
  assert.match(p.said.at(-1), /^Joined: \w+ is in master\.\n\d+ s from start to here\n[^]*joining/)
  assert.deepEqual(p.run(p.far, 'ls-tree', '--name-only', 'master').split('\n'), ['a.txt', 'b.txt', 'c.txt'])
  assert.equal(p.run(p.far, 'branch', '--list', 'map-box'), '')
  assert.equal(p.go(), 0); assert.match(p.said.at(-1), /already/)
})
test('failed tests, conflicts and loose changes push nothing', t => {
  const p = place(t)
  p.write(p.here, 'a.txt', 'mine'); assert.equal(p.go({ test: () => 101 }), 1); assert.equal(p.tip(), 'a.txt')
  p.write(p.other, 'a.txt', 'theirs', 'theirs'); p.run(p.other, 'push', '-q', 'origin', 'master')
  assert.equal(p.go(), 1); assert.match(p.said.at(-1), /conflicts in\n {2}a\.txt/)
  assert.equal(p.run(p.here, 'status', '--porcelain'), ''); assert.equal(p.tip(), 'theirs')
  fs.writeFileSync(path.join(p.here, 'loose.txt'), ''); assert.equal(p.go(), 2)
})
test('with the game open or the PC busy nothing is pushed, and it says so', t => {
  const p = place(t); p.write(p.here, 'b.txt', '1', 'Mine')
  for (const code of [3, 4]) { assert.equal(p.go({ test: () => code }), code); assert.match(p.said.at(-1), /busy/) }
  assert.equal(p.tip(), 'a.txt')
})
test('somebody else is quicker: theirs goes in and is tested too', t => {
  const p = place(t); let tests = 0
  p.write(p.here, 'b.txt', '1', 'Mine')
  const slow = () => { if (++tests === 1) { p.write(p.other, 'c.txt', '1'); p.run(p.other, 'push', '-q', 'origin', 'master') } return 0 }
  assert.equal(p.go({ test: slow }), 0); assert.equal(tests, 2); assert.equal(p.tip(), 'Mine')
  assert.ok(p.run(p.far, 'ls-tree', '--name-only', 'master').includes('c.txt'))
})
test('a clone made for another branch only sees what the others did', t => {
  const p = place(t); p.run(p.here, 'config', 'remote.origin.fetch', '+refs/heads/master:refs/remotes/origin/master')
  p.write(p.here, 'b.txt', '1', 'Mine'); p.run(p.here, 'push', '-q', 'origin', 'map-box')
  p.write(p.other, 'c.txt', '1'); p.run(p.other, 'push', '-q', 'origin', 'master')
  assert.equal(p.go(), 0, p.said.join('\n')); assert.equal(p.tip(), 'Mine'); assert.equal(p.run(p.far, 'branch', '--list', 'map-box'), '')
})
test('--try pushes nothing, and what it tested is not tested again', t => {
  const p = place(t)
  p.write(p.here, 'b.txt', '1', 'Mine'); assert.equal(p.go({ dry: true }), 0); assert.equal(p.tip(), 'a.txt')
  assert.equal(p.go({ test: () => assert.fail('tested twice') }), 0); assert.equal(p.tip(), 'Mine')
})
test('it is named after its own newest commit, also when the release branch was merged in by hand', t => {
  const p = place(t); p.write(p.here, 'b.txt', '1', 'A tick only when it was copied')
  p.write(p.other, 'c.txt', '1', 'Somebody else'); p.run(p.other, 'push', '-q', 'origin', 'master')
  p.run(p.here, 'fetch', '-q'); p.run(p.here, 'merge', '-q', '--no-edit', 'origin/master')
  assert.equal(p.go(), 0, p.said.join('\n')); assert.equal(p.tip(), 'A tick only when it was copied')
})
test('what reaches no module is joined without a test, whatever the others did meanwhile', t => {
  const p = place(t); p.write(p.here, 'tool.mjs', '1', 'A tool')
  p.write(p.other, 'c.txt', '1'); p.run(p.other, 'push', '-q', 'origin', 'master')
  assert.equal(p.go({ test: () => assert.fail('tested'), reaches: files => files.some(f => f.endsWith('.txt')) }), 0); assert.equal(p.tip(), 'A tool')
})
test('a script test that fails stops it, also when no module is reached', t => {
  const p = place(t); p.write(p.here, 'tool.mjs', '1', 'A tool'); const was = p.tip(); let seen
  assert.equal(p.go({ scripts: files => { seen = files; return 1 }, reaches: () => false }), 1); assert.deepEqual(seen, ['tool.mjs']); assert.equal(p.tip(), was)
})
test('behind somebody it tests its own at once, waits before the push, and tests theirs then', t => {
  const p = place(t), did = []; p.write(p.here, 'b.txt', '1', 'Mine')
  let ahead = true
  const line = (branch, files) => { did.push(`place ${branch} ${files}`); return { done: () => did.push('done'), turn: () => { did.push('turn'); if (!ahead) return false; ahead = false; p.write(p.other, 'c.txt', '1', 'First'); p.run(p.other, 'push', '-q', 'origin', 'master'); return true } } }
  assert.equal(p.go({ line, test: () => { did.push('test'); return 0 } }), 0); assert.equal(p.tip(), 'Mine')
  assert.deepEqual(did, ['place map-box b.txt', 'test', 'turn', 'test', 'turn', 'done'])
})
test('whoever was ahead went in with nothing: it is pushed without another test; a place is given back when it stops, and --try takes none', t => {
  const p = place(t); let tests = 0, done = 0; p.write(p.here, 'b.txt', '1', 'Mine'); const line = () => ({ done: () => done++, turn: () => true })
  assert.equal(p.go({ dry: true, line: () => assert.fail('a place') }), 0)
  p.write(p.here, 'b.txt', '2', 'Mine'); assert.equal(p.go({ line, test: () => 1 }), 1); assert.equal(done, 1)
  assert.equal(p.go({ line, test: () => { tests++; return 0 } }), 0); assert.deepEqual([tests, done, p.tip()], [1, 2, 'Mine'])
})
test('clean-up goes behind, a tool has nothing to wait for; what everything is built from reaches all', () => {
  const of = (f, behind = false) => placeOf([`spike/native/${f}`], behind)
  assert.deepEqual(of('tools/join.mjs'), { behind: false, tests: [], reaches: [] })
  const row = of('crates/panel/src/lib.rs'); assert.ok(!row.behind && row.tests.includes('panel') && row.reaches.includes('app')); assert.ok(of('crates/panel/src/lib.rs', true).behind)
  assert.deepEqual(of('Cargo.toml').reaches, ['*'])
})
test('--into: a release that is being made gets that change alone, and not what waits for the next one', t => {
  const p = place(t), into = 'native-release-2.0.3', tip = b => p.run(p.far, 'log', '-1', '--format=%s', b)
  p.run(p.other, 'push', '-q', 'origin', `HEAD:${into}`); p.write(p.other, 'next.txt', '1', 'For the next one'); p.run(p.other, 'push', '-q', 'origin', 'master')
  p.write(p.here, 'b.txt', '1', 'A fix'); let base
  assert.equal(p.go({ into, test: theirs => { base = theirs; return 1 } }), 1); assert.equal(tip(into), 'a.txt', 'failed tests push nothing')
  assert.equal(p.go({ into, test: () => 0 }), 0, p.said.join('\n')); assert.equal(base, p.run(p.far, 'rev-parse', `${into}^1`))
  assert.match(p.said.at(-1), /^Joined: \w+ is in native-release-2\.0\.3\./); assert.equal(tip(into), 'A fix'); assert.equal(tip('master'), 'For the next one')
  p.run(p.here, 'fetch', '-q'); p.run(p.here, 'checkout', '-q', '-b', 'late', 'origin/master'); p.write(p.here, 'c.txt', '1', 'Late')
  assert.equal(p.go({ into, test: () => assert.fail('tested') }), 2); assert.match(p.said.at(-1), /1 commits in here are in master and not in native-release-2\.0\.3/)
  for (const wrong of ['native-release-9.9.9', 'native-release-prep', '']) { assert.equal(p.go({ into: wrong }), 2); assert.match(p.said.at(-1), /neither master nor/) }
  assert.equal(tip(into), 'A fix')
})
test('game data that installed apps take at once goes by pull request', t => {
  const p = place(t); fs.mkdirSync(path.join(p.here, 'renderer/public/data'), { recursive: true }); p.write(p.here, 'renderer/public/data/data-version.json', '{}', 'New data')
  assert.equal(p.go({ test: () => assert.fail('tested') }), 2); assert.match(p.said.at(-1), /pull request/); assert.equal(p.tip(), 'a.txt')
})
test('GitHub says no to the push: it stops and says so, instead of trying again', t => {
  const p = place(t), hook = path.join(p.far, 'hooks/pre-receive'); let tests = 0
  fs.mkdirSync(path.dirname(hook), { recursive: true }); fs.writeFileSync(hook, '#!/bin/sh\nexit 1\n', { mode: 0o755 }); p.write(p.here, 'b.txt', '1', 'Mine')
  assert.equal(p.go({ test: () => { tests++; return 0 } }), 1); assert.match(p.said.at(-1), /GitHub refused the push to master/); assert.equal(tests, 1)
})
test('a shaky test is named in the last line, and the devbox is told of what is in', t => {
  const p = place(t), told = []; p.write(p.here, 'b.txt', '1', 'Mine')
  assert.equal(p.go({ shaky: () => ['price: a::b'], after: c => told.push(c) }), 0); assert.match(p.said.at(-1).split('\n').at(-1), /^SHAKY: price: a::b\. Failed, and passed when run again alone/)
  assert.deepEqual(told, [p.run(p.far, 'rev-parse', 'master')])
})
