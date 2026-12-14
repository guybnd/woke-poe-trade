// Listings in divines with no divine rate (a friend's PoE 2 sceptre, 14 Dec):
// every row was greyed out under "4 listings in divines left out: there's no
// divine rate for this league", though all four asked in divines and nothing
// needed converting. Now: the rate also comes from any poe.ninja reply's own
// rates when the Currency one fails, and listings that all ask in one currency
// show as they are. Both games.
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { routePoe2, poe2Item } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
const DIVINES = [10, 15, 20, 800].map(amount => ({ amount, currency: 'divine' }))

async function poe2 (overlay: Overlay, ninja: 'no-currency' | 'down') {
  await routePoe2(overlay, { listings: DIVINES })
  // Registered last, so these answer first.
  await overlay.page.route('**/poe.ninja/poe2/api/economy/exchange/current/overview*', (route) => {
    const type = new URL(route.request().url()).searchParams.get('type')
    return ninja === 'down' || type === 'Currency' ? route.fulfill({ status: 503, body: 'nope' }) : route.fallback()
  })
  if (ninja === 'down') await overlay.page.route('**/poe.ninja/poe2/api/economy/stash/current/item/overview*', route => route.fulfill({ status: 503, body: 'nope' }))
  await overlay.boot({
    game: 'poe2',
    // Standard: a new league's first week has day-one stand-ins with a divine of their own.
    patch: (config: any) => { config.woke = { ...(config.woke ?? {}), poe2: { ...(config.woke?.poe2 ?? {}), leagueId: 'Standard' } } } // eslint-disable-line @typescript-eslint/no-explicit-any
  })
  await overlay.copyItem(poe2Item('StoneOfLazhwar'))
  return overlay.widget('price-check')
}

const rows = (overlay: Overlay) => overlay.widget('price-check').locator('.w-pc-table tbody tr:not(.w-pc-yours)')

test('PoE 2: poe.ninja\'s Currency reply fails, the divine rate comes from the others', async ({ overlay }) => {
  const panel = await poe2(overlay, 'no-currency')
  await expect(rows(overlay)).toHaveCount(4, { timeout: 15_000 })
  // The title bar's divine rate is there: 1 div = 404 ex (Runes.json's rates).
  await expect(panel.locator('[data-testid="price-window-div-rate"]')).toContainText('1 div')
  await expect(panel.getByText(/no divine rate/)).toHaveCount(0)
  await overlay.snap('poe2 divine rate from other replies')
  if (process.env.WOKE_PANEL_SHOT) await panel.screenshot({ path: process.env.WOKE_PANEL_SHOT.replace('.png', '-poe2-rate.png') })
})

test('PoE 2: poe.ninja down, every listing in divines shows as it is', async ({ overlay }) => {
  const panel = await poe2(overlay, 'down')
  await expect(rows(overlay)).toHaveCount(4, { timeout: 15_000 })
  await expect(panel.locator('.w-pc-table tbody tr.w-pc-ignored')).toHaveCount(0)
  await expect(panel.getByText(/left out/)).toHaveCount(0)
  await expect(panel.getByText(/No price estimate yet/)).toBeVisible()
  await overlay.snap('poe2 one currency no rate')
  if (process.env.WOKE_PANEL_SHOT) await panel.screenshot({ path: process.env.WOKE_PANEL_SHOT.replace('.png', '-poe2-down.png') })
})

test('PoE 1: poe.ninja down, every listing in divines shows as it is', async ({ overlay }) => {
  await overlay.page.route('**/poe.ninja/poe1/api/economy/current/dense/overviews*', route => route.fulfill({ status: 503, body: 'nope' }))
  await overlay.page.route('**/api/trade/search/**', route => route.fulfill({
    contentType: 'application/json', headers: LIMITS, body: JSON.stringify({ id: 'q', total: 4, result: ['r0', 'r1', 'r2', 'r3'] })
  }))
  await overlay.page.route('**/api/trade/fetch/**', (route) => {
    const ids = decodeURIComponent(new URL(route.request().url()).pathname.split('/').pop()!).split(',')
    return route.fulfill({
      contentType: 'application/json',
      headers: LIMITS,
      body: JSON.stringify({
        result: ids.map(id => {
          const i = Number(id.slice(1))
          return {
            id,
            item: { ilvl: 84, corrupted: true, verified: true },
            listing: {
              indexed: new Date(Date.now() - i * 3600_000).toISOString(),
              price: { type: '~price', amount: DIVINES[i].amount, currency: 'divine' },
              account: { name: `seller${i}`, lastCharacterName: `Seller${i}c`, online: { league: 'Testleague' } }
            }
          }
        })
      })
    })
  })
  await overlay.boot()
  await overlay.copyItem('items/unique-belt-twice-corrupted.txt')
  const panel = overlay.widget('price-check')
  await expect(rows(overlay)).toHaveCount(4, { timeout: 15_000 })
  await expect(panel.locator('.w-pc-table tbody tr.w-pc-ignored')).toHaveCount(0)
  await expect(panel.getByText(/left out/)).toHaveCount(0)
  await expect(panel.getByText(/No price estimate yet/)).toBeVisible()
  await overlay.snap('poe1 one currency no rate')
  if (process.env.WOKE_PANEL_SHOT) await panel.screenshot({ path: process.env.WOKE_PANEL_SHOT.replace('.png', '-poe1-down.png') })
})
