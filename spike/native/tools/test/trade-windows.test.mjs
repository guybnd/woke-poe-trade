// The parts of parts/trade-windows.mjs over a made-up app that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/trade-windows.mjs')
const WRONG = {
  'trades-window': [['loses', /both whispers/], ['no-name', /with item and price/], ['twice', /writes "\/invite Window_buyer" once/], ['no-undo', /Undo brings it back/], ['not-logged', /the log has the trade once/], ['no-price', /with its price/], ['sums', /its sums/], ['forgets', /after a restart/]],
  'trades-item-menu': [['no-copy', /Copy copies/], ['menu-leaks', /no click of it/], ['eats-keys', /goes to the game/]],
  'trade-searches-window': [['both-games', /none of the other game/], ['list-hears', /typing there reaches the page/], ['both-hear', /the page hears none/], ['stuck', /Escape in the page/]],
  'site-without-the-page': [['needs-it', /nothing that needs the page/], ['whole-page', /without today's page/], ['unseen-page', /a click in it reaches it/], ['in-the-way', /a click is the game's/], ['under', /three times more/], ['stuck', /Escape in it/], ['stays', /shuts its window/], ['empty-page', /no empty page beside it/], ['browser-goes', /an empty one keeps the browser/], ['never-ends', /the browser ends/]],
  'site-keeps-crashing': [['stays-broken', /loads again by itself/], ['hammers', /not asked for again/], ['says-no-more', /with a button/], ['dead-button', /brings it back/]],
  'trade-site-alone': [['under', /shut and opened, three times/], ['no-login', /in the browser that has the login/], ['two-browsers', /no other browser started/], ['unseen-page', /a click in it reaches it/], ['too-small', /it fills its pane/], ['left-behind', /goes along with its window/]],
  'site-ends-overlay-up': [['ends-under-it', /while its page is open/], ['overlay-holds', /ends in time/], ['overlay-is-use', /ends in time/], ['too-soon', /ends in time/], ['not-again', /the page comes back/], ['to-the-game', /the overlay is still open/], ['escape-leaks', /Escape goes back/]],
  'alert-live-search': [['says-nothing', /says that it stopped/], ['drops', /still in the list/], ['silent', /the new one is heard/], ['noisy', /nothing is heard before/], ['unseen', /it is seen/], ['goes-on', /asked no more/]]
}
describe('Trades and Trade searches', { concurrency: 8 }, () => {
  for (const [id, wrong] of Object.entries(WRONG)) {
    for (const game of [1, 2]) test(`${id} passes with an app that is right, PoE ${game}`, async () => {
      const r = await playPart(id, game, app)
      assert.equal(r.result, 'PASS', r.said)
    })
    for (const [how, why] of wrong) test(`${id} fails with one that is wrong: ${how}`, async () => {
      const r = await playPart(id, 1, app, how)
      assert.equal(r.result, 'FAIL', r.said)
      assert.match(r.why, why)
    })
  }
})
