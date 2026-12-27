// The parts of parts/loot-filter.mjs, over a made-up app that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/loot-filter.mjs')
const WRONG = {
  'closing-key-after-a-hover': [['lost-key', /Shift \+ Space goes back to the game at its first press, also.*Escape goes back to the game at its first press, also/], ['key-leaks', /got none of the keys/]],
  'filter-help-page': [['dead', /the \? opens the page/], ['blank', /drawn there/], ['stays', /Close shuts it/], ['key-leaks', /the game got none/]],
  'filter-first-save': [['half', /writes the whole filter/], ['types-early', /nothing is typed before/], ['twice', /typed once/]],
  'auto-strictness': [['mid-map', /in the map it stays/], ['not-saved', /in the file too/], ['dead-undo', /Undo brings the old/], ['auto-types', /the game got no key/]],
  'area-level': [['one-level', /levelling rules decide/]],
  'filter-level-keys': [['types-in-map', /out in a map nothing/], ['twice', /typed once/], ['not-saved', /one step, in the file/]],
  'alt-f-card': [['dead-keys', /key \d sets \w+/], ['keys-leak', /none of the keys/], ['copies-twice', /copied the item once/], ['silent', /go to the game first/], ['narrow', /drags it wider/]],
  'filter-place': [['both-sides', /left edge moves alone/]],
  'filter-window': [['forgets', /after a restart/], ['jumps', /Reset size/]],
  'filter-in-the-game-folder': [['writes-at-start', /left the other's filter alone/], ['overwrites', /what lay there was kept/], ['bad-copy', /what lay there was kept/], ['copies-again', /keeps the one copy/], ['not-back', /back to the byte/], ['twice', /, once/]],
  'filter-no-copy-no-write': [['overwrites', /leaves the other's filter/]],
  'filter-price-refresh': [['no-prices', /goes up in the file/], ['over-others', /somebody else's filter/]]
}
describe('the loot filter', { concurrency: 16 }, () => {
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
  for (const how of ['elsewhere', 'other-folder']) test(`an app that would save ${how} ends the run before the first save`, async () => {
    const r = await playPart('filter-first-save', 1, app, how)
    assert.notEqual(r.result, 'PASS')
    assert.match(r.said, /THE RUN FAILED: the app would save loot filters/)
  })
})
