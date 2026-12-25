// The part of parts/league.mjs over a made-up app that is right, and over ones that don't follow in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/league.mjs'), ID = 'league-choice/settings'
const WRONG = [
  ['not-saved', /is saved/], ['deaf', /the app goes on in/], ['old-prices', /poe\.ninja is asked for.*a divine has the price/s], ['old-search', /after the pick: it is the league searched/], ['old-link', /after the pick: the Trade button's link/],
  ['old-last', /names the league now picked.*brought back: the Trade button's link/s], ['old-filter', /has the prices of that league/], ['overwrites', /the filter in the game is as it was/], ['quiet-icon', /icon says the filter is of the league before/],
  ['one-private', /from one private league to another/], ['forgets', /after a restart: it is the league searched/]
]
describe('a league picked in Settings', { concurrency: 4 }, () => {
  for (const game of [1, 2]) {
    test(`an app that follows it passes, PoE ${game}`, async () => {
      const r = await playPart(ID, game, app)
      assert.equal(r.result, 'PASS', r.said)
    })
    for (const [how, why] of WRONG) test(`one that is wrong fails: ${how}, PoE ${game}`, async () => {
      const r = await playPart(ID, game, app, how)
      assert.equal(r.result, 'FAIL', r.said)
      // `why` names only the first one.
      assert.match(r.checks.filter(c => !c.ok).map(c => c.name).join('\n'), why)
    })
  }
})
