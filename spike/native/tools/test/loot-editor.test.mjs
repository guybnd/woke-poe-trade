// The parts of parts/loot-editor.mjs that need no tools' page, over a made-up app that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/loot-editor.mjs')
const WRONG = {
  'filter-editor': [['same-step', /on another step/], ['struck', /struck through no more/], ['undo-takes-level', /leaves the Strictness/], ['no-redo', /Redo brings/], ['level-stays', /the Strictness too/], ['one-profile', /knows nothing of it/]],
  'small-filter-bits': [['help-stays', /leaves the help/], ['no-fold', /another folds it/], ['read-changes', /by itself changes nothing/], ['not-in', /as it was shared/]],
  'filter-editor-keys': [['no-down', /Down and Up/], ['no-back', /mouse's Back/], ['no-redo', /Ctrl\+Y/], ['no-save-key', /Ctrl\+S saves/], ['keys-leak', /none of the keys/]],
  'filter-editor-keys/undo-anywhere': [['dock-dead', /after a click on the dock/], ['steps-back', /not a step back/]],
  'your-build-in-the-filter': [['dead-build', /go to Never/]],
  'filter-notices': [['no-note', /an update waits/]],
  'old-price-warning': [['no-old', /14 days old/], ['no-word', /there are no prices/]]
}
describe('the filter editor', { concurrency: 16 }, () => {
  for (const [id, all] of Object.entries(WRONG)) {
    for (const game of [1, 2]) test(`${id} passes with an app that is right, PoE ${game}`, async () => {
      const r = await playPart(id, game, app)
      assert.equal(r.result, 'PASS', r.said + JSON.stringify(r.checks.filter(c => !c.ok)))
    })
    for (const [how, why] of all) test(`${id} fails with one that is wrong: ${how}`, async () => {
      const r = await playPart(id, 1, app, how)
      assert.equal(r.result, 'FAIL', r.said)
      assert.match(r.checks.filter(c => !c.ok).map(c => c.name).join('; '), why)
    })
  }
})
