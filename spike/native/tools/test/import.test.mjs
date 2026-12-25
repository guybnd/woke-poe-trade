// The parts of parts/import.mjs that need no page, over a made-up app whose first start is the real one's
// code, and then goes wrong in one thing. Needs `cargo build -p woke-setup --example first_start`.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { describe, test } from 'node:test'
import { fileURLToPath } from 'node:url'
import { playPart } from './fake/pc.mjs'
import { STEP } from './fake/import.mjs'

const app = path.join(path.dirname(fileURLToPath(import.meta.url)), 'fake/import.mjs')
const FIRST = 'taking-over-your-settings', CHECKS = `${FIRST}/your-own-checks`, LATER = `${FIRST}/added-later`, BOTH = `${FIRST}/settings-on-both-sides`, FILTER = `${FIRST}/your-loot-filter`, OLD = 'old-settings-files'
const WRONG = [
  [BOTH, 'touches', /today's folder is as it was/], [BOTH, 'login', /byte for byte/], [BOTH, 'login-goes', /byte for byte/], [BOTH, 'loses-native', /searches1/], [BOTH, 'no-newer', /searches1/],
  [BOTH, 'one-game', /builds2/], [BOTH, 'their-size', /own changes stay/], [BOTH, 'no-copy', /to the letter/], [BOTH, 'silent', /the log has the note/], [BOTH, 'adds-again', /second start adds nothing/], [BOTH, 'says-again', /does not come again/],
  [FILTER, 'keeps-filter', /filter is today's/], [FILTER, 'takes-changed', /changed by hand, is still/], [FILTER, 'filter-gone', /to the letter/], [FILTER, 'writes-filter', /own filter folders/], [FILTER, 'filter-again', /wrote neither again/], [FILTER, 'silent', /which came over/], [FILTER, 'touches', /today's folder is as it was/],
  [FIRST, 'silent', /the log says it took/], [FIRST, 'touches', /today's folder is as it was/], [FIRST, 'loses-list', /every list/], [FIRST, 'no-looks', /looks/], [FIRST, 'one-site', /poe2\.re/], [FIRST, 'takes-login', /no login/], [FIRST, 'dead-button', /Try again starts/],
  [CHECKS, 'loses-check', /both older checks/], [CHECKS, 'other-key', /third of the same/],
  [LATER, 'silent', /what was added/], [LATER, 'loses-check', /as it was, and theirs/], [LATER, 'keeps-half', /after a start ended half way/], [LATER, 'touches', /today's folder is as it was/],
  [OLD, 'silent', /says why/], [OLD, 'takes-old', /nothing came over/]
]
/** Built from older code than what is here: it would fail for what it can't do yet. */
const stale = () => {
  const from = path.join(path.dirname(fileURLToPath(import.meta.url)), '../../crates/setup'), at = fs.statSync(STEP).mtimeMs
  return ['src', 'examples'].flatMap(d => fs.readdirSync(path.join(from, d), { recursive: true }).map(f => path.join(from, d, f))).find(f => f.endsWith('.rs') && fs.statSync(f).mtimeMs > at)
}
describe('taking over the settings', { concurrency: 4, skip: !fs.existsSync(STEP) && 'first_start is not built' }, () => {
  test('first_start is built from the code that is here', () => assert.equal(stale(), undefined, 'build it again: cargo build -p woke-setup --example first_start'))
  for (const [id, want] of [[BOTH, 'PASS'], [FILTER, 'PASS'], [FIRST, 'PASS'], [CHECKS, 'UNPROVEN'], [LATER, 'PASS'], [OLD, 'PASS']]) for (const game of [1, 2]) test(`${id} with an app that is right, PoE ${game}`, async () => {
    const r = await playPart(id, game, app)
    assert.equal(r.result, want, r.said)
  })
  for (const [id, how, why] of WRONG) test(`${id} fails with one that is wrong: ${how}`, async () => {
    const r = await playPart(id, 1, app, how)
    assert.equal(r.result, 'FAIL', r.said)
    assert.match(r.why, why)
  })
})
