// Market tracker alerts kept in divines (Guy's pick typed A, 2026-12-19): an
// alert saved before in exalts (PoE 2) or chaos (PoE 1) reads the same number
// after, typed in the player's unit, and is kept in divines.
import { test, expect } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

const watch = (name: string, below: number) => [{ type: 'Currency', name, variant: '', below }]
const market = (state: Record<string, unknown>) => [{ wmType: 'woke-market-tracker', wmWants: 'show', wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 20, y: 12 }, view: 'watchlist', period: '24h', minChaos: 5, typeFilter: '', watchlist: [], ...state }]

test('PoE 2: an alert saved at 60 ex still reads 60 ex, and in divines once Divines is picked', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', overlayActive: true, patch: poe2League, widgets: market({ poe2: { watchlist: watch('Chaos Orb', 60), minChaos: 5, typeFilter: '' } }) })
  const panel = overlay.widget('woke-market-tracker')
  const bell = panel.locator('button[title^="Alert at"]')
  await expect(bell).toHaveAttribute('title', 'Alert at ≤ 60 ex', { timeout: 20_000 })
  await bell.click()
  const below = panel.locator('input[type="number"]').nth(1)
  await expect(below).toHaveValue('60')
  await overlay.snap('poe2 alert in exalts')
  // Typed in exalts, kept in divines: 120 ex is twice the divines.
  await below.fill('120')
  await below.blur()
  await expect(bell).toHaveAttribute('title', 'Alert at ≤ 120 ex')
  // Divines picked: the same alert in divines.
  const price = panel.locator('[data-price]').first()
  await price.click({ button: 'right' })
  await overlay.page.getByRole('menu').locator('[data-menu-switch]').getByRole('menuitemradio', { name: 'Divines' }).click()
  await overlay.page.mouse.click(1800, 1000)
  await expect(bell).toHaveAttribute('title', /^Alert at ≤ 0\.\d+ div$/)
  expect(overlay.errors).toEqual([])
})

test('PoE 1: an alert saved at 45c still reads 45c, and in divines once Divines is picked', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot({ overlayActive: true, widgets: market({ watchlist: watch('Orb of Alchemy', 45) }) })
  const panel = overlay.widget('woke-market-tracker')
  const bell = panel.locator('button[title^="Alert at"]')
  await expect(bell).toHaveAttribute('title', 'Alert at ≤ 45c', { timeout: 20_000 })
  await bell.click()
  await expect(panel.locator('input[type="number"]').nth(1)).toHaveValue('45')
  await overlay.snap('poe1 alert in chaos')
  const price = panel.locator('[data-price]').first()
  await price.click({ button: 'right' })
  await overlay.page.getByRole('menu').locator('[data-menu-switch]').getByRole('menuitemradio', { name: 'Divines' }).click()
  await overlay.page.mouse.click(1800, 1000)
  await expect(bell).toHaveAttribute('title', /^Alert at ≤ 0\.\d+ div$/)
  expect(overlay.errors).toEqual([])
})
