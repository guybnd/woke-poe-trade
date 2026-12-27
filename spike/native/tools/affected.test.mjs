// node --test tools/affected.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { affected, BASICS, modules, onWindows, newVersions, ownBase, SHOWS, PARTS } from './affected.mjs'

const all = modules()
const of = (...f) => affected(f.map(x => 'spike/native/' + x), all)

test('a price check fix tests the price check, not every module that uses it', () => {
  const a = of('crates/panel/src/top.rs')
  assert.deepEqual(a.tests, ['panel'])
  assert.deepEqual(a.parts, ['price-check-window'])
  assert.ok(a.check.includes('app'))
})
test('what shows a module is tested with it', () => assert.deepEqual(of('crates/price/src/lib.rs').tests, ['panel', 'price']))
// The owner's two examples.
test('resizing a trade search never tests the screen reader', () => {
  for (const f of ['crates/panel/src/map_board.rs', 'crates/searches/src/lib.rs', 'crates/search/src/lib.rs']) for (const m of ['screen', 'reads']) assert.ok(!of(f).tests.includes(m), `${f}: ${m}`)
})
test('an icon on a button tests its own panel only', () => {
  assert.deepEqual(affected(['renderer/public/images/tag-icons/new.png', 'spike/native/crates/panel/src/top.rs'], all).tests.filter(m => !['filter-ui', 'jewels'].includes(m)), ['panel'])
  assert.deepEqual(affected(['renderer/public/images/brand-new/icon.png'], all).tests, [])
  // A word that many modules have for something else, and the text beside the pictures.
  for (const f of ['armour', 'chaos']) assert.deepEqual(affected([`renderer/public/images/tag-icons/stats/${f}.png`], all).tests, ['panel'])
  assert.deepEqual(affected(['renderer/public/images/tag-icons/README.md'], all).tests, [])
  const league = affected(['renderer/public/images/poe2/new-one.png'], all).tests; assert.ok(league.length && league.length < 12, league.join())
})
test('a data file tests who names it, not everybody with data', () => {
  // Others may name them too some day: only never all that have data.
  for (const [f, m] of [['renderer/public/data/poe2/item-skills.json', 'panel'], ['renderer/src/web/woke/shared/leagues.json', 'feature']]) { const { tests } = affected([f], all); assert.ok(tests.includes(m) && tests.length < 6, `${f}: ${tests}`) }
  assert.deepEqual(affected(['renderer/public/data/nobody-reads-this.json'], all).tests, BASICS)
})
test('what reaches every module is compiled everywhere and tested in a few', () => {
  for (const f of ['Cargo.toml', 'Cargo.lock', 'vendor/gpui/src/window.rs']) {
    const a = of(f)
    assert.ok(a.everything && a.tests.length < 8, f)
    assert.equal(a.tests.length + a.check.length, Object.keys(all).length, f)
  }
  assert.deepEqual(of('vendor/README.md').tests, [])
})
test('a lock file with the same outside versions says nothing by itself', () => {
  const lock = (serde, more = '') => `[[package]]\nname = "serde"\nversion = "${serde}"\n\n[[package]]\nname = "woke-app"\nversion = "0.0.0"\ndependencies = [\n "serde",\n${more}]\n`
  assert.deepEqual(newVersions(lock('1.0.1'), lock('1.0.1', ' "woke-clock",\n')), [])
  assert.deepEqual(newVersions(lock('1.0.1'), lock('1.0.2')), ['serde'])
  const files = ['spike/native/Cargo.lock', 'spike/native/crates/panel/Cargo.toml']
  assert.deepEqual(affected(files, all, []).tests, ['panel'])
  assert.ok(affected(files, all, ['serde']).everything)
})
test('words need no tests, and an unknown file is said', () => {
  assert.deepEqual(of('old/STATUS.md', 'crates/look/README.md').tests, [])
  assert.deepEqual(of('packaging/build.sh').unknown, ['packaging/build.sh'])
})
test('recorded answers and shared items test what reads them', () => {
  assert.ok(of('goldens/price/price-poe2.ndjson.gz').tests.includes('price'))
  assert.ok(of('goldens/net/net-poe2.ndjson.gz').tests.includes('net'))
  assert.ok(of('goldens/parser-poe1.ndjson.gz').tests.includes('core'))
  assert.ok(of('goldens/loot/build-poe1.json.gz').tests.includes('filter-ui'))
  assert.ok(affected(['renderer/public/data/en/stats.ndjson'], all).tests.includes('core'))
  assert.deepEqual(affected(['renderer/src/App.vue'], all).tests, [])
})
test('a module whose tests use a changed one is compiled too', () => {
  for (const [name, m] of Object.entries(all)) for (const d of m.forTests) {
    const a = of(`crates/${d}/src/lib.rs`)
    assert.ok(a.tests.includes(name) || a.check.includes(name), `${name} after ${d}`)
  }
})
test('the maps name real modules and real on-screen parts', async () => {
  const there = new Set(), dir = new URL('./test/parts/', import.meta.url)
  for (const f of fs.readdirSync(dir)) for (const area of [(await import(new URL(f, dir).href)).default ?? []].flat()) for (const p of area.parts ?? []) there.add(p.id)
  for (const [m, to] of Object.entries(SHOWS)) for (const x of [m, ...to]) assert.ok(all[x], x)
  for (const [m, ids] of Object.entries(PARTS)) { assert.ok(all[m], m); for (const p of ids) assert.ok(there.has(p), p) }
})
test('a branch begins where no other pushed branch goes on, also once it is pushed itself', () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'affected-')), far = path.join(dir, 'far.git'), here = path.join(dir, 'here')
  const run = (cwd, ...a) => execFileSync('git', a, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).split('\n').filter(Boolean)
  run(dir, 'init', '-q', '--bare', far); run(dir, 'clone', '-q', far, here)
  const git = (...a) => run(here, '-c', 'user.name=t', '-c', 'user.email=t@t', '-c', 'core.hooksPath=', ...a)
  const commit = name => { git('commit', '-q', '--allow-empty', '-m', name); return git('rev-parse', 'HEAD')[0] }
  git('checkout', '-q', '-b', 'release'); commit('one'); const base = commit('two'); git('push', '-q', 'origin', 'release')
  git('checkout', '-q', '-b', 'fix'); const first = commit('three'), second = commit('four')
  assert.equal(ownBase(undefined, git), base)
  git('push', '-q', 'origin', 'fix')
  assert.equal(ownBase(undefined, git), base, 'pushed')
  // The same under a second name: nothing is this branch's own, so GitHub says since when.
  git('push', '-q', 'origin', 'fix:other')
  assert.equal(ownBase(undefined, git), second)
  assert.equal(ownBase(base, git), base)
  assert.equal(ownBase('0'.repeat(40), git), first)
  fs.rmSync(dir, { recursive: true, force: true })
})
test('what only Windows can test goes there, and nothing else', () => {
  const at = f => 'spike/native/crates/' + f, of = (f, tests) => onWindows(f.map(at), tests)
  assert.deepEqual(of([], ['web', 'panel']), ['web']); assert.deepEqual(of(['panel/src/row.rs'], ['panel']), [])
  assert.deepEqual(of(['net/src/http.rs', 'net/src/cookies.rs'], ['net', 'panel']), ['net']); assert.deepEqual(of(['net/src/cookies.rs'], ['net']), [])
  assert.deepEqual(of(['setup/src/windows.rs', 'loot/src/files.rs'], ['setup']), ['setup', 'loot']); assert.deepEqual(of(['window/src/lib.rs'], ['window']), [])
})
test('a test file is its own module\'s business, but for who borrows it', () => {
  const own = of('crates/sessions/tests/feature.rs'); assert.deepEqual([own.changed, own.tests, own.check], [['sessions'], ['sessions'], []])
  assert.deepEqual(of('crates/loot/tests/common/mod.rs').tests, ['filter-ui', 'loot'])
  assert.ok(of('crates/install/src/win/place.rs').tests.includes('home'), 'home tests a file of install')
})
