// The parts of parts/market-windows.mjs over a made-up app that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/market-windows.mjs')
const WRONG = {
  market: [['no-price', /each with its price/], ['no-sort', /sorts by it/], ['no-filter', /the filter leaves/], ['no-tip', /its tooltip/], ['not-watched', /on the watchlist/], ['unsaved', /an alert typed for it is kept/], ['keeps', /Escape keeps none/], ['forgets', /after a restart/], ['no-undo', /Undo brings it back/]],
  'market-alert': [['no-alert', /the alert is past/], ['not-recorded', /the prices are saved/], ['no-icon', /no market icon/], ['nameless', /which names it/]],
  'stacked-decks': [['unsorted', /comes first/], ['keeps', /Escape keeps the old price/], ['unsaved', /the settings file has it/], ['no-undo', /count again/], ['forgets', /after a restart/]],
  'flips-and-disenchant': [['skeleton', /Essences: it has its list/], ['one-list', /another list/], ['unsaved', /is kept/], ['dust-all', /its filter leaves/], ['forgets', /after a restart/]],
  'flips-weights': [['no-weights', /opens the settings/], ['weights-away', /weights in view/]],
  'stacked-decks-price': [['keeps', /Escape keeps the old price/], ['unsaved', /Enter saves yours/], ['holds', /the game has the keyboard/]],
  'big-card-sound': [['cheap-too', /cheap card/], ['silent', /is heard/], ['no-popup', /its popup shows/], ['twice', /no second time/], ['stays', /the popup goes/]]
}
describe('Market and the price tools', { concurrency: 8 }, () => {
  for (const [id, wrong] of Object.entries(WRONG)) {
    for (const game of id.startsWith('market') ? [1, 2] : [1]) test(`${id} passes with an app that is right, PoE ${game}`, async () => {
      const r = await playPart(id, game, app)
      assert.equal(r.result, 'PASS', `${r.why}\n${r.said}`)
    })
    for (const [how, why] of wrong) test(`${id} fails with one that is wrong: ${how}`, async () => {
      const r = await playPart(id, 1, app, how)
      assert.notEqual(r.result, 'PASS', r.said)
      assert.match(r.why, why)
    })
  }
})
