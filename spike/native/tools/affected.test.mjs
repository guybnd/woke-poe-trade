// node --test tools/affected.test.mjs
import test from 'node:test'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { affected, modules, SHOWS, PARTS } from './affected.mjs'

const all = modules()
const of = (...f) => affected(f.map(x => 'spike/native/' + x), all)

test('a price check fix tests the price check, not every module that uses it', () => {
  const a = of('crates/panel/src/top.rs')
  assert.deepEqual(a.tests, ['panel'])
  assert.deepEqual(a.parts, ['price-check'])
  assert.ok(a.check.includes('app'))
})
test('what shows a module is tested with it', () => assert.deepEqual(of('crates/price/src/lib.rs').tests, ['panel', 'price']))
test('the lock file and the vendored drawing code reach everything', () => {
  assert.equal(of('Cargo.lock').tests.length, Object.keys(all).length)
  assert.ok(of('vendor/gpui/src/window.rs').everything)
})
test('words need no tests, and an unknown file is said', () => {
  assert.deepEqual(of('STATUS.md', 'crates/look/README.md').tests, [])
  assert.deepEqual(of('packaging/build.sh').unknown, ['packaging/build.sh'])
})
test('recorded answers and shared items test what reads them', () => {
  assert.ok(of('goldens/price/price-poe2.ndjson.gz').tests.includes('price'))
  assert.ok(of('goldens/net/net-poe2.ndjson.gz').tests.includes('net'))
  assert.ok(of('goldens/parser-poe1.ndjson.gz').tests.includes('core'))
  assert.ok(of('goldens/loot/build-poe1.json.gz').tests.includes('filter-ui'))
  assert.ok(affected(['testing/fixtures/items/rare-belt.txt'], all).tests.length > 3)
  assert.ok(affected(['renderer/public/data/en/stats.ndjson'], all).tests.includes('core'))
  assert.deepEqual(affected(['testing/fixtures/poe2-parity/parse.json'], all).unknown, ['testing/fixtures/poe2-parity/parse.json'])
  assert.deepEqual(affected(['renderer/src/App.vue'], all).tests, [])
})
test('a module whose tests use a changed one is compiled too', () => {
  for (const [name, m] of Object.entries(all)) for (const d of m.forTests) {
    const a = of(`crates/${d}/src/lib.rs`)
    assert.ok(a.tests.includes(name) || a.check.includes(name), `${name} after ${d}`)
  }
})
test('the maps name real modules and real part files', () => {
  for (const [m, to] of Object.entries(SHOWS)) for (const x of [m, ...to]) assert.ok(all[x], x)
  for (const [m, files] of Object.entries(PARTS)) { assert.ok(all[m], m); for (const f of files) assert.ok(fs.existsSync(new URL(`./test/parts/${f}.mjs`, import.meta.url)), f) }
})
