// When the price check can't build an item's rows, it shows the error box with
// the item's text, never the previous item's rows (Guy, 2026-12-19: The Taming
// in PoE 2 kept The Searing Touch's name and mods; that cause was fixed in PR
// 1716, this guards the whole kind). CheckedItem reads a test flag that makes
// the row build throw.
import type { Page } from '@playwright/test'
import { test, expect } from './harness'

test.describe.configure({ mode: 'parallel' })

const BREAK = 'woke-test-break-rows'

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
async function fakeTrade2 (page: Page) {
  await page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  await page.route('**/api/trade2/search/**', route => route.fulfill({
    contentType: 'application/json', headers: LIMITS, body: JSON.stringify({ id: 'q', total: 0, result: [] })
  }))
}

test('PoE 1: rows that fail show the error box, not the previous item', async ({ overlay }) => {
  await overlay.boot()
  const panel = overlay.widget('price-check')
  await overlay.copyItem('items/unique-dawnbreaker.txt')
  await expect(panel.getByText('Dawnbreaker').first()).toBeVisible()
  await overlay.page.evaluate((k) => localStorage.setItem(k, '1'), BREAK)
  try {
    await overlay.copyItem('items/unique-bubonic-trail.txt')
    await expect(panel).toContainText('An error occurred while parsing the item')
    // The item's own text is shown under the box; the previous item's rows are gone.
    await expect(panel.locator('pre')).toContainText('Bubonic Trail')
    await expect(panel.getByText('Dawnbreaker')).toHaveCount(0)
    await overlay.snap('rows error box')
    // A second broken item right after the error box: the rows build on a fresh
    // mount, with no rows from before. Still the box, and no page error.
    await overlay.copyItem('items/unique-dawnbreaker.txt')
    await expect(panel.locator('pre')).toContainText('Dawnbreaker')
    await expect(panel).toContainText('An error occurred while parsing the item')
  } finally {
    await overlay.page.evaluate((k) => localStorage.removeItem(k), BREAK)
  }
  // The next item checks as usual.
  await overlay.copyItem('items/unique-dawnbreaker.txt')
  await expect(panel.getByText('Dawnbreaker').first()).toBeVisible()
  await expect(panel).not.toContainText('An error occurred while parsing the item')
})

test('PoE 1: the first check after start failing shows the error box', async ({ overlay }) => {
  await overlay.boot()
  await overlay.page.evaluate((k) => localStorage.setItem(k, '1'), BREAK)
  try {
    await overlay.copyItem('items/unique-bubonic-trail.txt')
    const panel = overlay.widget('price-check')
    await expect(panel).toContainText('An error occurred while parsing the item')
    await expect(panel.locator('pre')).toContainText('Bubonic Trail')
  } finally {
    await overlay.page.evaluate((k) => localStorage.removeItem(k), BREAK)
  }
})

test('PoE 2: rows that fail show the error box, not the previous item', async ({ overlay }) => {
  await fakeTrade2(overlay.page)
  await overlay.boot({ game: 'poe2' })
  const panel = overlay.widget('price-check')
  await overlay.copyItem('poe2/UniqueItem.txt')
  await expect(panel.getByText('The Eternal Spark').first()).toBeVisible()
  await overlay.page.evaluate((k) => localStorage.setItem(k, '1'), BREAK)
  try {
    await overlay.copyItem('poe2/RareRingResLife.txt')
    await expect(panel).toContainText('An error occurred while parsing the item')
    await expect(panel.getByText('The Eternal Spark')).toHaveCount(0)
  } finally {
    await overlay.page.evaluate((k) => localStorage.removeItem(k), BREAK)
  }
})
