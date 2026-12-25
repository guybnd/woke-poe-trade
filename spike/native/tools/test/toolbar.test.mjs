// The parts of parts/toolbar.mjs that need no tools' page, over a made-up toolbar that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'
import { chartOnScreen } from './parts/net-worth.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/toolbar.mjs')
const PARTS = { 'dock-while-playing': [1, 2], 'dock-while-playing/opened-again': [1, 2], pins: [1, 2], 'wickerman-icon': [1], 'small-toolbar-bits': [1, 2], 'filter-dock-icon': [1, 2], 'taken-key-warning': [1, 2], 'taken-key-warning/goes': [1, 2] }
const WRONG = [
  ['dock-while-playing', 'card-stays', /its card shuts/], ['dock-while-playing', 'leaks', /the click itself stays/], ['dock-while-playing', 'stays-gone', /is back in the next area/],
  ['dock-while-playing/opened-again', 'same-pixel', /same pixel/], ['dock-while-playing/opened-again', 'opens-blind', /left on it/], ['dock-while-playing/opened-again', 'blinks', /stays open/],
  ['pins', 'no-pin', /the card is pinned/], ['pins', 'swallows', /goes to the game/], ['pins', 'one-place', /in a map again/],
  ['wickerman-icon', 'icon-stays', /goes in Scriptorium/], ['small-toolbar-bits', 'by-one', /by 5/], ['filter-dock-icon', 'not-saved', /it is saved/],
  ['taken-key-warning', 'silent', /the log says/], ['taken-key-warning', 'no-key', /which key/], ['taken-key-warning/goes', 'warns-on', /the warning is gone/]
]
describe('the toolbar', { concurrency: 6 }, () => {
  for (const [id, games] of Object.entries(PARTS)) for (const game of games) test(`${id} passes with an app that is right, PoE ${game}`, async () => {
    const r = await playPart(id, game, app)
    assert.equal(r.result, 'PASS', r.said)
  })
  for (const [id, how, why] of WRONG) test(`${id} fails with one that is wrong: ${how}`, async () => {
    const r = await playPart(id, 1, app, how)
    assert.equal(r.result, 'FAIL', r.said)
    assert.match(r.why, why)
  })
})

test("the Net worth chart's place comes from the words around it, and from nothing else", () => {
  const layout = { chart: [-3987, 96, 364, 48], words: [['Net worth', [-3980, 16, 66, 15], true], ['0', [-3980, 34, 10, 20], true], ['Read 2m ago', [-3774, 179, 68, 14], false]] }
  const drawn = layout.words.map(([t, [x, y, w, h]]) => [t, [(x + 3999) * 1.5 + 700, y * 1.5 + 300, w * 1.5, h * 1.5]])
  assert.deepEqual(chartOnScreen(layout, drawn), { chart: [718, 444, 546, 72], beside: drawn[0][1] })
  assert.equal(chartOnScreen(layout, drawn.slice(0, 1)), null, 'one word says no size')
  assert.equal(chartOnScreen(layout, []), null)
  drawn[1][1][0] += 90
  assert.equal(chartOnScreen(layout, drawn), null, 'a word that is elsewhere')
})
