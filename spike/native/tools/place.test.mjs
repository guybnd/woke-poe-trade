// node --test tools/place.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { ahead, takePlace } from './place.mjs'

const one = (pid, since, tests, reaches = tests, behind = false) => ({ pid, since, tests, reaches, behind, branch: 'b' + pid }), who = (me, ...others) => ahead(me, others, 100, 50).map(o => o.pid)
test('by who came first; features before clean-up, tools at once; past each other when neither touches the other', () => {
  const panel = one(1, 60, ['panel'], ['panel', 'app']), price = one(2, 70, ['price', 'panel'], ['price', 'panel', 'app']), dock = one(3, 80, ['dock'], ['dock', 'atlas']), tool = one(4, 55, [], []), tidy = one(9, 50, ['dock'], ['dock'], true)
  assert.deepEqual([who(panel, price, dock, tool, tidy), who(price, panel, dock, tool, tidy), who(dock, panel, price, tool, tidy)], [[], [1], []])
  assert.deepEqual(who(tidy, panel, price), [1, 2]); assert.deepEqual([who(tool, panel, price, tidy), who(one(5, 90, [], [], true), panel, tool)], [[], []])
  // Into another release's branch: neither has the other in it.
  const fix = { ...panel, pid: 10, since: 90, into: 'native-release-2.0.3' }
  assert.deepEqual([who(fix, panel, price), who(price, { ...fix, since: 60 }), who(fix, { ...fix, pid: 11, since: 80 })], [[], [], [11]])
  // Built on what is ahead, though that tests something else.
  assert.deepEqual(who(one(6, 90, ['app'], ['app']), panel), [1]); assert.deepEqual(who(one(7, 90, ['*'], ['*']), dock), [3]); assert.deepEqual(who(dock, one(8, 60, ['*'], ['*'])), [8])
})
test('a place counts for so long, for others and for whoever has it', () => {
  assert.deepEqual(who(one(1, 90, ['a']), one(2, 40, ['a'])), []); assert.deepEqual(who(one(1, 45, ['a']), one(2, 44, ['a']), one(3, 60, ['a'])), [])
})
test('two joins: the second waits until the first is done, and is told who that is', t => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'line-')).replaceAll('\\', '/'), box = { work: dir }, said = []; t.after(() => fs.rmSync(dir, { recursive: true, force: true, maxRetries: 9, retryDelay: 200 }))
  const take = (branch, modules, more) => takePlace(dir, { branch, behind: false, tests: modules, reaches: modules }, { box, say: x => said.push(x), ...more })
  const a = take('first', ['panel']); assert.equal(a.turn(), false); assert.deepEqual(said, [])
  let left = 6; const b = take('second', ['panel', 'price'], { pause: ms => { if (said.length === 2 && !--left) a.done(); Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms) } })
  assert.match(said[0], /In line behind first \(since \d\d:\d\d\)/)
  const c = take('elsewhere', ['atlas']); assert.equal(c.turn(), false); c.done()
  assert.equal(b.turn(), true); assert.match(said[1], /Waiting for first/); assert.equal(said.length, 2); b.done()
  // Windows ends them without a word: their places stay, and the next in line takes them away.
  const d = take('last', ['panel', 'atlas']); assert.equal(d.turn(), false); assert.equal(fs.readdirSync(dir + '/native-line').length, 1); d.done()
})
test('without a devbox, or one that does not answer, there is no line', () => {
  assert.equal(takePlace('.', {}, { box: null }), null)
  const said = []; assert.equal(takePlace('.', {}, { box: { host: 'nobody@127.0.0.1', key: 'none', work: '/w' }, say: x => said.push(x), patience: 500 }), null); assert.match(said[0], /without a place/)
})
