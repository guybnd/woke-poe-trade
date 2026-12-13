// Pointing at a listing's Listed time names its seller on each of their rows,
// over the time, so no column moves (Guy's pick B).
import { readFileSync } from 'fs'
import type { Locator, Page } from '@playwright/test'
import { test, expect } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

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
  // The name sits beside the time: nothing in the row moves.
  expect(await priceX()).toBe(before)
  // The item tooltip steps aside while the seller is shown.
  await expect(overlay.page.getByRole('tooltip')).toBeHidden()
  await overlay.snap('seller hover')

  // It holds while the pointer rests: the faded time still takes the pointer.
  await overlay.page.waitForTimeout(400)
  await expect(lit).toHaveCount(2)

  // Off the time, onto the price: the row hover keeps the seller lit and named,
  // and the item tooltip returns.
  await rows.nth(0).locator('td').first().hover()
  await expect(lit).toHaveCount(2)
  await expect(lit.locator('.w-pc-seller-over')).toHaveText(['Dust_Kicker', 'Dust_Kicker'])
  await expect(overlay.page.getByRole('tooltip')).toBeVisible()
  // Off the table: nothing lit.
  await panel.locator('.w-pc-foot').hover()
  await expect(lit).toHaveCount(0)
})

// A seller with several rows shows it without any pointing: a colour edge and
// their row count by the time. Pointing anywhere on one of their rows lights them
// all and names them beside the time, which stays readable.
async function checkRepeatSeller (rows: Locator, repeat: number[], single: number, name: string) {
  for (const i of repeat) {
    await expect(rows.nth(i).locator('td.w-pc-seller-mark')).toHaveCount(1)
    await expect(rows.nth(i).locator('[data-seller-rows]')).toHaveText(`×${repeat.length}`)
  }
  await expect(rows.nth(single).locator('td.w-pc-seller-mark')).toHaveCount(0)
  await expect(rows.nth(single).locator('[data-seller-rows]')).toHaveCount(0)

  await rows.nth(repeat[0]).locator('td').first().hover()
  for (const i of repeat) await expect(rows.nth(i)).toHaveClass(/w-pc-same-seller/)
  await expect(rows.nth(single)).not.toHaveClass(/w-pc-same-seller/)
  // Named beside the time on each of their rows; the time stays visible.
  for (const i of repeat) {
    await expect(rows.nth(i).locator('.w-pc-seller-over')).toHaveText(name)
    await expect(rows.nth(i).locator('.w-pc-age-inner > span:last-child')).toBeVisible()
    const nameBox = (await rows.nth(i).locator('.w-pc-seller-over').boundingBox())!
    const timeBox = (await rows.nth(i).locator('.w-pc-age-inner > span:last-child').boundingBox())!
    expect(nameBox.x + nameBox.width).toBeLessThanOrEqual(timeBox.x)
  }

  // A one-listing seller's row lights nothing.
  await rows.nth(single).locator('td').first().hover()
  await expect(rows.locator('.w-pc-seller-over')).toHaveCount(0)
  for (const i of repeat) await expect(rows.nth(i)).not.toHaveClass(/w-pc-same-seller/)
}

test('a seller with several listings is marked, and pointing at any of their rows lights the rest', async ({ overlay }) => {
  await fakeTrade(overlay.page)
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-es.txt')
  const panel = overlay.widget('price-check')
  await panel.getByRole('button', { name: 'Search', exact: true }).click()
  await expect(panel.locator('.w-pc-foot')).toBeVisible()
  const rows = panel.locator('.w-pc-table tbody tr:has([data-seller-hover])')
  await expect(rows).toHaveCount(3)
  await checkRepeatSeller(rows, [0, 2], 1, 'Dust_Kicker')
  await rows.nth(0).locator('td').first().hover()
  await overlay.snap('seller row hover')
})

test('PoE 2: a repeat seller is marked and lit from any of their rows', async ({ overlay }) => {
  await routePoe2(overlay, {
    listings: [
      { amount: 3, currency: 'exalted', seller: 'Vaalborn', fee: 1 },
      { amount: 4, currency: 'exalted', seller: 'Solo', fee: 1 },
      { amount: 5, currency: 'exalted', seller: 'Vaalborn', fee: 1 },
      { amount: 6, currency: 'exalted', seller: 'Vaalborn', fee: 1 }
    ]
  })
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('RareRingResLife'))
  const panel = overlay.widget('price-check')
  const button = panel.getByRole('button', { name: 'Search', exact: true })
  await expect(panel.locator('[data-pc-mod]').first()).toBeVisible({ timeout: 20_000 })
  if (await button.isVisible()) await button.click()
  const rows = panel.locator('.w-pc-table tbody tr:has([data-seller-hover])')
  await expect(rows).toHaveCount(4, { timeout: 20_000 })
  await checkRepeatSeller(rows, [0, 2, 3], 1, 'Vaalborn')
  await rows.nth(0).locator('td').first().hover()
  await overlay.snap('seller row hover poe2')
})
