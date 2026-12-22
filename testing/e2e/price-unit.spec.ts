// One unit for every price, per game (Guy's picks, 2026-12-19): right-click
// any price for Exalted / Chaos / Divines (PoE 1: Chaos / Divines). The pick
// switches every price and is saved for that game only.
import { test, expect } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

const MARKET = [{ wmType: 'woke-market-tracker', wmWants: 'show', wmFlags: ['uninitialized'], anchor: { pos: 'tl', x: 20, y: 12 } }]

async function currencyRow (overlay: Parameters<Parameters<typeof test>[1]>[0]['overlay'], name: string) {
  const panel = overlay.widget('woke-market-tracker')
  const side = panel.getByRole('navigation', { name: 'Categories' })
  await expect(side.getByRole('button', { name: /^Currency\s*\d+$/ })).toBeVisible({ timeout: 20_000 })
  await side.getByRole('button', { name: /^Currency/ }).click()
  // The row named exactly so: "Perfect Chaos Orb" is worth divines and reads in them.
  return panel.locator('.w-row').filter({ has: overlay.page.getByText(name, { exact: true }) }).first()
}

test('PoE 1: right-click a price, pick Divines, every price reads in divines', async ({ overlay, fakeApp }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot({ overlayActive: true, widgets: MARKET })
  const row = await currencyRow(overlay, 'Exalted Orb')
  const price = row.locator('[data-price]').first()
  await expect(price.locator('img')).toHaveAttribute('alt', 'c')
  await price.click({ button: 'right' })
  const menu = overlay.page.getByRole('menu')
  // The row's own menu, with the unit switch under it.
  await expect(menu.getByRole('menuitem', { name: 'Open on poe.ninja' })).toBeVisible()
  const sw = menu.locator('[data-menu-switch]')
  await expect(sw.getByRole('menuitemradio')).toHaveText(['Chaos', 'Divines'])
  await expect(sw.getByRole('menuitemradio', { name: 'Chaos' })).toHaveAttribute('aria-checked', 'true')
  await overlay.snap('poe1 price menu')
  await sw.getByRole('menuitemradio', { name: 'Divines' }).click()
  await expect(sw.getByRole('menuitemradio', { name: 'Divines' })).toHaveAttribute('aria-checked', 'true')
  await overlay.page.mouse.click(1800, 1000)
  await expect(price.locator('img')).toHaveAttribute('alt', 'div')
  await expect(price).toContainText(/^0\.\d+/)
  await overlay.snap('poe1 in divines')
  // Saved for PoE 1 only.
  await expect.poll(() => fakeApp.readConfig()?.woke?.priceUnit).toEqual({ poe1: 'div' })
  expect(overlay.errors).toEqual([])
})

test('PoE 2: right-click a price, pick Divines, then Chaos', async ({ overlay, fakeApp }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', overlayActive: true, patch: poe2League, widgets: MARKET })
  const row = await currencyRow(overlay, 'Chaos Orb')
  const price = row.locator('[data-price]').first()
  await expect(price.locator('img')).toHaveAttribute('alt', 'ex')
  await price.click({ button: 'right' })
  const sw = overlay.page.getByRole('menu').locator('[data-menu-switch]')
  await expect(sw.getByRole('menuitemradio')).toHaveText(['Exalted', 'Chaos', 'Divines'])
  await expect(sw.getByRole('menuitemradio', { name: 'Exalted' })).toHaveAttribute('aria-checked', 'true')
  await overlay.snap('poe2 price menu')
  await sw.getByRole('menuitemradio', { name: 'Divines' }).click()
  await overlay.page.mouse.click(1800, 1000)
  await expect(price.locator('img')).toHaveAttribute('alt', 'div')
  await overlay.snap('poe2 in divines')
  await price.click({ button: 'right' })
  await overlay.page.getByRole('menu').locator('[data-menu-switch]').getByRole('menuitemradio', { name: 'Chaos' }).click()
  await overlay.page.mouse.click(1800, 1000)
  // A Chaos Orb in chaos is 1.
  await expect(price.locator('img')).toHaveAttribute('alt', 'c')
  await expect.poll(() => fakeApp.readConfig()?.woke?.priceUnit).toEqual({ poe2: 'chaos' })
  expect(overlay.errors).toEqual([])
})
