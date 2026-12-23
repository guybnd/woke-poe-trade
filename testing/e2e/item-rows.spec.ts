// Item rows in lists: what hover, right-click and left-click do on an item in
// each list. One shared row gives every list the tooltip and the item menu;
// the left-click stays each list's own.
import { test, expect, tempDir } from './harness'
import { lootFilter, openLootRow } from './loot-filter-kit'
import type { Locator, Page } from '@playwright/test'

const tooltip = (page: Page) => page.getByRole('tooltip')
const strip = (page: Page) => page.getByRole('menu')

async function hoverShowsTip (page: Page, row: Locator, name: string | RegExp) {
  await row.hover()
  await expect(tooltip(page)).toBeVisible()
  await expect(tooltip(page)).toContainText(name)
  await page.mouse.move(2, 2)
  await expect(tooltip(page)).toBeHidden()
}

async function rightClickGivesStrip (page: Page, row: Locator, name: string | RegExp) {
  await row.click({ button: 'right' })
  const menu = strip(page)
  await expect(menu).toBeVisible()
  await expect(menu).toContainText(name)
  await expect(menu.getByRole('menuitem', { name: 'Price check' })).toBeVisible()
  // The item's own menu: the window around it doesn't add its entries.
  await expect(menu.getByRole('menuitem', { name: /window/ })).toHaveCount(0)
  await page.keyboard.press('Escape')
  await expect(menu).toBeHidden()
}

test('Search: a base\'s uniques show their tooltip and menu, a click opens the unique', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot({ widgets: [{ wmType: 'woke-market-tracker', wmTitle: 'Market', anchor: { pos: 'tl', x: 40, y: 30 } }] })
  await overlay.showScreen('screens/map-real-01.png')
  await overlay.pressHotkey('Ctrl + Space')
  const page = overlay.page
  const panel = overlay.widget('woke-search')
  const box = panel.getByRole('textbox', { name: 'Search', exact: true })
  await expect(async () => {
    await box.fill('headhunter')
    await expect(panel.getByRole('button', { name: /Headhunter/ }).first()).toBeVisible({ timeout: 500 })
  }).toPass({ timeout: 20_000 })

  await box.fill('shagreen boots')
  await panel.getByRole('button', { name: /^Shagreen Boots/ }).first().click()
  await expect(panel.getByText('Uniques on this base')).toBeVisible()
  const row = panel.getByRole('button', { name: /Temptation Step.*40/ }).last()
  await expect(panel.getByTestId('unique-on-base').filter({ hasText: 'Temptation Step' })).toHaveCount(1)
  await hoverShowsTip(page, row, 'Temptation Step')
  await rightClickGivesStrip(page, row, 'Temptation Step')
  await row.click()
  // The tucked rows under the base say it too: the detail pane's is last.
  await expect(panel.getByText('Unique Armour').last()).toBeVisible()
})

test('Loot row: the uniques a base can drop as', async ({ overlay, fakeApp }) => {
  const folder = tempDir('woke-filters-')
  await overlay.boot({ widgets: [{ ...lootFilter(folder, 3), presets: { currency: { on: true } }, safetyNet: { on: false, minChaos: 20 } }] })
  const page = overlay.page
  const card = await openLootRow(overlay, fakeApp, 'items/unique-three-step-assault.txt')
  const list = card.locator('[data-currency-card-uniques]')
  await expect(list).toContainText('Can be')
  // Tooltip and item menu on every row, as in Search's list.
  const row = list.getByText('Temptation Step', { exact: true })
  await expect(row).toBeVisible()
  await hoverShowsTip(page, row, 'Temptation Step')
  await rightClickGivesStrip(page, row, 'Temptation Step')
  await overlay.snap('loot row can drop as')
})

test('price check side window: a row shows its tooltip and menu, a click price checks it', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/essence-deafening-misery.txt')
  const page = overlay.page
  // poe.ninja prices it, so the instant card shows, with the related items under it (WOKEPOET-480).
  await expect(page.getByTestId('instant-ninja-card').locator('.w-pc-side')).toBeVisible({ timeout: 20_000 })
  const side = page.locator('.w-pc-side')
  await expect(side).toBeVisible({ timeout: 20_000 })
  // Groups that don't fit above the screen's bottom start folded: open this one.
  const head = side.locator('[data-related-head]', { hasText: 'Related to' })
  if (await head.getAttribute('aria-expanded') !== 'true') await head.click()
  const row = side.getByText(/^Shrieking Essence of Misery$/).first()
  await expect(row).toBeVisible()
  await hoverShowsTip(page, row, 'Shrieking Essence of Misery')
  await rightClickGivesStrip(page, row, 'Shrieking Essence of Misery')
  await row.click()
  await expect(page.getByText('Shrieking Essence of Misery').first()).toBeVisible()
  await expect(side.getByText(/^Deafening Essence of Misery$/)).toBeVisible()
})
