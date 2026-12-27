// The parts of parts/last-gaps.mjs over a made-up app that is right, and then wrong in one thing. The circle on the
// checked item is judged in made-up pictures.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'
import { circleIn } from './parts/last-gaps.mjs'
import { Picture } from './png.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/last-gaps.mjs')
const WRONG = {
  'filter-warnings/older': [
    ['always', /there is no Reload now/], ['in-map', /told nothing/], ['no-reload', /card has Reload now/], ['twice', /tells the game, once/], ['stays', /is gone then/],
    ['warns-always', /warns of nothing yet/], ['no-warning', /does otherwise with it/], ['saves-itself', /./], ['dead', /Save writes it/], ['untold', /and tells the game, once/]
  ],
  'app-log/other-program': [['deaf', /of the other program, once/], ['names-letters', /not which letters/], ['on-disk', /no file has/], ['bare-on-disk', /no file has/], ['hears-always', /hears nothing there/]],
  movement: [['window-jumps', /comes into place/], ['window-goes-on', /stands still/], ['tab-jumps', /slides in/], ['page-slides', /as today's/], ['deaf', /while it is still on its way/], ['window-anyway', /off, the window/], ['tab-anyway', /off, the page of a tab/], ['unsaved', /is saved/]],
  'smooth-scrolling': [['wheel-jumps', /the wheel glides/], ['page-down-jumps', /Page Down glides/], ['wheel-anyway', /off, the wheel/], ['page-down-anyway', /off, Page Down/], ['stuck', /the wheel scrolls/]],
  'mouse-pointers/held': [['no-lens', /as soon as Ctrl is down/], ['lens-late', /as soon as Ctrl is down/], ['lens-always', /gold over a mod line/], ['lens-on-numbers', /on a number box/], ['lens-everywhere', /on the cross/], ['no-orb', /is the mouse/], ['small-orb', /as big as today/], ['orb-only-there', /over the item/], ['stays-in-hand', /Escape puts it down/]],
  'movement/rests': [['draws-on', /nothing more is drawn/], ['draws-shut', /with all shut/], ['stuck', /the page scrolls/]]
}
describe('what the other parts leave out', { concurrency: 4 }, () => {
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

test('the names of the pointers are those the test program says', () => {
  const says = fs.readFileSync(path.join(path.dirname(app), '../../../crates/app/examples/pointer/mod.rs'), 'utf8')
  for (const n of ['a lens', 'an orb', 'gold', 'across']) assert.ok(says.includes(`"${n}"`), n)
})
test('the circle is found at any size, and one that hides the item is told from one that does not', () => {
  const GAME = [28, 44, 58], over = (under, v, a) => under.map(u => u + (v - u) * a)
  /** The game's picture with a circle on it: `ground` is what lies right under the circle. */
  const drawn = (r, { ground = GAME, ring = 0.35, dot = 0.5 } = {}) => {
    const pic = Object.assign(new Picture(600, 600, Buffer.alloc(600 * 600 * 3)), { each: 3 })
    for (let y = 0; y < 600; y++) {
      for (let x = 0; x < 600; x++) {
        const d = Math.hypot(x - 300, y - 300), shade = d < r ? ground : d < r + 3 ? over(GAME, 0, 0.4) : GAME, first = d < r ? over(shade, 255, ring) : shade
        pic.data.set((d < r / 4 ? over(first, 255, dot) : first).map(Math.round), (y * 600 + x) * 3)
      }
    }
    return pic
  }
  for (const r of [40, 61, 90]) {
    const c = circleIn(drawn(r), [300, 300])
    assert.ok(Math.abs(c.size - r) <= 5 && c.there && c.middle && c.through && !c.none, c.told)
  }
  // As it was drawn on 25 December: its shadow lay under all of it.
  const hides = circleIn(drawn(61, { ground: [0, 0, 0] }), [300, 300])
  assert.ok(hides.there && hides.middle && !hides.through, hides.told)
  assert.equal(circleIn(drawn(0), [300, 300]), null)
  assert.ok(circleIn(drawn(0), [300, 300], 61).none)
  assert.ok(!circleIn(drawn(61, { dot: 0 }), [300, 300]).middle)
  assert.ok(!circleIn(drawn(61), [300, 300], 61).none)
})
