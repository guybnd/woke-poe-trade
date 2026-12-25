// The parts of parts/jewel-windows.mjs over a made-up app that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/jewel-windows.mjs')
const WRONG = {
  'jewel-searcher': [['no-find', /typing leaves/], ['unsaved', /ticks all of them/], ['no-must', /a must/], ['no-load', /brings them back/], ['forgets', /after a restart/]],
  'forbidden-pairs': [['no-tip', /tooltip has its name/], ['no-check', /opens our price check/]],
  'pale-sovereign': [['unsaved', /a tick on one/], ['no-find', /typing finds/]],
  'timeless-seeds': [['no-seeds', /its seeds come/], ['unsaved', /the stat is kept/], ['same-seeds', /another jewel/], ['forgets', /after a restart/]],
  'poe-1-tool-windows': [['no-find', /typing leaves/], ['escape-shuts', /shuts the list alone/], ['unsaved', /ticks a mod/], ['no-tip', /has a tooltip/], ['no-check', /price check opens/], ['no-load', /brings them back/], ['forgets', /after a restart/]]
}
const GAMES = { 'jewel-searcher': [1, 2], 'pale-sovereign': [2] }
describe("The Jewel searcher and Watcher's Eye finder", { concurrency: 8 }, () => {
  for (const [id, wrong] of Object.entries(WRONG)) {
    for (const game of GAMES[id] ?? [1]) test(`${id} passes with an app that is right, PoE ${game}`, async () => {
      const r = await playPart(id, game, app)
      assert.equal(r.result, 'PASS', `${r.why}\n${r.said}`)
    })
    for (const [how, why] of wrong) test(`${id} fails with one that is wrong: ${how}`, async () => {
      const r = await playPart(id, GAMES[id]?.at(-1) ?? 1, app, how)
      assert.notEqual(r.result, 'PASS', r.said)
      assert.match(r.why, why)
    })
  }
})
