// How the app's line about a minute at rest is read and judged (parts/idle-cost.mjs). The line is the one crates/app/src/wakes.rs tests.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { grown, judge, mean, read, shares } from './parts/idle-cost.mjs'

const line = (ms, more = '') => `  app: wakes in 60 s: ${ms} ms, by cycles 28.0 (app 30/25.0, page 4/3.0; threads: looks 16/20.0, main 0/5.0); front look 480, log look 600${more}`
const wrong = l => judge('x', read(l), 78).filter(c => !c[1]).map(c => c[0]).join('; ')
test('a minute with nothing drawn and little used passes', () => {
  assert.deepEqual(read(line(34)), { seconds: 60, ms: 34, cycles: 28, split: 'app 30/25.0, page 4/3.0; threads: looks 16/20.0, main 0/5.0', counts: { 'front look': 480, 'log look': 600 } })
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
test('several minutes are told as one, thread by thread', () => {
  assert.deepEqual(shares('app 30/25.0; threads: looks 16/20.0, unnamed ntdll.dll+2a3f0 0/5.0'), { app: [30, 25], 'thread looks': [16, 20], 'thread unnamed ntdll.dll+2a3f0': [0, 5] })
  assert.deepEqual(shares('; threads: '), {})
  const m = mean([read(line(34)), read(line(0, ', frame drawn: Woke overlay 1'))])
  assert.deepEqual([m.ms, m.cycles, m.split], [17, 28, 'app 30/25, thread looks 16/20, thread main 0/5, page 4/3'])
  assert.deepEqual(m.counts, { 'front look': 480, 'log look': 600, 'frame drawn: Woke overlay': 0.5 })
  assert.match(judge('x', m, 78).filter(c => !c[1]).map(c => c[0]).join(), /no frame is drawn/)
})
test('what each opening leaves behind is found', () => {
  const r = counts => ({ counts })
  assert.equal(grown(r({ 'log look': 272.5, 'timer a.rs:1': 0.4 }), r({ 'log look': 273, 'timer a.rs:1': 0.6 }))[1], true)
  assert.match(grown(r({ 'log look': 273, 'timer a.rs:1': 60 }), r({ 'log look': 273, 'timer a.rs:1': 240, 'timer b.rs:2': 30 }))[2], /a.rs:1: 60 and then 240, timer b.rs:2: 0 and then 30/)
})
