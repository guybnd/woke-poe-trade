import test from 'node:test'
import assert from 'node:assert/strict'
import { counted, missing, toRun } from './release-tests.mjs'

test('a module without a test program is named', () => {
  const list = { programs: [{ dir: 'crates/app' }, { dir: 'crates/net' }] }
  assert.deepEqual(missing(list, ['app', 'net', 'loot']), ['loot'])
  assert.deepEqual(missing(list, ['app', 'net']), [])
})
test('code in a comment that would have to be run is found', () => {
  assert.deepEqual(toRun('//! ```no_run\n//! a\n//! ```\n/// ```text\n/// b\n/// ```\n'), [])
  assert.deepEqual(toRun('fn a() {}\n/// ```\n/// b\n/// ```\n/// ```rust\n/// c\n/// ```\n'), [2, 5])
})
test('results are added up, and a program that ended without one is seen', () => {
  const said = 'running 3 tests\ntest result: FAILED. 2 passed; 1 failed; 4 ignored; 0 measured; 0 filtered out; finished in 0.1s\n'
  assert.deepEqual(counted([said, said, 'test a ... ']), { passed: 4, failed: 2, ignored: 8, silent: 1 })
})
