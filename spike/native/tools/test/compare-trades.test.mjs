// tools/compare/trades.mjs: what it starts the two apps with, and that its verdict can fail.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { APPS, settings, table, whispers } from '../compare/trades.mjs'

const KEYS = ['restOwn', 'bothOwn', 'bothSet', 'shutOwn', 'shutSet', 'woke-trade first', 'woke-trade again', 'woke-trade-searches first', 'woke-trade-searches again']
const rows = (native = 100) => APPS.flatMap(app => [1, 2].map(game => ({ app, game, ...Object.fromEntries(KEYS.map(k => [k, app === 'native' ? native : 200])) })))
test('native lower and sooner in all of it passes, and nothing else', () => {
  assert.ok(table(rows()).fine)
  assert.ok(!table(rows(200)).fine, 'as much is not lower')
  assert.ok(!table([]).fine, 'nothing measured')
  for (const k of KEYS) { const l = rows(); delete l[1][k]; const t = table(l); assert.ok(!t.fine, k); assert.match(t.text, /NOT MEASURED/) }
})
test('each game has its own offers and searches, none of them on the trade site', () => {
  for (const game of [1, 2]) {
    const c = settings(game, '/made/up'), s = c.widgets.filter(w => w.wmType === 'woke-trade-searches'), list = game === 2 ? s[0].poe2.entries : s[0].entries
    assert.equal(s.length, 1)
    assert.equal(list.length, 40)
    assert.ok(list.every(e => e.url.startsWith('http://127.0.0.1:')))
    assert.ok([c.clientLog, c.gameConfig, c.woke.poe2.clientLog, c.woke.poe2.gameConfig].every(f => f.replaceAll('\\', '/').startsWith('/made/up')))
    assert.equal(whispers(game).match(/@From Memory_buyer_\d+:/g).length, 12)
  }
})
