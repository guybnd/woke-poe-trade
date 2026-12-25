// The parts of parts/boss-runs.mjs over a made-up Boss runs that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/boss-runs.mjs')
const PARTS = ['boss-runs-window', 'boss-runs-numbers', 'boss-runs-price-unit', 'boss-runs-kills', 'boss-runs-arena']
const WRONG = [
  ['boss-runs-window', 'loses-old', /the old kill/], ['boss-runs-window', 'forgets', /on the same boss/],
  ['boss-runs-numbers', 'no-undo', /Undo counts it again/], ['boss-runs-numbers', 'escape-keeps', /nothing of it is kept/], ['boss-runs-numbers', 'rate-whole', /a chance typed/],
  ['boss-runs-price-unit', 'no-units', /on a row's price/], ['boss-runs-price-unit', 'units-anywhere', /off a price/], ['boss-runs-price-unit', 'unit-lost', /Divines is saved/],
  ['boss-runs-kills', 'no-drop', /with its drop/], ['boss-runs-kills', 'no-undo', /Undo brings it back/],
  ['boss-runs-arena', 'wrong-boss', /it has /], ['boss-runs-arena', 'card-leaks', /gets nothing/], ['boss-runs-arena', 'cancel-saves', /Cancel saves nothing/], ['boss-runs-arena', 'icon-stays', /no icon at home|the icon goes/]
]
describe('Boss runs', { concurrency: 6 }, () => {
  for (const id of PARTS) for (const game of [1, 2]) test(`${id} passes with an app that is right, PoE ${game}`, async () => {
    const r = await playPart(id, game, app)
    assert.equal(r.result, 'PASS', r.said)
  })
  for (const [id, how, why] of WRONG) for (const game of [1, 2]) test(`${id} fails with one that is wrong: ${how}, PoE ${game}`, async () => {
    const r = await playPart(id, game, app, how)
    assert.equal(r.result, 'FAIL', r.said)
    assert.match(r.why, why)
  })
})
