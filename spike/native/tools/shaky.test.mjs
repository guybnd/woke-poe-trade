// node --test tools/shaky.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { SAYS, keep, said, table } from './shaky.mjs'

test('what a check says of them is heard, also from another machine', () => {
  assert.deepEqual(said(`Fine\n${SAYS}price: a::b\ndevbox | ${SAYS}live: sets\n  tests 3 passed`), ['price: a::b', 'live: sets'])
})
test('the list: the most often first, with where and when last', t => {
  const file = path.join(fs.mkdtempSync(path.join(os.tmpdir(), 'shaky-')), 'list'); t.after(() => fs.rmSync(path.dirname(file), { recursive: true, force: true }))
  keep('.', ['live: sets'], 'devbox', { file, at: new Date('2026-12-27T08:00:00Z') }); keep('.', ['price: a::b'], 'devbox', { file, at: new Date('2026-12-27T09:00:00Z') }); keep('.', ['price: a::b'], 'GitHub', { file, at: new Date('2026-12-28T07:30:00Z') }); keep('.', [], 'devbox', { file })
  assert.deepEqual(table(fs.readFileSync(file, 'utf8')), ['  2 x  price: a::b  (devbox, GitHub, last 2026-12-28 07:30Z)', '  1 x  live: sets  (devbox, last 2026-12-27 08:00Z)']); assert.deepEqual(table(''), [])
})
