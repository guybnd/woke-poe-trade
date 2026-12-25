// The part of parts/pointers.mjs over a made-up app that is right, and then wrong in one thing.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'

const here = path.dirname(fileURLToPath(import.meta.url)), app = path.join(here, 'fake/pointers.mjs')
describe('the mouse pointers', { concurrency: 4 }, () => {
  for (const game of [1, 2]) test(`pass with an app that is right, PoE ${game}`, async () => {
    const r = await playPart('mouse-pointers', game, app)
    assert.equal(r.result, 'PASS', r.said)
  })
  for (const [how, why] of [['windows', /gold on its cross/], ['too-small', /dark on its title bar/], ['dark-in-play', /gold on a button of its card/], ['no-line', /a gold line goes round/]]) test(`fail with one that is wrong: ${how}`, async () => {
    const r = await playPart('mouse-pointers', 1, app, how)
    assert.equal(r.result, 'FAIL', r.said)
    assert.match(r.checks.filter(c => !c.ok).map(c => c.name).join('; '), why)
  })
})
test('the names the part waits for are those the test program says', () => {
  const says = fs.readFileSync(path.join(here, '../../crates/app/examples/pointer/mod.rs'), 'utf8')
  for (const n of ['dark', 'gold', 'across', 'down', 'a hand', 'text', 'corner']) assert.ok(says.includes(`"${n}"`), n)
})
