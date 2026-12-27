// `notes-with-no-item` of parts/play-keys.mjs over a made-up app that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/notes.mjs'), id = 'notes-with-no-item'
const WRONG = [
  ['silent', /nothing checked yet: the note is over the game/], ['takes-front', /the game stays in front/], ['takes-clicks', /a click on the note and a key go to the game/], ['stays', /goes by itself/],
  ['wakes', /no page was woken/], ['forgets', /a ring: the key over nothing brings it back/], ['forgets-card', /the small card: the key over nothing brings it back/], ['both', /and says nothing/], ['no-pin', /the pin key brings/]
]
describe('notes over the game', { concurrency: 8 }, () => {
  for (const game of [1, 2]) test(`passes with an app that is right, PoE ${game}`, async () => {
    const r = await playPart(id, game, app)
    assert.equal(r.result, 'PASS', r.said)
  })
  for (const [how, why] of WRONG) test(`fails with one that is wrong: ${how}`, async () => {
    const r = await playPart(id, 1 + WRONG.findIndex(w => w[0] === how) % 2, app, how)
    assert.equal(r.result, 'FAIL', r.said)
    assert.match(r.why, why)
  })
})
