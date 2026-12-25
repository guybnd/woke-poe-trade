// A click after the wheel waits until the list stands still.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { Player } from './player.mjs'

/** Times of what the test program was sent. */
function made () {
  const sent = [], hear = new Set()
  const session = {
    until: f => new Promise(resolve => { const h = l => { const v = f(l); if (v !== undefined) { hear.delete(h); resolve(v) } }; hear.add(h) }),
    send: l => { sent.push([l, performance.now()]); setImmediate(() => { for (const h of [...hear]) h(`did ${l.split(' ')[0]}`) }) },
    log: []
  }
  const p = new Player(session, 0, '', { name: 'made', repo: '' })
  return { p, gaps: () => sent.slice(1).map(([, t], i) => t - sent[i][1]) }
}
for (const scroll of ['wheel -120', 'key PageDown', 'key Ctrl+PageUp']) for (const press of ['click 5 5', 'right 5 5', 'drag 1 1 5 5']) test(`${press} after ${scroll}`, async () => {
  const { p, gaps } = made()
  await p.act(scroll); await p.act('move 5 5'); await p.act(press); await p.act(press)
  const [move, first, second] = gaps()
  assert.ok(move < 100 && first + move >= 229 && second < 100, gaps().join())
})
test('no wait after any other key', async () => {
  const { p, gaps } = made()
  await p.act('key End'); await p.act('click 5 5')
  assert.ok(gaps()[0] < 100)
})
