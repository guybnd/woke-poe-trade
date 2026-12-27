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
/** The windows of the run in which nothing was shut: all but the filter at one place, one over the other. */
const PILE = [
  ['woke-essence-scan', [769, 217, 853, 253]], ['settings', [1470, 226, 30, 30]], ['close', [1579, 226, 30, 30]],
  ['woke-run-timer', [769, 217, 452, 651]], ['settings', [1069, 226, 30, 30]], ['close', [1178, 226, 30, 30]],
  ['loot-filter', [547, 140, 1467, 1159]], ['close', [1971, 149, 30, 30]],
  ['woke-challenges', [769, 217, 1790, 1222]], ['settings', [2388, 226, 30, 30]], ['close', [2516, 226, 30, 30]],
  ['woke-net-worth', [769, 217, 948, 392]], ['settings', [1565, 226, 30, 30]], ['close', [1674, 226, 30, 30]]
]
/** An app with these windows: a click reaches the one on top there, and shuts it only on its cross. */
function piled (stays = null) {
  const { p } = made(), up = [], clicks = []
  for (const a of PILE) if (/^(woke-|loot)/.test(a[0])) up.push([a]); else up.at(-1).push(a)
  const within = ([x, y], b) => x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]
  p.places = () => up.flat()
  p.overlay = async () => true
  p.front = async () => true
  p.click = async at => {
    const top = up.findLast(w => within(at, w[0][1]))
    clicks.push(top?.[0][0])
    if (top && top[0][0] !== stays && within(at, top.at(-1)[1])) up.splice(up.indexOf(top), 1)
  }
  return { p, up, clicks }
}
test("each window has its own cross, and a gear is no window", () => {
  const { p } = piled()
  assert.deepEqual(p.windows().map(w => [w.name, w.cross[0]]), [['woke-essence-scan', 1579], ['woke-run-timer', 1178], ['loot-filter', 1971], ['woke-challenges', 2516], ['woke-net-worth', 1674]])
  assert.deepEqual(p.tools(), ['woke-essence-scan', 'woke-run-timer', 'woke-challenges', 'woke-net-worth'])
})
test('tidy shuts what lies over the others first', async () => {
  const { p, up, clicks } = piled()
  assert.equal(await p.tidy(), 'rested')
  assert.deepEqual([up.length, clicks], [0, ['woke-net-worth', 'woke-challenges', 'loot-filter', 'woke-run-timer', 'woke-essence-scan']])
})
test('tidy leaves the loot filter when nothing is under it, and says what it could not shut', async () => {
  const { p, up } = piled()
  up.splice(0, 2)
  assert.equal(await p.tidy(), 'rested')
  assert.deepEqual(up.map(w => w[0][0]), ['loot-filter'])
  const { p: q } = piled('woke-net-worth')
  assert.match(await q.tidy(), /^still open: .*woke-net-worth/)
})
test('no wait after any other key', async () => {
  const { p, gaps } = made()
  await p.act('key End'); await p.act('click 5 5')
  assert.ok(gaps()[0] < 100)
})
