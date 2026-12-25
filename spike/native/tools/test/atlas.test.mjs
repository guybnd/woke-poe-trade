// The parts of parts/atlas.mjs over a made-up Atlas strategies that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'
import { idsOf, linkOf, near, treeOf } from './parts/atlas.mjs'

const here = path.dirname(fileURLToPath(import.meta.url)), app = path.join(here, 'fake/atlas.mjs')
const WRONG = {
  'atlas-window': [['dark', /something is drawn/], ['no-refund', /refunds it/], ['no-redo', /does it again/], ['not-saved', /Save saves it/]],
  'atlas-unsaved': [['never-asks', /its cross asks/], ['icon-shuts', /the toolbar asks too/], ['drops', /the change is kept/], ['not-saved', /Save and hide saves it/]],
  'atlas-import': [['says-nothing', /says so/], ['no-threads', /tree and Threads/], ['no-undo', /Undo brings it back/]],
  'atlas-loadout': [['not-kept', /one less is saved/]],
  'atlas-icon': [['no-icon', /its icon is there/], ['no-device', /Threads, currency and device/], ['card-leaks', /gets nothing/], ['twice', /once/], ['icon-stays', /in a map it goes/]]
}
describe('Atlas strategies', { concurrency: 6 }, () => {
  test('its plans can be taken from the start on, and their links are read back', () => {
    const tree = treeOf(path.join(here, '../../../..')), ids = near(tree, 40), have = new Set([tree.from])
    assert.equal(ids.length, 40)
    for (const id of ids) { assert.ok([...tree.links.get(id)].some(o => have.has(o)), `${id}`); have.add(id) }
    assert.deepEqual(idsOf(linkOf(ids)), ids)
  })
  for (const [id, all] of Object.entries(WRONG)) {
    test(`${id} passes with an app that is right`, async () => {
      const r = await playPart(id, 1, app)
      assert.equal(r.result, 'PASS', r.said)
    })
    for (const [how, why] of all) test(`${id} fails with one that is wrong: ${how}`, async () => {
      const r = await playPart(id, 1, app, how)
      assert.equal(r.result, 'FAIL', r.said)
      assert.match(r.checks.filter(c => !c.ok).map(c => c.name).join('; '), why)
    })
  }
})
