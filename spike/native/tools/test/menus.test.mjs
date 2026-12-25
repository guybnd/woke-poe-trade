// `menu-on-empty-screen` of parts/menus.mjs over a made-up app that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'
import { empty } from './parts/menus.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/menus.mjs'), id = 'menu-on-empty-screen'
describe('a menu and the empty screen', { concurrency: 6 }, () => {
  for (const game of [1, 2]) test(`passes with an app that is right, PoE ${game}`, async () => {
    const r = await playPart(id, game, app)
    assert.equal(r.result, 'PASS', r.said)
  })
  for (const [i, [how, why]] of [
    ['leaves', /the list of leagues: and only the menu/], ['filter-leaves', /the loot filter's search: and only the menu/], ['stays', /shuts the menu/], ['through', /the game gets nothing of that press/], ['unpins', /of a pinned check: the next press there/], ['never-leaves', /the next press there shuts the overlay/]
  ].entries()) test(`fails with one that ${how}`, async () => {
    const r = await playPart(id, 1 + i % 2, app, how)
    assert.equal(r.result, 'FAIL', r.said)
    assert.match(r.why, why)
  })
})
test('the empty place is off everything shown, and what covers the screen counts for nothing', () => {
  const screen = { w: 1000, h: 600 }, all = [[0, 0, 1000, 600], [0, 0, 400, 600], [700, 0, 300, 600], [400, 0, 300, 100]]
  const [[x, y], far] = empty(all, screen)
  assert.ok(x > 500 && x < 600 && y > 200 && y < 500 && far > 100, `${x} ${y} ${far}`)
  assert.ok(empty([[0, 0, 990, 400], [0, 400, 990, 200]], screen)[1] < 30)
})
