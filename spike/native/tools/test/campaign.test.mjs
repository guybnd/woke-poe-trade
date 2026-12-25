// The parts of parts/campaign.mjs that need no tools' page, over a made-up guide, timer and lab that are right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/campaign.mjs')
const PARTS = { 'campaign-guide': [1, 2], 'campaign-pinned': [1, 2], 'campaign-step-keys': [1, 2], 'run-timer-by-hand': [1, 2], 'run-timer-window': [1, 2], 'run-timer-pause': [1, 2], lab: [1] }
const WRONG = [
  ['campaign-guide', 'clock-stands', /the run's time goes on/], ['campaign-guide', 'old-zone', /names the zone/], ['campaign-guide', 'two-steps', /moves it on by one/],
  ['campaign-pinned', 'pin-old', /in the next zone/],
  ['campaign-step-keys', 'key-dead', /step done moves it on/], ['campaign-step-keys', 'key-leaks', /step done moves it on/], ['campaign-step-keys', 'wheel-leaks', /the game got none/],
  ['run-timer-by-hand', 'timer-sleeps', /the clock goes|gone on while you played/], ['run-timer-by-hand', 'keeps-short', /is not kept/],
  ['run-timer-window', 'not-saved', /leaves that time out/], ['run-timer-window', 'wrong-best', /the best one is marked/], ['run-timer-window', 'no-undo', /Undo brings it back/], ['run-timer-window', 'stays-open', /its cross shuts/],
  ['run-timer-pause', 'no-pause', /the key pauses it/], ['run-timer-pause', 'pause-runs', /stands still/], ['run-timer-pause', 'wrong-tab', /opens its window on Splits/],
  ['lab', 'wrong-lab', /which lab you're in/], ['lab', 'lab-stays', /back home the icon goes/], ['lab', 'three-labs', /lists all four/], ['lab', 'no-page', /page in the browser/]
]
describe('the campaign tools', { concurrency: 6 }, () => {
  for (const [id, games] of Object.entries(PARTS)) for (const game of games) test(`${id} passes with an app that is right, PoE ${game}`, async () => {
    const r = await playPart(id, game, app)
    assert.equal(r.result, 'PASS', r.said)
  })
  for (const [id, how, why] of WRONG) test(`${id} fails with one that is wrong: ${how}`, async () => {
    const r = await playPart(id, 1, app, how)
    assert.equal(r.result, 'FAIL', r.said)
    assert.match(r.why, why)
  })
})
