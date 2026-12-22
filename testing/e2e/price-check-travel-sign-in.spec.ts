// Signed out of pathofexile.com, the trade site sends no travel pass on any
// listing (PoE 1 and PoE 2 alike), so instant buyout rows lost their door with
// no word why. With the Stash reader on (where the app signs in), they get a
// dim door that opens sign-in; with it off, nothing changes.
import { readFileSync } from 'fs'
import type { Page } from '@playwright/test'
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
const ITEMS: unknown[] = JSON.parse(readFileSync(new URL('../fixtures/trade/listing-tiers.json', import.meta.url), 'utf-8'))

// A worker of its own: main keeps other state between tests (each test ends
// with the reader off, but not every reader setting reset).
test.use({ ownApp: true })

// r0..r2 instant buyouts with no pass (signed out), r3 a stash listing.
async function fakeTrade (page: Page) {
  await page.route('**/api/trade/search/**', route => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({ id: 'q', total: 4, result: ['r0', 'r1', 'r2', 'r3'] })
  }))
  await page.route('**/api/trade/fetch/**', (route) => {
    const ids = decodeURIComponent(new URL(route.request().url()).pathname.split('/').pop()!).split(',')
    return route.fulfill({
      contentType: 'application/json',
      headers: LIMITS,
      body: JSON.stringify({
        result: ids.map((id) => {
          const i = Number(id.slice(1))
          return {
            id,
            item: ITEMS[0],
            listing: {
              indexed: new Date().toISOString(),
              ...(i === 3 ? {} : { fee: 1 }),
              price: { amount: 30 + i, currency: 'chaos' },
              account: { name: `solo${i}`, lastCharacterName: `solo${i}c` }
            }
          }
        })
      })
    })
  })
}

// Settings › All modules › Net worth on: the Stash reader, signed out.
async function readerOn (overlay: Overlay) {
  await overlay.widget('menu').locator('.fa-cog').click()
  const settings = overlay.widget('settings')
  await settings.getByText('All modules', { exact: true }).first().click()
  const sw = settings.getByRole('switch', { name: 'Net worth' })
  if (await sw.getAttribute('aria-checked') !== 'true') {
    await sw.click()
    await settings.getByRole('button', { name: 'Turn on' }).click()
  }
  await expect(sw).toHaveAttribute('aria-checked', 'true')
  await settings.getByTitle('Close').first().click()
  // Back to playing, where the price check key works.
  overlay.app.focusGame(true)
  await overlay.page.waitForTimeout(300)
}

const signInAsks = (overlay: Overlay) =>
  overlay.app.received.filter(e => e.name === 'CLIENT->MAIN::woke-request' && e.payload?.op === 'stash-sign-in').length

// The reader is off at the start of every test (the harness turns it off after each).
test('PoE 1: reader off, signed out: no door at all, as before', async ({ overlay }) => {
  await fakeTrade(overlay.page)
  await overlay.boot()
  const panel = overlay.widget('price-check')
  await overlay.copyItem('items/rare-body-armour-es.txt')
  await panel.getByRole('button', { name: 'Search', exact: true }).click()
  await expect(panel.locator('.w-pc-table tbody tr:not(.w-pc-yours)')).toHaveCount(4)
  await expect(panel.locator('.w-pc-travel')).toHaveCount(0)
})

test('PoE 1: reader on, signed out: merchant rows get a sign-in door', async ({ overlay, fakeApp }) => {
  fakeApp.site.reply = (url) => new URL(url).pathname === '/my-account' ? { status: 401, body: '' } : null
  await fakeTrade(overlay.page)
  await overlay.boot({ overlayActive: true })
  await readerOn(overlay)
  const panel = overlay.widget('price-check')
  const rows = panel.locator('.w-pc-table tbody tr:not(.w-pc-yours)')
  await overlay.copyItem('items/rare-body-armour-es.txt')
  await panel.getByRole('button', { name: 'Search', exact: true }).click()
  await expect(rows).toHaveCount(4)
  const doors = panel.locator('[data-travel-sign-in]')
  await expect(doors).toHaveCount(3)
  const stashRow = rows.filter({ has: overlay.page.locator('img[src="/images/stash.png"]') })
  await expect(stashRow.locator('.w-pc-travel')).toHaveCount(0)
  await expect(doors.first()).toHaveAttribute('title', /sign-in/)
  // Hovering the row reads "Sign in"; a click asks the app whether it is
  // signed in, then opens sign-in.
  const first = rows.filter({ has: overlay.page.locator('[data-travel-sign-in]') }).first()
  await first.locator('.w-pc-price').hover()
  await expect(first.locator('.w-pc-travel-label')).toHaveText('Sign in')
  await overlay.snap('price check sign-in door')
  const before = signInAsks(overlay)
  await first.locator('.w-pc-travel-label').click()
  await expect.poll(() => signInAsks(overlay)).toBe(before + 1)
  expect(overlay.errors).toEqual([])
})

test('PoE 2: signed out, merchant rows get the sign-in door', async ({ overlay, fakeApp }) => {
  fakeApp.site.reply = (url) => new URL(url).pathname === '/my-account' ? { status: 401, body: '' } : null
  await routePoe2(overlay, {
    listings: [
      { amount: 3, currency: 'exalted', seller: 'A', fee: 1, pass: false },
      { amount: 4, currency: 'exalted', seller: 'B', fee: 1, pass: false },
      { amount: 5, currency: 'exalted', seller: 'C' }
    ]
  })
  await overlay.boot({ game: 'poe2', overlayActive: true, patch: poe2League })
  await readerOn(overlay)
  await overlay.copyItem(poe2Item('RareRingResLife'))
  const panel = overlay.widget('price-check')
  const button = panel.getByRole('button', { name: 'Search', exact: true })
  await expect(panel.locator('[data-pc-mod]').first()).toBeVisible({ timeout: 20_000 })
  if (await button.isVisible()) await button.click()
  await expect(panel.locator('[data-travel-sign-in]')).toHaveCount(2, { timeout: 20_000 })
  await overlay.snap('price check sign-in door poe2')
  expect(overlay.errors).toEqual([])
})

test('PoE 2: signed in (a pass on the rows), no sign-in door', async ({ overlay }) => {
  await routePoe2(overlay, {
    listings: [
      { amount: 3, currency: 'exalted', seller: 'A', fee: 1 },
      { amount: 4, currency: 'exalted', seller: 'B', fee: 1, pass: false }
    ]
  })
  await overlay.boot({ game: 'poe2', overlayActive: true, patch: poe2League })
  await readerOn(overlay)
  await overlay.copyItem(poe2Item('RareRingResLife'))
  const panel = overlay.widget('price-check')
  const button = panel.getByRole('button', { name: 'Search', exact: true })
  await expect(panel.locator('[data-pc-mod]').first()).toBeVisible({ timeout: 20_000 })
  if (await button.isVisible()) await button.click()
  await expect(panel.locator('.w-pc-travel:not([data-travel-sign-in])')).toHaveCount(1, { timeout: 20_000 })
  await expect(panel.locator('[data-travel-sign-in]')).toHaveCount(0)
  expect(overlay.errors).toEqual([])
})
