// Pointing at a listing's Listed time names its seller on each of their rows,
// over the time, so no column moves (Guy's pick B).
import { readFileSync } from 'fs'
import type { Page } from '@playwright/test'
import { test, expect } from './harness'

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
const ITEMS: unknown[] = JSON.parse(readFileSync(new URL('../fixtures/trade/listing-tiers.json', import.meta.url), 'utf-8'))
// The first and third listings are the same seller's.
const SELLERS = ['Dust_Kicker#4417', 'Mirelle#2203', 'Dust_Kicker#4417']

async function fakeTrade (page: Page) {
  await page.route('**/api/trade/search/**', (route) => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({ id: 'q', total: ITEMS.length, result: ITEMS.map((_, i) => `r${i}`) })
  }))
  await page.route('**/api/trade/fetch/**', (route) => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({
      result: ITEMS.map((item, i) => ({
        id: `r${i}`,
        item,
        listing: {
          indexed: new Date().toISOString(),
          fee: 1,
          price: { amount: 30 + i, currency: 'chaos' },
          account: { name: SELLERS[i % SELLERS.length], lastCharacterName: `char${i}` }
        }
      }))
    })
  }))
}

test('pointing at a Listed time names the seller and lights up their rows', async ({ overlay }) => {
  await fakeTrade(overlay.page)
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-es.txt')
  const panel = overlay.widget('price-check')
  await panel.getByRole('button', { name: 'Search', exact: true }).click()
  await expect(panel.locator('.w-pc-foot')).toBeVisible()

  const rows = panel.locator('.w-pc-table tbody tr:has([data-seller-hover])')
  await expect(rows).toHaveCount(3)
  const priceX = async () => (await rows.nth(0).locator('td').first().boundingBox())!.x
  const before = await priceX()

  await rows.nth(0).locator('[data-seller-hover]').hover()
  const lit = panel.locator('tr.w-pc-same-seller')
  await expect(lit).toHaveCount(2)
  await expect(lit.locator('.w-pc-seller-over')).toHaveText(['Dust_Kicker', 'Dust_Kicker'])
  await expect(rows.nth(1)).not.toHaveClass(/w-pc-same-seller/)
  // The name sits over the time: nothing in the row moves.
  expect(await priceX()).toBe(before)
  // The item tooltip steps aside while the seller is shown.
  await expect(overlay.page.getByRole('tooltip')).toBeHidden()
  await overlay.snap('seller hover')

  // It holds while the pointer rests: the faded time still takes the pointer.
  await overlay.page.waitForTimeout(400)
  await expect(lit).toHaveCount(2)

  // Off the time, onto the price: the names go and the item tooltip returns.
  await rows.nth(0).locator('td').first().hover()
  await expect(lit).toHaveCount(0)
  await expect(overlay.page.getByRole('tooltip')).toBeVisible()
})
