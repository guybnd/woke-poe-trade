// The parts of parts/map-mods.mjs over a made-up Map mods that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/map-mods.mjs')
const WRONG = {
  'map-mods-window': [['wrong-rating', /a click rates it Bad/], ['not-saved', /a click rates it Bad/], ['old-search', /the search leaves it out/], ['no-copy', /on the clipboard/], ['pastes-twice', /box, once/]],
  'map-mods-tabs': [['same-tabs', /has contents of its own/], ['needs-enter', /with no Enter/]],
  'map-mods-saved': [['saves-twice', /has the other name|is there once/]],
  'map-check-card': [['copies-twice', /copied once/], ['always-safe', /says Dangerous/], ['not-saved', /rated so in the settings/], ['card-stays', /goes back to the game/], ['any-item', /has no verdict/]],
  'map-check-place': [['forgets-place', /where it was moved to/], ['card-stays', /goes with the overlay/], ['not-saved', /after a restart too/]]
}
describe('Map mods', { concurrency: 8 }, () => {
  for (const [id, all] of Object.entries(WRONG)) {
    for (const game of [1, 2]) test(`${id} passes with an app that is right, PoE ${game}`, async () => {
      const r = await playPart(id, game, app)
      assert.equal(r.result, 'PASS', r.said)
    })
    for (const [how, why] of all) test(`${id} fails with one that is wrong: ${how}`, async () => {
      const r = await playPart(id, 1, app, how)
      assert.equal(r.result, 'FAIL', r.said)
      assert.match(r.checks.filter(c => !c.ok).map(c => c.name).join('; '), why)
    })
  }
})
