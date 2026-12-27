// The parts of parts/reads.mjs and parts/looks.mjs, over a made-up app that says what the
// real marks say for the same pictures (fake/said.txt), and then goes wrong in one thing.
import assert from 'node:assert/strict'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { of, pc, play, playPart, results } from './fake/pc.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/looks.mjs')
const read = async (id, game, what = {}) => {
  const root = pc(), { said } = await play(root, ['--only', id, '--game', String(game)], { FAKE_READS: JSON.stringify(what) })
  return { ...of(results(root), id, game), said }
}
describe('the on-screen reads', { concurrency: 6 }, () => {
  for (const [id, game, wrong] of [
    ['essence-scan', 1, { 'essence-17': ['none', /marks show/], 'essence-18': ['price', /prices of poe\.ninja/], 'essence-20': ['place', /where today's app has it/], 'essence-23': ['verdict', /"Corrupt" only/], 'essence-two': ['one-less', /a pin for each/] }],
    ['build-on-the-tree', 1, { 'passive-out': ['zoom', /in line with the picture/] }],
    ['atlas-tree', 1, { 'atlas-out': ['silent', /marks show/], 'atlas-in': ['stays', /they go/] }],
    ['expedition-solver', 2, { 'combos-1080p': ['one-less', /the same rows/], 'combos-1440p': ['moves', /stay the same/], rumours: ['one-less', /the same lines/], map: ['unread', /the same island/], island: ['silent', /marks show/] }]
  ]) {
    test(`${id} passes with what the real marks say`, async () => {
      const r = await read(id, game)
      assert.equal(r.result, 'PASS', r.said)
    })
    for (const [scene, [how, why]] of Object.entries(wrong)) {
      test(`${id} fails with ${scene} ${how}`, async () => {
        const r = await read(id, game, { [scene]: how })
        assert.equal(r.result, 'FAIL', r.said)
        assert.match(r.why, why)
        assert.ok(r.why.includes(`${scene}:`))
      })
    }
  }
  test('a picture bigger than the screen leaves it unproven', async () => assert.equal((await read('essence-scan', 1, { 'essence-20': 'big' })).result, 'UNPROVEN'))

  for (const [id, games, wrong] of [
    ['quick-rescans', [1, 2], [['slow', /within about a second/], ['stale', /its own marks/], ['rereads', /not read again/], ['goes-on', /the key ends it/]]],
    ['scan-tooltips', [1, 2], [['no-tooltips', /a pin says|a rune says/], ['eats-clicks', /has a click|had that click/]]],
    ['scan-tooltips', [2], [['not-carried', /takes the rune along/]]],
    ['unidentified-uniques', [1, 2], [['order', /is first, and marked/], ['all-marked', /no other is marked/], ['no-prices', /have their prices/], ['taken', /none was taken/]]]
  ]) {
    for (const game of games) {
      if (wrong[0][0] !== 'not-carried') test(`${id} passes with an app that is right, PoE ${game}`, async () => { const r = await playPart(id, game, app); assert.equal(r.result, 'PASS', r.said) })
      for (const [how, why] of wrong) test(`${id} fails with one that is ${how}, PoE ${game}`, async () => {
        const r = await playPart(id, game, app, how)
        assert.equal(r.result, 'FAIL', r.said)
        assert.match(r.why, why)
      })
    }
  }
})
