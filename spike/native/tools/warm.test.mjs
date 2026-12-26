// node --test tools/warm.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { takeTimes } from './warm.mjs'

const git = (cwd, ...x) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@example.com', ...x], { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim()

test('a folder with the same contents gets the old time, one with a change does not', () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'warm-')), a = path.join(root, 'a'), b = path.join(root, 'b')
  for (const d of ['same', 'changed']) { fs.mkdirSync(path.join(a, d), { recursive: true }); fs.writeFileSync(path.join(a, d, 'f'), 'x\n') }
  git(a, 'init', '-q'); git(a, 'add', '.'); git(a, 'commit', '-qm', 'one'); git(root, 'clone', '-q', a, b)
  fs.writeFileSync(path.join(b, 'changed/f'), 'y\n'); git(b, 'commit', '-qam', 'two')
  const old = new Date('2026-01-01T00:00:00Z')
  for (const d of ['same', 'changed']) fs.utimesSync(path.join(a, d), old, old)
  takeTimes(a, git(a, 'rev-parse', 'HEAD'), b, git(b, 'rev-parse', 'HEAD'))
  assert.equal(fs.statSync(path.join(b, 'same')).mtimeMs, +old)
  assert.notEqual(fs.statSync(path.join(b, 'changed')).mtimeMs, +old)
})
test('only files with the same contents get the old time', () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'warm-')), a = path.join(root, 'a'), b = path.join(root, 'b')
  fs.mkdirSync(a); git(a, 'init', '-q')
  for (const f of ['same.rs', 'changed.rs', 'gone.rs']) fs.writeFileSync(path.join(a, f), f + '\n')
  git(a, 'add', '.'); git(a, 'commit', '-qm', 'one')
  git(root, 'clone', '-q', a, b)
  fs.writeFileSync(path.join(b, 'changed.rs'), 'other\n'); fs.writeFileSync(path.join(b, 'new.rs'), 'new\n'); fs.rmSync(path.join(b, 'gone.rs'))
  git(b, 'add', '-A'); git(b, 'commit', '-qm', 'two')
  const old = new Date('2026-01-01T00:00:00Z'), older = new Date('2025-01-01T00:00:00Z')
  for (const f of ['same.rs', 'changed.rs']) fs.utimesSync(path.join(a, f), old, old)
  // Even a changed file that looks older than the build has to count as new.
  for (const f of ['same.rs', 'changed.rs', 'new.rs']) fs.utimesSync(path.join(b, f), older, older)
  const n = takeTimes(a, git(a, 'rev-parse', 'HEAD'), b, git(b, 'rev-parse', 'HEAD'))
  const at = f => fs.statSync(path.join(b, f)).mtimeMs
  assert.deepEqual(n, { same: 1, other: 2 })
  assert.equal(at('same.rs'), +old)
  for (const f of ['changed.rs', 'new.rs']) assert.ok(Date.now() - at(f) < 60_000, f)
})
