// The parts of parts/filter-folder.mjs that need no page, over a made-up app that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/filter-folder.mjs')
const WRONG = {
  'filter-warnings': [['always-failed', /warns of nothing/], ['no-failed', /couldn't load is told/], ['no-other', /another filter picked/], ['no-button', /with a button/], ['dead', /load this one, once/], ['twice', /load this one, once/], ['blind', /from outside is told/], ['overwrites', /left as it is/], ['over-at-start', /left as it is/]],
  'sound-packs': [['no-sounds', /missing sound is beside/], ['half-sound', /missing sound is beside/], ['over-mine', /was there is unchanged/], ['all-sounds', /none that it does not/]]
}
describe('the loot filter in the game folder', { concurrency: 4 }, () => {
  for (const [id, all] of Object.entries(WRONG)) {
    for (const game of [1, 2]) test(`${id} passes with an app that is right, PoE ${game}`, async () => {
      const r = await playPart(id, game, app)
      assert.equal(r.result, 'PASS', r.said + JSON.stringify(r.checks?.filter(c => !c.ok)))
    })
    for (const [how, why] of all) test(`${id} fails with one that is wrong: ${how}`, async () => {
      const r = await playPart(id, 1, app, how)
      assert.equal(r.result, 'FAIL', r.said)
      assert.match(r.checks.filter(c => !c.ok).map(c => c.name).join('; '), why)
    })
  }
})
