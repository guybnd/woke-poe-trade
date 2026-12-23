// PoE 1 exchange items the trade site no longer lists (3.30's old scarabs and
// fragments, items.ndjson tradeRetired): the price check says "Retired item"
// and sends nothing to the trade site (Guy's pick B, 2026-12-20). A current
// currency searches as before, and PoE 2 never shows the note.
import { test, expect } from './harness'
import { routePoe2 } from './poe2-world'

async function countTrade (overlay: { page: import('@playwright/test').Page }) {
  const calls: string[] = []
  await overlay.page.route(/\/api\/trade2?\/(exchange|search|fetch)\//, (route) => {
    calls.push(route.request().url())
    return route.fulfill({ status: 500, json: {} })
  })
  return calls
}

test('PoE 1: an old scarab reads Retired item and never searches', async ({ overlay }) => {
  const calls = await countTrade(overlay)
  await overlay.boot()
  await overlay.copyItem('items/scarab-ambush-containment-329.txt')
  const panel = overlay.widget('price-check')
  const note = panel.locator('[data-retired-item]')
  await expect(note).toBeVisible()
  await expect(note).toContainText('Retired item')
  await expect(note).toContainText('no longer lists it')
  // Sold on the exchange: no mods box, nor a mod to add.
  await expect(panel.locator('[data-tour="mods"]')).toHaveCount(0)
  await expect(panel.getByRole('button', { name: 'No mods' })).toHaveCount(0)
  await expect(panel.getByRole('button', { name: 'Search', exact: true })).toHaveCount(0)
  // Enter doesn't search either.
  await overlay.page.keyboard.press('Enter')
  await overlay.page.waitForTimeout(800)
  expect(calls).toEqual([])
  await overlay.snap('retired scarab')
  expect(overlay.errors).toEqual([])
})

test('PoE 1: a Sacrifice fragment reads Retired item; a Stacked Deck does not', async ({ overlay }) => {
  await countTrade(overlay)
  await overlay.boot()
  const panel = overlay.widget('price-check')
  await overlay.copyItem('items/fragment-sacrifice-at-dawn.txt')
  await expect(panel.locator('[data-retired-item]')).toBeVisible()
  await overlay.copyItem('items/currency-stacked-deck.txt')
  await expect(panel).toContainText('Stacked Deck')
  await expect(panel.locator('[data-retired-item]')).toHaveCount(0)
  expect(overlay.errors).toEqual([])
})

test('PoE 2: a currency never reads Retired item', async ({ overlay }) => {
  await overlay.page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  await countTrade(overlay)
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem('poe2/SanguarThread.txt')
  const panel = overlay.widget('price-check')
  await expect(panel).toContainText('Sanguar Thread')
  await expect(panel.locator('[data-retired-item]')).toHaveCount(0)
  await overlay.snap('poe2 currency, not retired')
  expect(overlay.errors).toEqual([])
})

test('PoE 2: an exchange item with a Normal rarity has no mods box', async ({ overlay }) => {
  await countTrade(overlay)
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2' })
  const panel = overlay.widget('price-check')
  const text = ['Item Class: Pinnacle Keys', 'Rarity: Normal', 'Breachstone', '--------', 'Stack Size: 1/10', ''].join('\n')
  await overlay.copyItem(text)
  // The first press may show the instant card; the second opens the window.
  const card = overlay.page.getByTestId('instant-ninja-card')
  if (await card.isVisible().catch(() => false)) await overlay.copyItem(text)
  await expect(panel).toContainText('Breachstone')
  await expect(panel.locator('[data-tour="mods"]')).toHaveCount(0)
  await expect(panel.getByRole('button', { name: 'No mods' })).toHaveCount(0)
  await overlay.snap('poe2 exchange item without a mods box')
  // A tablet isn't sold there: its box stays.
  await overlay.copyItem('poe2/TabletNormal.txt')
  await expect(panel.locator('[data-tour="mods"]')).toBeVisible()
  expect(overlay.errors).toEqual([])
})
