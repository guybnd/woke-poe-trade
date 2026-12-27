// node --test tools/script-tests.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import { failed, runnerTests, scriptTests } from './script-tests.mjs'

const named = f => f.map(x => 'spike/native/' + x)
test('those that read the source always, and a script\'s own', () => {
  const always = ['tools/test/source.test.mjs', 'tools/test/words.test.mjs', 'tools/affected.test.mjs', 'tools/ready.test.mjs'], of = (...f) => scriptTests(named(f), f => !/nothing/.test(f))
  assert.deepEqual(of('crates/panel/src/row.rs'), always); assert.deepEqual(of(), always); assert.deepEqual(of('tools/test/run.mjs'), always)
  assert.deepEqual(of('tools/join.mjs', 'tools/nothing.mjs', 'tools/check.test.mjs'), [...always, 'tools/join.test.mjs', 'tools/check.test.mjs'])
  assert.deepEqual(of('tools/line/cargo.mjs', 'tools/keep-dates.mjs'), always)
})
test('what plays the on-screen tests: all its tests, or only the one that changed', () => {
  const all = () => ['player.test.mjs', 'runner.test.mjs', 'source.test.mjs'], of = (...f) => runnerTests(named(f), all)
  assert.deepEqual(of('crates/panel/src/row.rs', 'tools/join.mjs', 'tools/test/README.md', 'tools/test/words-kept.json'), [])
  assert.deepEqual(of('tools/test/runner.test.mjs'), ['tools/test/runner.test.mjs']); assert.deepEqual(of('tools/test/source.test.mjs'), [])
  assert.deepEqual(of('tools/test/fake/pc.mjs'), ['tools/test/player.test.mjs', 'tools/test/runner.test.mjs'])
  assert.equal(failed(['ok 1', 'not ok 2 - x', '  why']), 'not ok 2 - x\n  why')
})
