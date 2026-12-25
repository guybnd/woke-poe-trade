// A Settings page asked for with a price check still up (parts/settings-page.mjs), over a made-up app. The rest of
// that file is tried on the real window: fake/settings.mjs.
import test from 'node:test'
import assert from 'node:assert/strict'
import { Player } from './player.mjs'
import { of, page, press, up } from './parts/settings-page.mjs'

/** The check has the keyboard, so the game isn't in front, and the window of Settings doesn't show under it. */
function app () {
  const s = { check: true, open: true, on: '', did: [] }
  const now = () => (s.check ? { name: [0, 0, 9, 9], filters: [0, 0, 9, 9] } : s.open ? { settings: [0, 0, 900, 600], close: [870, 5, 25, 25], list: [0, 50, 200, 500], main: [200, 50, 700, 500] } : {})
  const words = () => (s.check || !s.open ? [] : [['Price check', [10, 100, 100, 20]], ...(s.on ? [[`page ${s.on}`, [210, 60, 300, 20]]] : [])])
  return Object.assign(s, {
    inside: Player.prototype.inside,
    session: { kept: '/nowhere' },
    place: (_, name, kind) => (kind === 'words' ? words().find(w => w[0] === name)?.[1] : now()[name]) ?? null,
    places: (_, kind) => (kind === 'words' ? words() : Object.entries(now())),
    async act (what) { s.did.push(what) },
    async key (what) { s.did.push(what); if (what === 'Escape') s.check = s.open = false },
    async click ([x, y]) { s.did.push('click'); if (x < 200 && y === 110) s.on = 'Price check' },
    async overlay (on) { s.open = on; return true },
    async wait (f) { return await f() },
    async at () { throw new Error('clicked for Settings with the price check in the way') },
    async gone () { return true }
  })
}

test('a price check that is still up is shut before a Settings page is opened', async () => {
  const p = app()
  await page(p, 'Price check')
  assert.ok(!p.check && p.open && p.on === 'Price check')
  assert.ok(p.did.indexOf('Escape') < p.did.indexOf('click'))
})
test('a page or a row that is not there is said, not passed over', async () => {
  const p = app()
  await assert.rejects(page(p, 'No such page'), /no page No such page/)
  await page(p, 'Price check')
  await assert.rejects(press(p, of('No such row')), /No such row isn't on the page/)
})
test("another window's gear and list are not those of Settings", async () => {
  const p = Object.assign(app(), { check: false })
  p.places = () => [['woke-pob-builds', [0, 0, 400, 300]], ['list', [10, 60, 380, 200]], ['settings', [300, 5, 25, 25]], ['close', [370, 5, 25, 25]]]
  assert.equal(up(p), false)
})
