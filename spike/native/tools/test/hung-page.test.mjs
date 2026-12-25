// `hung-page` over a made-up app that is right, and then wrong in one thing.
import test from 'node:test'
import assert from 'node:assert/strict'
import areas from './parts/hung-page.mjs'

/** `wrong`: "keeps": the game doesn't get its front; "clicks", "keys": they are lost; "opens": it comes up again by itself. */
async function play (wrong) {
  let front = true, open = false, done, got = [], late
  const bad = [], finds = { check: (name, ok) => { if (!ok) bad.push(name); return !!ok } }
  const p = {
    errors: [], asked: true, tidy: async () => 'rested',
    wait: async (what, ms) => { const end = Date.now() + Math.min(ms, 60); for (;;) { const v = await what(); if (v || Date.now() > end) return v; await new Promise(resolve => setTimeout(resolve, 5)) } },
    must: async () => { front = false; open = true }, box: async () => [300, 200, 400, 300], press: async () => {},
    front: async () => front, shows: async () => open && !front,
    got: async () => { const g = got.join(' '); got = []; return g },
    js: () => new Promise(resolve => { done = () => resolve('done'); late = setTimeout(() => { if (wrong === 'opens') front = false; done() }, 1400) }),
    key: async k => { if (k === 'Ctrl+Shift+Alt+Space' && wrong !== 'keeps') front = true; if (k === 'F5' && front && wrong !== 'keys') got.push('paste[/hideout]', 'Enter') },
    click: async () => { if (front && wrong !== 'clicks') got.push('click') },
    overlay: async on => { front = !on; return true }
  }
  try { await areas[0].parts[0].run({ player: p }, finds, {}) } finally { clearTimeout(late) }
  return bad
}
test('an app that gives the game back while its page is stuck passes', async () => assert.deepEqual(await play(), []))
for (const [wrong, name] of [['keeps', /its front back/], ['clicks', /a click where/], ['keys', /a chat key/], ['opens', /nothing opens/]]) {
  test(`one that is wrong in "${wrong}" fails`, async () => assert.match((await play(wrong)).join('; '), name))
}
