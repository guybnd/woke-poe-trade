// The same keys in every table (ui/table-keys.ts, WOKEPOET-917): "/" to the
// filter box, ↑ ↓ to move, Enter for the row's action, Shift + ← → for the time
// window. Market's Prices tab, in PoE 1 and in PoE 2.
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

const MARKET = { wmType: 'woke-market-tracker', wmWants: 'show', wmFlags: ['uninitialized'], anchor: { pos: 'tl', x: 20, y: 12 } }

async function pricesKeys (overlay: Overlay, row: string, filter: string) {
  const page = overlay.page
  const panel = overlay.widget('woke-market-tracker')
  await expect(panel.locator('.w-row', { hasText: row }).first()).toBeVisible({ timeout: 20_000 })
  const hint = panel.locator('[data-table-keys-hint]')
  await expect(hint).toHaveText(/search · ↑↓ move · Shift\+←→ time window/)
  await overlay.snap('hint line')

  // Nothing has focus yet: the keys go to the only table on screen.
  await page.keyboard.press('/')
  const box = panel.getByRole('searchbox')
  await expect(box).toBeFocused()
  await page.keyboard.type(filter)
  await expect(panel.locator('.w-row:not(.w-row--head)').first()).toContainText(new RegExp(filter, 'i'))
  // ↓ from the box: the first row; ↓ again: the second.
  await page.keyboard.press('ArrowDown')
  const rows = panel.locator('.w-row:not(.w-row--head)')
  await expect(rows.nth(0)).toHaveAttribute('data-table-sel', '')
  await expect(rows.nth(0)).toBeFocused()
  await page.keyboard.press('ArrowDown')
  await expect(rows.nth(1)).toHaveAttribute('data-table-sel', '')
  await expect(rows.nth(0)).not.toHaveAttribute('data-table-sel', '')
  await page.keyboard.press('ArrowUp')
  await expect(rows.nth(0)).toBeFocused()
  await overlay.snap('row picked')
  // Enter: the row's menu (its right-click), as a click on it would open.
  await page.keyboard.press('Enter')
  const menu = page.getByRole('menu')
  await expect(menu.getByRole('menuitem', { name: 'Open on poe.ninja' })).toBeVisible()
  await page.mouse.click(1800, 1000)
  await expect(menu).toHaveCount(0)

  // Shift + ← →: the time window, one step, no wrap past 7d.
  const trendHead = panel.locator('.w-row--head button').nth(2)
  await expect(trendHead).toHaveText('Last 7 days')
  await page.keyboard.press('Shift+ArrowLeft')
  await expect(trendHead).toHaveText('Last 3 days')
  await page.keyboard.press('Shift+ArrowLeft')
  await expect(trendHead).toHaveText('Last 2 days')
  await page.keyboard.press('Shift+ArrowRight')
  await page.keyboard.press('Shift+ArrowRight')
  await expect(trendHead).toHaveText('Last 7 days')
  await page.keyboard.press('Shift+ArrowRight')
  await expect(trendHead).toHaveText('Last 7 days')

  // In the box the keys type; Esc leaves it and the keys work again.
  await page.keyboard.press('/')
  await expect(box).toBeFocused()
  await page.keyboard.press('Shift+ArrowLeft')
  await expect(trendHead).toHaveText('Last 7 days')
  await page.keyboard.press('Escape')
  await expect(box).not.toBeFocused()
  await expect(box).toHaveValue('')
  await page.keyboard.press('ArrowDown')
  await expect(rows.nth(0)).toHaveAttribute('data-table-sel', '')
  expect(overlay.errors).toEqual([])
}

test('PoE 1 Market prices: /, arrows, Enter and Shift + arrows', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot({ overlayActive: true, widgets: [MARKET] })
  await pricesKeys(overlay, 'Divine Orb', 'orb')
})

test('PoE 2 Market prices: the same keys', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', overlayActive: true, patch: poe2League, widgets: [MARKET] })
  await pricesKeys(overlay, 'Divine Orb', 'orb')
})

test('a minimized or hidden Market window (still mounted) takes no keys', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot({ overlayActive: true, widgets: [MARKET] })
  const page = overlay.page
  const panel = overlay.widget('woke-market-tracker')
  await expect(panel.locator('.w-row', { hasText: 'Divine Orb' }).first()).toBeVisible({ timeout: 20_000 })
  const untouched = async () => {
    await page.keyboard.press('/')
    await page.keyboard.press('ArrowDown')
    await page.keyboard.press('Shift+ArrowLeft')
    // Nothing took focus, nothing got picked, the range stayed at 7d.
    expect(await page.evaluate(() => document.activeElement?.tagName)).not.toBe('INPUT')
    await expect(panel.locator('[data-table-sel]')).toHaveCount(0)
    await expect(panel.locator('[data-time-window] button[aria-pressed="true"]')).toHaveText('7d')
  }
  await panel.getByRole('button', { name: 'Minimize' }).click()
  await expect(panel.getByRole('searchbox')).toBeHidden()
  await untouched()
  await panel.getByRole('button', { name: 'Restore' }).click()
  await panel.getByRole('button', { name: /^(hide|close)$/i }).click()
  await expect(panel.getByRole('searchbox')).toBeHidden()
  await expect(panel.locator('[data-table-keys]')).toHaveCount(1)
  await untouched()
  expect(overlay.errors).toEqual([])
})
