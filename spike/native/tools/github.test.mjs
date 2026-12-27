// node --test tools/github.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { WORKFLOW, asked, branchFor, onGithub, state, repoOf, savedBuild, stopGithub } from './github.mjs'
import { PACKET } from './built.mjs'
import { noted } from './times.mjs'
import { passed } from './passed.mjs'

// These look at the notes, whoever starts them.
delete process.env.WOKE_NO_NOTES
function place (t) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'github-')), far = path.join(dir, 'far.git'), here = path.join(dir, 'here')
  t.after(() => fs.rmSync(dir, { recursive: true, force: true, maxRetries: 5 }))
  Object.assign(process.env, { GIT_AUTHOR_NAME: 't', GIT_AUTHOR_EMAIL: 't@t', GIT_COMMITTER_NAME: 't', GIT_COMMITTER_EMAIL: 't@t' })
  const run = (cwd, ...a) => execFileSync('git', a, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim()
  run(dir, 'init', '-q', '--bare', far); run(dir, 'clone', '-q', far, here); run(here, 'config', 'core.hooksPath', '')
  const write = (file, text, message) => { fs.mkdirSync(path.dirname(path.join(here, file)), { recursive: true }); fs.writeFileSync(path.join(here, file), text); run(here, 'add', '.'); run(here, 'commit', '-q', '-m', message) }
  run(here, 'checkout', '-q', '-b', 'native-release-prep'); write(WORKFLOW, 'on: push', 'first'); run(here, 'push', '-q', 'origin', 'native-release-prep')
  run(here, 'checkout', '-q', '-b', 'native-map-box'); write('a.txt', '1', 'Map box [skip ci]')
  const said = [], pushed = [], cancelled = []
  /** gh, as far as this asks it. */
  const gh = (end, files) => (cwd, ...a) => {
    if (a[1] === 'list') { pushed.push(run(far, 'log', '-1', '--format=%P %B', '--branches=native-now-map-box*')); return { code: 0, text: JSON.stringify([{ databaseId: 7, workflowName: 'Native check', url: 'u' }]) } }
    if (a[1] === 'view' && a.includes('--json')) return { code: 0, text: JSON.stringify({ status: 'queued', jobs: [job('The devbox took it', 'queued'), job('On the devbox', 'completed', end ? 'failure' : 'success')] }) }
    if (a[1] === 'cancel') cancelled.push(a[2])
    if (a[1] === 'download') for (const [f, text] of Object.entries(files)) { fs.mkdirSync(path.dirname(path.join(a.at(-1), f)), { recursive: true }); fs.writeFileSync(path.join(a.at(-1), f), text) }
    return { code: 0, text: 'job\tstep\t2026Z it broke' }
  }
  return { run, here, far, write, said, pushed, cancelled, gh, go: more => onGithub(here, { say: x => said.push(x), pause: () => {}, to: path.join(dir, 'pics'), ...more }) }
}
const job = (name, status, conclusion = '', check = conclusion) => ({ name, status, conclusion, steps: [{ name: 'The check', status, conclusion: check }] })
const json = over => JSON.stringify({ code: 0, ms: 0, platform: 'win32', text: 'Fine in 54 s', ...over })

