// The parts of parts/item-info.mjs over a made-up Item info that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/item-info.mjs')
const WRONG = {
  'item-info-card': [['copies-twice', /copied once/], ['wrong-sum', /the two make the whole/], ['wrong-side', /on the right/], ['pastes-twice', /box, once/], ['other-item', /that item's page/], ['stays-small', /in a big window/], ['page-moves', /from the same edge on/], ['page-goes', /back with the overlay/], ['comes-back', /its cross shuts it|stays shut/], ['keeps-overlay', /goes back to the game/]],
  'item-info-pages': [['not-saved', /the star saves it/], ['deaf', /goes to its tab/], ['stays-open', /the window is shut/], ['opens-by-itself', /after a restart it is not open/], ['no-undo', /Undo brings it back/]]
}
describe('Item info', { concurrency: 8 }, () => {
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
