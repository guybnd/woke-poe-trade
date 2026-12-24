// A Settings page asked for with a price check still up (parts/settings-page.mjs), over a made-up app.
import test from 'node:test'
import assert from 'node:assert/strict'
import { page } from './parts/settings-page.mjs'

/** The check has the keyboard, so the game isn't in front, and the pages don't show under it. */
function app () {
  const s = { check: true, open: true, did: [] }
  return Object.assign(s, {
    session: { kept: '/nowhere' },
    place: (_, name) => (s.check && ['name', 'filters'].includes(name) ? [0, 0, 9, 9] : null),
    places: () => [],
    async act (what) { s.did.push(what) },
    async key (what) { s.did.push(what); if (what === 'Escape') s.check = s.open = false },
    async overlay (on) { s.open = on; return true },
    async wait (f) { return await f() },
    async gone () { return true },
    async shows () { return s.open && !s.check },
    async js () { return s.open && !s.check },
    async press (_, __, name) { s.did.push(name) },
    async must () { throw new Error('clicked for Settings with the price check in the way') }
  })
}

test('a price check that is still up is shut before a Settings page is opened', async () => {
  const p = app()
  await page(p, 'Price check')
  assert.ok(!p.check && p.open)
  assert.ok(p.did.indexOf('Escape') < p.did.indexOf('Price check'))
})
