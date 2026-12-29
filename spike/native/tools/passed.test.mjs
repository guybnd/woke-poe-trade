// node --test tools/passed.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { passed, remember, still, sum } from './passed.mjs'

function place (t) {
  const at = fs.mkdtempSync(path.join(os.tmpdir(), 'passed-')); t.after(() => fs.rmSync(at, { recursive: true, force: true, maxRetries: 5 }))
  const git = (...a) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', ...a], { cwd: at, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim()
  git('init', '-q'); git('config', 'core.hooksPath', '')
  const write = (f, text) => fs.writeFileSync(path.join(at, f), text)
  write('a', '1'); write('b', '1'); git('add', '.'); git('commit', '-qm', '1')
  return { at, git, write }
}
test('files that passed before the commit count after it, and staging is left alone', t => {
  const { at, git, write } = place(t)
  write('a', '2'); write('new', '1'); const was = sum(at)
  remember(at, was); assert.ok(passed(at)); assert.equal(git('diff', '--cached', '--name-only'), '')
  git('add', '.'); git('commit', '-qm', '2'); assert.equal(sum(at), was); assert.ok(passed(at))
  write('b', '2'); assert.ok(!passed(at))
  assert.ok(passed(at, sum(at), files => files.includes('a'))); assert.ok(!passed(at, sum(at), files => files.includes('b')))
})
test('a file changed while the tests ran: nothing is noted', t => {
  const { at, write } = place(t), was = sum(at)
  write('a', '2'); remember(at, was); write('a', '1'); assert.ok(!passed(at))
})
test('a module that passed counts until something it needs is changed', t => {
  const { at, write } = place(t), reached = files => files.includes('b') ? ['panel', 'app'] : files.includes('lock') ? null : ['loot']
  remember(at, sum(at), ['panel', 'ui'])
  assert.ok(!passed(at), 'only some modules were tested')
  assert.deepEqual([...still(at, reached)], ['panel', 'ui'])
  write('a', '2'); assert.deepEqual([...still(at, reached)], ['panel', 'ui'])
  write('b', '2'); assert.deepEqual([...still(at, reached)], ['ui'])
  write('lock', '2'); assert.deepEqual([...still(at, f => f.includes('lock') ? null : [])], [])
})
test('two folders on one machine share what passed', t => {
  const { at, git } = place(t), other = at + '-2', file = path.join(at, '.git/shared')
  git('worktree', 'add', '-q', '--detach', other); t.after(() => { fs.rmSync(other, { recursive: true, force: true, maxRetries: 5 }); delete process.env.WOKE_PASSED })
  process.env.WOKE_PASSED = file; remember(at, sum(at), ['ui'])
  assert.deepEqual([...still(other, () => [])], ['ui'])
  delete process.env.WOKE_PASSED; assert.deepEqual([...still(other, () => [])], [])
})
