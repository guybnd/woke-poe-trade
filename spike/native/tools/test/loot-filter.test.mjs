// The parts of parts/loot-filter.mjs, over a made-up app that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/loot-filter.mjs')
describe('the loot filter', { concurrency: 8 }, () => {
  for (const game of [1, 2]) test(`the help page passes with an app that is right, PoE ${game}`, async () => {
    const r = await playPart('filter-help-page', game, app)
    assert.equal(r.result, 'PASS', r.said)
  })
  for (const [how, why] of [['dead', /the \? opens the page/], ['blank', /drawn there/], ['stays', /Close shuts it/], ['key-leaks', /the game got none/]]) {
    test(`and fails with one that is ${how}`, async () => {
      const r = await playPart('filter-help-page', 1, app, how)
      assert.equal(r.result, 'FAIL', r.said)
      assert.match(r.why, why)
    })
  }
})
