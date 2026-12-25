// The parts of parts/old-settings.mjs, over a made-up app that does with the file what the real one's code
// does, and then goes wrong in one thing. Needs `cargo build -p woke-setup --example old_settings`.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'
import { STEP } from './fake/old-settings.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/old-settings.mjs')
const OLD = 'old-settings/older-version', BAD = 'old-settings/damaged-or-newer', GAME = 'old-settings/other-game-at-once'
const WRONG = [
  [OLD, 'no-copy', /one copy/], [OLD, 'copies-again', /after the next start: one copy/], [OLD, 'loses', /everything of the player's/], [OLD, 'loses-regex', /everything of the player's/], [OLD, 'not-upgraded', /up to date/], [OLD, 'decks-off', /up to date/], [OLD, 'dead', /a change is saved/],
  [BAD, 'silent', /it says so/], [BAD, 'loses-broken', /damaged file is kept/], [BAD, 'covers', /newer file is as it was/], [BAD, 'covers-unsure', /as it was after the app ended/], [BAD, 'loses', /settings are back/],
  [GAME, 'one-game', /tool of PoE 2 is there, once/], [GAME, 'twice', /tool of PoE 2 is there, once/], [GAME, 'no-copy', /one copy/], [GAME, 'loses', /everything of the player's/]
]
describe('an older, a damaged and a newer settings file', { concurrency: 4, skip: !fs.existsSync(STEP) && 'old_settings is not built' }, () => {
  for (const id of [OLD, BAD, GAME]) for (const game of [1, 2]) test(`${id} with an app that is right, PoE ${game}`, async () => {
    const r = await playPart(id, game, app)
    assert.equal(r.result, 'PASS', r.said)
  })
  for (const [id, how, why] of WRONG) test(`${id} fails with one that is wrong: ${how}`, async () => {
    const r = await playPart(id, 1, app, how)
    assert.equal(r.result, 'FAIL', r.said)
    assert.match(r.why, why)
  })
})
