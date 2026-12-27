// The parts of parts/small-tools.mjs that show no site, over a made-up app that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/small-tools.mjs')
const WRONG = {
  'mechanics-window': [[1, 2], [['not-saved', /that is saved/], ['no-prices', /rows of the saved prices/], ['no-tips', /Rules of thumb fold/], ['stays', /the tool goes along/], ['icon-stays', /in a hideout/]]],
  'mechanics-betrayal': [[1], [['not-saved', /makes it a goal/], ['board-stays', /and shuts/]]],
  'regex-window': [[1, 2], [['not-saved', /in the settings file/], ['no-filter', /leaves only that one/], ['no-copy', /on the clipboard/], ['twice', /and Enter, once/], ['no-undo', /Undo brings it back/]]],
  'scrying-window': [[1], [['not-saved', /it is saved/], ['other-map', /shows that one/], ['no-orb', /looks its orb up/], ['forgets', /after a restart|shows that one/]]]
}
describe('the small tools', { concurrency: 4 }, () => {
  for (const [id, [games, all]] of Object.entries(WRONG)) {
    for (const game of games) test(`${id} passes with an app that is right, PoE ${game}`, async () => {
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