test('the last commit is checked on top of the release branch, and nothing of it stays', t => {
  const p = place(t), files = { 'check.json': json(), 'panel/p1-map.png': 'one', 'panel-last/p1-map.png': 'x' }
  assert.equal(p.go({ args: ['p1-map', '--joined'], call: p.gh(0, files) }), 0, p.said.join('\n'))
  const [parent, ...message] = p.pushed[0].split(' ')
  assert.equal(parent, p.run(p.here, 'rev-parse', 'origin/native-release-prep'))
  assert.deepEqual(asked(message.join(' ')), ['p1-map', '--joined']); assert.doesNotMatch(p.pushed[0], /skip ci/)
  assert.equal(p.run(p.far, 'branch', '--list', 'native-now-*'), '')
  assert.match(p.said.join('\n'), /Fine in 54 s[^]*1 drawn, 1 look different[^]*p1-map\.png/); assert.doesNotMatch(p.said.join('\n'), /-last/)
  assert.equal(noted(p.here).at(-1).what, 'build'); assert.deepEqual(p.cancelled, ['7']); assert.ok(passed(p.here))
  p.said.length = 0
  p.go({ call: p.gh(0, files) }); assert.match(p.said.join('\n'), /1 drawn, 0 look different/)
})
test('finished programs go along with the files there, and leave nothing here', t => {
  const p = place(t), packet = path.join(p.here, '../programs.tgz'), files = []
  const pack = text => { fs.writeFileSync(path.join(p.here, '../windows-tests.json'), text); execFileSync('tar', ['--format=ustar', '--owner=0', '--group=0', '--numeric-owner', '-czf', 'programs.tgz', 'windows-tests.json'], { cwd: path.join(p.here, '..') }) }; pack('{}')
  const seen = p.gh(0, { 'check.json': json() }), before = p.run(p.here, 'rev-parse', 'HEAD^{tree}')
  assert.equal(p.go({ args: ['--windows=app'], packet, call: (cwd, ...a) => { if (a[1] === 'list') files.push(...p.run(p.far, 'ls-tree', '-r', '--name-only', 'native-now-map-box').split('\n')); return seen(cwd, ...a) } }), 0, p.said.join('\n'))
  assert.ok(files.includes(PACKET) && files.includes('a.txt'), String(files)); assert.equal(p.run(p.here, 'rev-parse', 'HEAD^{tree}'), before); assert.equal(p.run(p.here, 'status', '--porcelain'), '')
  assert.doesNotMatch(p.said.join(), /saved build|STAY HERE/)
  // Where somebody is named in them, they never leave: GitHub compiles them itself.
  files.length = 0; pack('made in /home/somebody/work'); p.go({ args: ['--windows=app'], packet, call: (cwd, ...a) => { if (a[1] === 'list') files.push(...p.run(p.far, 'ls-tree', '-r', '--name-only', 'native-now-map-box').split('\n')); return seen(cwd, ...a) } })
  assert.ok(files.includes('a.txt') && !files.includes(PACKET), String(files)); assert.match(p.said.join('\n'), /STAY HERE.*home folder is in windows-tests\.json/)
})
test('no machine begins: the other kind is asked for too, and the first that begins does it', t => {
  const p = place(t), packet = path.join(p.here, '../programs.tgz'), there = () => p.run(p.far, 'branch', '--list', 'native-now-*'), views = []
  fs.writeFileSync(path.join(p.here, '../windows-tests.json'), '{}'); execFileSync('tar', ['--format=ustar', '--owner=0', '--group=0', '--numeric-owner', '-czf', 'programs.tgz', 'windows-tests.json'], { cwd: path.join(p.here, '..') })
  /** The run with this number begins, the other never. */
  const go = (begins, more) => {
    let n = 0; const messages = [], cancelled = [], base = p.gh(0, { 'check.json': json() }); views.length = 0
    const code = p.go({ args: ['--windows=app'], packet, slow: -1, ...more, call: (cwd, ...a) => {
      if (a[1] === 'list') { messages.push(p.run(p.far, 'log', '-1', '--format=%B', a[3])); return { code: 0, text: JSON.stringify([{ databaseId: ++n, workflowName: 'Native check', url: 'u' + n }]) } }
      if (a[1] === 'view' && a.includes('--json')) { views.push(a[2]); return { code: 0, text: JSON.stringify({ status: 'queued', jobs: [a[2] === begins && views.length > 3 ? job('On GitHub', 'completed', 'success') : job('On GitHub', 'queued')] }) } }
      if (a[1] === 'cancel') cancelled.push(a[2])
      return base(cwd, ...a)
    } })
    return { code, messages, cancelled }
  }
  for (const [begins, other] of [['2', '1'], ['1', '2']]) {
    const { code, messages, cancelled } = go(begins); assert.equal(code, 0, p.said.join('\n'))
    assert.doesNotMatch(messages[0], /Machine/); assert.match(messages[1], /^Machine: windows-latest$/m); assert.deepEqual(asked(messages[1]), ['--windows=app'])
    assert.deepEqual(cancelled, [other, begins]); assert.equal(there(), '')
  }
  // Not before its time.
  assert.equal(go('1', { slow: 60_000 }).messages.length, 1)
})
test('failed there is failed here, also when it could write nothing down', t => {
  const p = place(t)
  assert.equal(p.go({ call: p.gh(1, { 'check.json': json({ code: 1, text: 'panel FAILED' }) }) }), 1); assert.match(p.said.join('\n'), /panel FAILED/); assert.ok(!passed(p.here))
  p.said.length = 0
  assert.equal(p.go({ call: p.gh(1, {}) }), 1); assert.match(p.said.join('\n'), /it broke/)
  assert.equal(p.run(p.far, 'branch', '--list', 'native-now-*'), '')
})
test('loose changes stay here, and a branch without the workflow is told so', t => {
  const p = place(t), none = () => assert.fail('asked GitHub')
  fs.writeFileSync(path.join(p.here, 'loose.txt'), ''); assert.equal(p.go({ call: none }), 3); assert.match(p.said.at(-1), /Commit first/)
  fs.rmSync(path.join(p.here, 'loose.txt')); p.run(p.here, 'rm', '-q', WORKFLOW); p.run(p.here, 'commit', '-qm', 'gone')
  assert.equal(p.go({ call: none }), 3); assert.match(p.said.at(-1), /no check on GitHub yet/)
})
test('the job that did the check says how it went', () => {
  const of = (...jobs) => state({ status: 'in_progress', jobs })
  assert.equal(of(job('The devbox took it', 'in_progress')), 'none'); assert.equal(of(job('On GitHub', 'queued')), 'none')
  assert.equal(of(job('On the devbox', 'in_progress')), 'busy'); assert.equal(of(job('On the devbox', 'completed', 'failure')), 'failed')
  const late = job('On the devbox', 'completed', 'success', 'skipped')
  assert.equal(of(late, job('On GitHub', 'in_progress')), 'busy'); assert.equal(of(late, job('On GitHub', 'completed', 'success')), 'passed')
  assert.equal(of(job('On GitHub', 'completed', 'failure', 'skipped')), 'broken'); assert.equal(of(job('On the devbox', 'completed', 'skipped'), job('On GitHub', 'completed', 'success')), 'passed')
})
test('names', () => {
  assert.equal(branchFor('native-waystone-redesign'), 'native-now-waystone-redesign'); assert.equal(branchFor('claude/x y'), 'native-now-claude-x-y')
  assert.deepEqual(asked('Check of x\n\nCheck: \n'), []); assert.deepEqual(asked('Map box: tighter'), [])
})
test('a check of this branch that is still going is ended, and no other', t => {
  const p = place(t), asked = []
  stopGithub(p.here, ['--joined'], (cwd, ...a) => { asked.push(a.join(' ')); return { code: 0, text: JSON.stringify([{ databaseId: 1, status: 'completed' }, { databaseId: 2, status: 'in_progress' }]) } })
  assert.match(asked[0], /--branch native-now-\S+-joined /); assert.equal(asked[1], 'run cancel 2'); assert.match(asked[2], /--branch native-now-\S+-joined-2 /)
})
test('it says so when the saved build is gone or there is no room for it', () => {
  const of = (keys, gb) => savedBuild('.', (cwd, what) => ({ code: 0, text: JSON.stringify(what === 'cache' ? keys : { active_caches_size_in_bytes: gb * 2 ** 30 }) })).map(l => l.slice(0, 30))
  assert.deepEqual(of([{ key: 'dated-draw-1' }], 6), []); assert.match(of([], 6)[0], /TELL GUY/); assert.match(of([{ key: 'x' }], 8.4)[0], /8\.4 of 10 GB/)
  assert.deepEqual(savedBuild('.', () => ({ code: 1, text: '' })), [])
})
test('gh is asked about our repository, whatever other one this was forked from', () => {
  for (const url of ['https://github.com/guybnd/woke-poe-trade.git\n', 'https://x:y@github.com/guybnd/woke-poe-trade', 'git@github.com:guybnd/woke-poe-trade.git']) assert.equal(repoOf(url), 'guybnd/woke-poe-trade')
})
