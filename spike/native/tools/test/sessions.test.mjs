// The parts of parts/sessions.mjs over a made-up Sessions that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/sessions.mjs')
const PARTS = ['sessions-window', 'sessions-record', 'sessions-farming']
const WRONG = [
  ['sessions-window', 'loses-old', /the old maps are there/], ['sessions-window', 'no-death', /its death is under it/],
  ['sessions-record', 'one-map', /with two maps/], ['sessions-record', 'card-leaks', /gets nothing/], ['sessions-record', 'no-record', /the death is saved/], ['sessions-record', 'unsaved', /the first map/], ['sessions-record', 'twice', /the first map/],
  ['sessions-farming', 'escape-keeps', /nothing of it is kept/], ['sessions-farming', 'forgets-read', /Enter keeps it/], ['sessions-farming', 'no-undo', /Undo counts it again/]
]
describe('Sessions', { concurrency: 6 }, () => {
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
