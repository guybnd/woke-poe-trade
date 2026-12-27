// node --test tools/script-tests.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import { scriptTests } from './script-tests.mjs'

test('the two that read all source always, and a script\'s own', () => {
  const always = ['tools/test/source.test.mjs', 'tools/test/words.test.mjs'], of = (...f) => scriptTests(f.map(x => 'spike/native/' + x), f => !/nothing/.test(f), () => ['tools/test/player.test.mjs'])
  assert.deepEqual(of('crates/panel/src/row.rs'), always); assert.deepEqual(of(), always)
  assert.deepEqual(of('tools/join.mjs', 'tools/nothing.mjs', 'tools/check.test.mjs'), [...always, 'tools/join.test.mjs', 'tools/check.test.mjs'])
  assert.deepEqual(of('tools/line/cargo.mjs', 'tools/keep-dates.mjs'), always)
  assert.ok(of('tools/test/run.mjs').includes('tools/test/player.test.mjs'))
  assert.deepEqual(of('tools/test/source.test.mjs'), always); assert.ok(!of('tools/test/words.test.mjs').includes('tools/test/player.test.mjs'))
})
