// The parts of parts/builds.mjs over a made-up PoB builds that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/builds.mjs')
const PARTS = ['path-of-building-files', 'builds-window', 'builds-tree', 'builds-icon']
const WRONG = [
  ['path-of-building-files', 'misses-one', /all of them are listed/], ['path-of-building-files', 'reads-once', /another level/],
  ['builds-window', 'use-lost', /Use this build is saved/], ['builds-window', 'empty-tab', /Gear has its contents/], ['builds-window', 'note-lost', /your note is saved/], ['builds-window', 'opens-on-none', /on the build in use/],
  ['builds-tree', 'no-zoom', /brings it closer/], ['builds-tree', 'no-totals', /Totals lists/], ['builds-tree', 'tree-takes-window', /the tree alone/],
  ['builds-icon', 'card-leaks', /gets nothing/], ['builds-icon', 'icon-dead', /opens the window/],
  ['builds-icon', 'says-nothing', /says to open it/, [1]], ['builds-icon', 'card-stays', /the card went/, [1]], ['builds-icon', 'draws-in-2', /isn't drawn on the tree/, [2]]
]
describe('PoB builds', { concurrency: 6 }, () => {
  for (const id of PARTS) for (const game of [1, 2]) test(`${id} passes with an app that is right, PoE ${game}`, async () => {
    const r = await playPart(id, game, app)
    assert.equal(r.result, 'PASS', r.said)
  })
  for (const [id, how, why, games = [1, 2]] of WRONG) for (const game of games) test(`${id} fails with one that is wrong: ${how}, PoE ${game}`, async () => {
    const r = await playPart(id, game, app, how)
    assert.equal(r.result, 'FAIL', r.said)
    assert.match(r.why, why)
  })
})
