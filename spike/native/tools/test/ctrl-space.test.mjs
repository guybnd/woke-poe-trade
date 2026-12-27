// The parts of parts/ctrl-space.mjs over a made-up search that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/ctrl-space.mjs')
const WRONG = {
  '': [['stuck', /Escape shuts it/], ['leaks', /got none of it/], ['keeps-keys', /after Escape the game is in front/], ['keeps-words', /opened again it is empty/], ['key-stuck', /the same key shuts it/]],
  '/keys': [['dead-arrows', /Down shows the next one/], ['dead-kinds', /shows one kind/], ['dead-clicks', /a click picks a row/], ['to-the-front', /the keyboard is still in the box/]],
  '/answers': [['bad-sum', /a sum has its answer/], ['no-amount', /has a number/]],
  '/over': [['both-seen', /only the search is seen/], ['no-pin', /pinned check is there again/], ['loses-letters', /all four letters/]],
  '/recent': [['forgets', /after a restart too/], ['no-delete', /Delete takes it out/]],
  '/quick': [['slow', /under 100 ms/]]
}
describe('the Ctrl + Space search', { concurrency: 6 }, () => {
  for (const [name, wrong] of Object.entries(WRONG)) {
    const id = `ctrl-space-search${name}`
    for (const game of [1, 2]) test(`${id} passes with an app that is right, PoE ${game}`, async () => {
      const r = await playPart(id, game, app)
      assert.equal(r.result, 'PASS', r.said)
    })
    for (const [how, why] of wrong) test(`${id} fails with one that is wrong: ${how}`, async () => {
      const r = await playPart(id, 1, app, how)
      assert.equal(r.result, 'FAIL', r.said)
      assert.match(r.why, why)
    })
  }
})
