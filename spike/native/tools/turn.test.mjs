// node --test tools/turn.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { line, ticket, take, leave } from './turn.mjs'

const folder = () => fs.mkdtempSync(path.join(os.tmpdir(), 'turn-'))
const all = () => true

test('first come, first served, one at a time', () => {
  const d = folder(), a = ticket(d, 11, 1000), b = ticket(d, 12, 2000), c = ticket(d, 13, 3000)
  assert.equal(take(d, b, all), false)
  assert.equal(take(d, a, all), true)
  assert.equal(take(d, a, all), false)
  leave(d, a)
  assert.equal(take(d, c, all), false)
  assert.equal(take(d, b, all), true)
})
test('one that was killed holds nobody up', () => {
  const d = folder(), a = ticket(d, 11, 1000), b = ticket(d, 12, 2000), lives = p => p !== 11
  assert.equal(take(d, a, all), true)
  assert.equal(take(d, b, lives), false) // gives the turn back
  assert.equal(take(d, b, lives), true)
  assert.deepEqual(line(d, Date.now(), lives), [b])
})
test('a number that another program got counts as gone after ten minutes', () => {
  const d = folder(), a = ticket(d, 11, 1000), old = new Date(Date.now() - 11 * 60_000)
  fs.utimesSync(path.join(d, a), old, old)
  assert.deepEqual(line(d, Date.now(), all), [])
})
test('leaving gives back only your own turn', () => {
  const d = folder(), a = ticket(d, 11, 1000), b = ticket(d, 12, 2000)
  assert.equal(take(d, a, all), true)
  leave(d, b)
  assert.equal(fs.readFileSync(path.join(d, 'turn'), 'utf8'), a)
})
