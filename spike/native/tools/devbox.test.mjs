// node --test tools/devbox.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { devbox, onDevbox } from './devbox.mjs'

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
test('no answer: nothing is known, loose files stay as they are', t => {
  const { main, git } = place(t), said = []
  fs.writeFileSync(path.join(main, 'a'), '2')
  assert.equal(onDevbox(main, { box: { host: 'nobody@127.0.0.1', key: 'none', work: '/w' }, onto: git(main, 'rev-parse', 'HEAD'), say: x => said.push(x) }), 3)
  assert.match(said[0], /doesn't answer/); assert.equal(git(main, 'status', '--porcelain'), 'M a')
})
test('on the devbox itself there is no host: the same script, without ssh', t => {
  const { dir, main, git } = place(t), work = dir.replaceAll('\\', '/'), said = []
  git(dir, 'clone', '-q', main, 'native-checks'); fs.mkdirSync(path.join(dir, 'rust'))
  fs.writeFileSync(path.join(dir, 'rust/env.sh'), 'git -C $repo show $commit:a > $work/seen; exit 1\n'); fs.writeFileSync(path.join(main, 'a'), 'loose')
  assert.equal(onDevbox(main, { box: { work }, onto: git(main, 'rev-parse', 'HEAD'), say: x => said.push(x) }), 1)
  assert.equal(fs.readFileSync(path.join(dir, 'seen'), 'utf8'), 'loose'); assert.match(said[0], /FAILED on the devbox/)
  assert.equal(git(path.join(dir, 'native-checks'), 'for-each-ref', 'refs/checks'), '')
})
