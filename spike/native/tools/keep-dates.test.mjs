// node --test tools/keep-dates.test.mjs    (cargo on the PATH; a made-up workspace, about 20 s)
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync, spawnSync } from 'node:child_process'
import { keepDates } from './keep-dates.mjs'

const wait = ms => new Promise(resolve => setTimeout(resolve, ms))

test('only what changed since each crate was built is built again', async t => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'keep-dates-'))
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }))
  const put = (f, s) => { fs.mkdirSync(path.dirname(path.join(dir, f)), { recursive: true }); fs.writeFileSync(path.join(dir, f), s) }
  const git = (...a) => execFileSync('git', ['-c', 'user.name=t', '-c', 'user.email=t@t', '-c', 'core.autocrlf=false', ...a], { cwd: dir, stdio: 'pipe' })
  const commit = () => { git('add', '-A'); git('commit', '-qm', 'x') }
  // A new machine: every file dated now, and target/ as it was saved. Then a build of `packages`.
  const run = async (...packages) => {
    await wait(1100)
    const walk = d => { for (const e of fs.readdirSync(d, { withFileTypes: true })) { if (e.name === '.git' || e.name === 'target') continue; const f = path.join(d, e.name); if (e.isDirectory()) walk(f); fs.utimesSync(f, new Date(), new Date()) } }
    walk(dir)
    await keepDates(dir, path.join(dir, 'target/kept-dates.json'))
    await wait(1100)
    const r = spawnSync('cargo', ['build', '--offline', ...packages.flatMap(p => ['-p', p])], { cwd: dir, encoding: 'utf8' })
    assert.equal(r.status, 0, r.stderr)
    return [...r.stderr.matchAll(/Compiling (\w+)/g)].map(m => m[1]).sort()
  }
  put('.gitignore', 'target/\n')
  put('Cargo.toml', '[workspace]\nresolver = "2"\nmembers = ["one", "two", "watch"]\n')
  for (const n of ['one', 'two', 'watch']) { put(`${n}/Cargo.toml`, `[package]\nname = "${n}"\nversion = "0.0.0"\nedition = "2021"\n`); put(`${n}/src/lib.rs`, 'pub fn a() {}\n') }
  put('data/words.txt', 'a')
  put('one/src/lib.rs', 'pub const W: &str = include_str!("../../data/words.txt");\n')
  put('watch/build.rs', 'fn main() { println!("cargo:rerun-if-changed=seen"); }\n')
  put('watch/seen/a.txt', 'a'); put('watch/seen/b.txt', 'b')
  git('init', '-q'); commit()
  spawnSync('cargo', ['generate-lockfile', '--offline'], { cwd: dir }); commit()

  assert.deepEqual(await run(), ['one', 'two', 'watch'])
  assert.deepEqual(await run(), [], 'nothing changed')
  put('data/words.txt', 'b'); commit()
  assert.deepEqual(await run(), ['one'], 'a file outside the crate')
  fs.rmSync(path.join(dir, 'watch/seen/b.txt')); commit()
  assert.deepEqual(await run(), ['watch'], 'a file gone from a watched folder')
  // Changed in a run that didn't build it: the next one still has to.
  put('two/src/lib.rs', 'pub fn b() {}\n'); commit()
  assert.deepEqual(await run('one'), [])
  assert.deepEqual(await run(), ['two'], 'changed while it was not built')
  // Back to an older content is a change too.
  put('two/src/lib.rs', 'pub fn a() {}\n'); commit()
  assert.deepEqual(await run(), ['two'], 'put back')
  // Edited after the checkout, then committed as it is.
  put('two/src/lib.rs', 'pub fn c() {}\n')
  assert.deepEqual(await run(), ['two'], 'edited, not committed')
})
