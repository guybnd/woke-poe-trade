// The parts of parts/desktop.mjs that need no page, over a made-up app that is right, and then wrong in one thing.
// After a crash the page is asked too: only what comes before that is tried here.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/desktop.mjs')
const RIGHT = { 'ready-note': 'UNPROVEN', 'second-start': 'PASS', 'fullscreen-warning': 'PASS', 'app-notices': 'UNPROVEN', 'new-league-items': 'PASS' }
const WRONG = [
  ['ready-note', 'no-note', /the note was there/], ['ready-note', 'stays', /the note was there/], ['ready-note', 'greets-again', /does not come again/],
  ['second-start', 'both-run', /within 2 s/], ['second-start', 'silent', /says that it runs/],
  ['fullscreen-warning', 'no-warning', /said once/], ['fullscreen-warning', 'warns-twice', /not again/], ['fullscreen-warning', 'always-warns', /Windowed Fullscreen/], ['fullscreen-warning', 'other-file', /said once/], ['fullscreen-warning', 'reads-once', /once the file says/],
  ['app-notices', 'dead', /takes it away/], ['app-notices', 'comes-back', /stays away/], ['app-notices', 'no-word', /damaged settings file is told/],
  ['crash-reports', 'no-report', /one report/], ['crash-reports', 'other-game', /one report/], ['crash-reports', 'not-offered', /offers the report/],
  ['new-league-items', 'takes-damaged', /damaged download is told/], ['new-league-items', 'never', /taken up/], ['new-league-items', 'not-known', /can be checked/], ['new-league-items', 'forgets', /after a restart/]
]
describe('started as a player does', { concurrency: 4 }, () => {
  for (const [id, want] of Object.entries(RIGHT)) for (const game of [1, 2]) test(`${id} with an app that is right, PoE ${game}`, async () => {
    const r = await playPart(id, game, app)
    assert.equal(r.result, want, r.said)
  })
  for (const [id, how, why] of WRONG) test(`${id} fails with one that is wrong: ${how}`, async () => {
    const r = await playPart(id, 1, app, how)
    assert.equal(r.result, 'FAIL', r.said)
    assert.match(r.why, why)
  })
})
