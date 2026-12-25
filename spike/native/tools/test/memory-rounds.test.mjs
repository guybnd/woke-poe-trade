// How the app's line about its memory is read and judged (parts/memory-rounds.mjs). The line is the laptop's, of 25 December.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { judge, read } from './parts/memory-rounds.mjs'

const LINE = "   75.01    app: memory now: 256 MB (page 159, app 63, page 20, browser 53, network 7, crash 3); app: heaps 23 of 26, stacks of 39 threads 1, for the card 0, programs' data 3 (igc64.dll 1.4, woke-app.exe 0.2), rest 31, pieces 16+12+10+9+7, graphics card 76 its own; new pieces none; small ones outside the heaps 4.0"
test('the line is read, two pages together', () => {
  assert.deepEqual(read(LINE), { all: 256, app: 63, page: 179, used: 23, held: 26, rest: 31 })
  assert.equal(read('  app: memory with no tool open: 175 MB (app 63)'), null)
})
test('a little more is no growth, a leak is', () => {
  const of = (...app) => judge(Object.fromEntries([0, 1, 2, 3, 10].map((n, i) => [n, { app: app[i] }])))
  assert.equal(of(66, 94, 95, 94, 97)[1], true)
  assert.equal(of(66, 94, 97, 100, 121)[1], false)
  assert.match(of(66, 94, 97, 100, 121)[2], /27 MB more: 66 after 0, 94 after 1/)
})
