// The parts of parts/loot-editor.mjs that need no tools' page, over a made-up app that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const editor = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/loot-editor.mjs')
const WRONG = {
  'filter-editor': [['same-step', /on another step/], ['struck', /struck through no more/], ['undo-takes-level', /leaves the Strictness/], ['no-redo', /Redo brings/], ['level-stays', /the Strictness too/], ['one-profile', /knows nothing of it/]],
  'small-filter-bits': [['help-stays', /leaves the help/], ['no-fold', /another folds it/], ['read-changes', /by itself changes nothing/], ['not-in', /as it was shared/]],
  'filter-editor-keys': [['no-down', /Down and Up/], ['no-back', /mouse's Back/], ['no-redo', /Ctrl\+Y/], ['no-save-key', /Ctrl\+S saves/], ['keys-leak', /none of the keys/]],
  'filter-editor-keys/undo-anywhere': [['dock-dead', /after a click on the dock/], ['steps-back', /not a step back/]],
  'your-build-in-the-filter': [['dead-build', /go to Never/]],
  'filter-notices': [['no-note', /an update waits/]],
  'old-price-warning': [['no-old', /14 days old/], ['no-word', /there are no prices/]]
}
const steps = path.join(path.dirname(editor), 'filter-steps.mjs')
// `steps-over-a-site` isn't here: a made-up app has no site, so Windows is the first to play it.
const ALONE = {
  'steps-without-the-window': [['half', /writes the whole filter/], ['no-steps', /new file show/], ['needs-window', /new file show/], ['over-the-game', /out of the way/], ['lost', /there again/], ['dead', /Later shuts/], ['unseen', /were drawn/], ['types-early', /nothing is typed/], ['twice', /Reload now types/]],
  'reload-key-after-start': [['unread', /read at the start/], ['other-game', /read at the start/], ['dead-key', /the key types/], ['twice', /the key types/], ['opens', /opens nothing/]]
}
describe('the filter editor', { concurrency: 16 }, () => {
  for (const [id, all, app] of [...Object.entries(WRONG).map(e => [...e, editor]), ...Object.entries(ALONE).map(e => [...e, steps])]) {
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
