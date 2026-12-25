// The parts of parts/scan-results.mjs over made-up windows that are right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/scan-results.mjs')
const PARTS = [['scan-results-essence', 1], ['scan-results-expedition', 2], ['scan-results-area', 2], ['soul-cores-window', 1], ['wickerman-window', 1]]
const WRONG = [
  ['scan-results-essence', 'reads-nothing', /is in the window|has the monolith/], ['scan-results-essence', 'counts-twice', /it is there once/], ['scan-results-essence', 'no-undo', /Undo brings both/], ['scan-results-essence', 'key-leaks', /not the game's/],
  ['scan-results-expedition', 'not-saved', /a click leaves one out/], ['scan-results-expedition', 'no-undo', /Undo is too/],
  ['scan-results-area', 'no-corner', /by its corner/], ['scan-results-area', 'forgets-place', /opens where/], ['scan-results-area', 'cancel-saves', /Cancel changes nothing/], ['scan-results-area', 'box-stays', /takes the box away/],
  ['soul-cores-window', 'worst-first', /pays best is first/], ['soul-cores-window', 'pays-all', /Pays only/],
  ['scan-key-from-the-start', 'no-entry', /its entry is saved/], ['scan-key-from-the-start', 'no-key', /with its key/], ['scan-key-switched-on', 'dead-key', /reads the screen/], ['scan-key-switched-on', 'no-entry', /its entry is saved/],
  ['wickerman-window', 'stays-shut', /opens its versions/], ['wickerman-window', 'finds-all', /typing leaves/]
]
const games = Object.fromEntries(PARTS)
describe('The windows of the reads', { concurrency: 6 }, () => {
  for (const [id, game] of PARTS) test(`${id} passes with an app that is right`, async () => {
    const r = await playPart(id, game, app)
    assert.equal(r.result, 'PASS', r.said)
  })
  for (const id of ['scan-key-from-the-start', 'scan-key-switched-on']) for (const game of [1, 2]) test(`${id} passes with an app that is right, PoE ${game}`, async () => {
    const r = await playPart(id, game, app)
    assert.equal(r.result, 'PASS', `${r.why}\n${r.said}`)
  })
  for (const [id, how, why] of WRONG) test(`${id} fails with one that is wrong: ${how}`, async () => {
    const r = await playPart(id, games[id] ?? 1, app, how)
    assert.equal(r.result, 'FAIL', r.said)
    assert.match(r.why, why)
  })
})
