// How the app's line about a minute at rest is read and judged (parts/idle-cost.mjs). The line is the one crates/app/src/wakes.rs tests.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { judge, read } from './parts/idle-cost.mjs'

const line = (ms, more = '') => `  app: wakes in 60 s: ${ms} ms, by cycles 28.0 (app 30/25.0, page 4/3.0; threads: looks 20.0, main 5.0); front look 480, log look 600${more}`
const wrong = l => judge('x', read(l), 78).filter(c => !c[1]).map(c => c[0]).join('; ')
test('a minute with nothing drawn and little used passes', () => {
  assert.deepEqual(read(line(34)), { seconds: 60, ms: 34, cycles: 28, split: 'app 30/25.0, page 4/3.0; threads: looks 20.0, main 5.0', counts: { 'front look': 480, 'log look': 600 } })
  assert.equal(wrong(line(78)), '')
  assert.deepEqual(read('  app: wakes in 60 s: 0 ms, by cycles 0.0 (; threads: ); nothing woke').counts, {})
  assert.equal(read('  app: ready'), null)
})
test('more time, a frame drawn, and one nobody asked for do not', () => {
  assert.match(wrong(line(79)), /78 ms or less/)
  assert.match(wrong(line(34, ', frame drawn: Woke overlay 1')), /no frame is drawn/)
  assert.match(wrong(line(34, ', frame nobody asked for 1')), /nobody asked for/)
  assert.match(judge('x', read(line(1172, ', paint asked for 14400')), 78)[0][2], /Woken by: paint asked for 14400, log look 600/)
})
