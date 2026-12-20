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
  // The alert column (pick mkt-alerts A): the set line as a chip, in exalts.
  await expect(bell.locator('[data-alert-side="below"]')).toContainText(/≤\s*60/)
  await expect(bell.locator('[data-alert-side="above"]')).toHaveCount(0)
  await bell.click()
  const editor = panel.locator('[data-alert-editor]')
  const below = panel.locator('input[type="number"]').nth(1)
  await expect(below).toHaveValue('60')
  // ≥ and ≤ glyphs; an empty box is off, so no "0 = off" note.
  await expect(editor).toContainText('≥')
  await expect(editor).toContainText('≤')
  await expect(editor).not.toContainText('0 = off')
  await expect(panel.locator('input[type="number"]').nth(0)).toHaveValue('')
  await expect(panel.locator('input[type="number"]').nth(0)).toHaveAttribute('placeholder', 'off')
  await overlay.snap('poe2 alert in exalts')
  // Typed in exalts, kept in divines: 120 ex is twice the divines.
  await below.fill('120')
  await below.blur()
  await expect(bell).toHaveAttribute('title', 'Alert at ≤ 120 ex')
  await expect(bell.locator('[data-alert-side="below"]')).toContainText('120')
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
  // The watched row's alert button (its title changes once the alert is off).
  const bell = panel.locator('[data-alert-chips]').first()
  await expect(bell).toHaveAttribute('title', 'Alert at ≤ 45c', { timeout: 20_000 })
  await expect(bell.locator('[data-alert-side="below"]')).toContainText(/≤\s*45/)
  await bell.click()
  const below = panel.locator('input[type="number"]').nth(1)
  await expect(below).toHaveValue('45')
  await expect(panel.locator('[data-alert-editor]')).not.toContainText('0 = off')
  await overlay.snap('poe1 alert in chaos')
  // An emptied box turns that alert off: the chip goes, a dim bell is left.
  await below.fill('')
  await below.blur()
  await expect(bell).toHaveAttribute('title', 'Set a price alert')
  await expect(bell.locator('[data-alert-side]')).toHaveCount(0)
  await expect(bell.locator('.fa-bell')).toHaveCount(1)
  await below.fill('45')
  await below.blur()
  await expect(bell).toHaveAttribute('title', 'Alert at ≤ 45c')
  const price = panel.locator('[data-price]').first()
  await price.click({ button: 'right' })
  await overlay.page.getByRole('menu').locator('[data-menu-switch]').getByRole('menuitemradio', { name: 'Divines' }).click()
  await overlay.page.mouse.click(1800, 1000)
  await expect(bell).toHaveAttribute('title', /^Alert at ≤ 0\.\d+ div$/)
  expect(overlay.errors).toEqual([])
})
