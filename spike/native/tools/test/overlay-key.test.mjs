// `overlay-key-changed` of parts/play-keys.mjs over a made-up app that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/overlay-key.mjs'), id = 'overlay-key-changed'
describe("another key for the overlay", { concurrency: 6 }, () => {
  for (const game of [1, 2]) test(`passes with an app that is right, PoE ${game}`, async () => {
    const r = await playPart(id, game, app)
    assert.equal(r.result, 'PASS', r.said)
  })
  for (const [i, [how, why]] of [['never-opens', /opens the overlay/], ['never-shuts', /shuts it/], ['types', /Shift \+ 1 shuts the search too/], ['leaks', /the game gets nothing of it/], ['silent', /Home is refused/], ['takes-home', /Home stays the game's/]].entries()) test(`fails with one that is wrong: ${how}`, async () => {
    const r = await playPart(id, 1 + i % 2, app, how)
    assert.equal(r.result, 'FAIL', r.said)
    assert.match(r.why, why)
  })
})
