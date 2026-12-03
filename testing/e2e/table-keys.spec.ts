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

  // Nothing clicked yet: the keys aren't the table's.
  await page.keyboard.press('/')
  await expect(panel.getByRole('searchbox')).not.toBeFocused()
  // A click in the table (here its hint line) gives it the keys.
  await hint.click()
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
  // A click on a row: the arrows go on from it.
  await rows.nth(3).click()
  await page.keyboard.press('ArrowDown')
  await expect(rows.nth(4)).toHaveAttribute('data-table-sel', '')
  await expect(rows.nth(4)).toBeFocused()
  await page.keyboard.press('ArrowUp')
  await page.keyboard.press('ArrowUp')
  await page.keyboard.press('ArrowUp')
  await page.keyboard.press('ArrowUp')
  await overlay.snap('row picked')
  // Enter: the row's menu (its right-click), as a click on it would open.
  await page.keyboard.press('Enter')
  const menu = page.getByRole('menu')
  await expect(menu.getByRole('menuitem', { name: 'Open on poe.ninja' })).toBeVisible()
  // A click outside closes it (on the menu's backdrop); one in the table
  // gives it the keys again.
  await page.mouse.click(1800, 1000)
  await expect(menu).toHaveCount(0)
  await hint.click()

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

  // A click anywhere else (here the window's title bar, which takes no focus,
  // so the row keeps it; the same as another window's blank space): the keys
  // aren't the table's any more, so ↓, / and Shift + ← leave it alone.
  await panel.locator('[data-widget-drag]').first().click({ position: { x: 40, y: 10 } })
  await page.keyboard.press('ArrowDown')
  await page.keyboard.press('Shift+ArrowLeft')
  await page.keyboard.press('/')
  await expect(rows.nth(1)).not.toHaveAttribute('data-table-sel', '')
  await expect(trendHead).toHaveText('Last 7 days')
  expect(await page.evaluate(() => document.activeElement?.tagName)).not.toBe('INPUT')

  // The Map tab (tiles, not a table) has no table keys; back on Prices they work.
  await panel.getByRole('tab', { name: 'Map' }).click()
  await expect(panel.locator('[data-table-keys]')).toHaveCount(0)
  await page.keyboard.press('ArrowDown')
  await page.keyboard.press('Shift+ArrowLeft')
  await page.keyboard.press('/')
  await panel.getByRole('tab', { name: 'Prices' }).click()
  await expect(trendHead).toHaveText('Last 7 days')
  await hint.click()
  await page.keyboard.press('ArrowDown')
  await expect(panel.locator('.w-row:not(.w-row--head)').first()).toHaveAttribute('data-table-sel', '')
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

// Big prices read "90,000", like the rest of the app, not "90000" (Guy, Dec 3).
async function noBareThousands (overlay: Overlay, row: string) {
  const panel = overlay.widget('woke-market-tracker')
  await expect(panel.locator('.w-row', { hasText: row }).first()).toBeVisible({ timeout: 20_000 })
  // Each number on its own (a row's cells run together in its textContent; a
  // patch note's year is no price).
  const bare = await panel.locator('.w-row:not(.w-row--head)').evaluateAll((rows) => {
    const out: string[] = []
    for (const r of rows) {
      const walk = document.createTreeWalker(r, NodeFilter.SHOW_TEXT)
      for (let n = walk.nextNode(); n; n = walk.nextNode()) if (/^\s*-?\d{4,}(\.\d+)?\s*$/.test(n.textContent ?? '')) out.push(n.textContent!)
    }
    return out
  })
  expect(bare).toEqual([])
  expect(await panel.locator('.w-row:not(.w-row--head)').count()).toBeGreaterThan(5)
}

test('PoE 1 Market prices: a Mirror reads 90,000 with a separator', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot({ overlayActive: true, widgets: [MARKET] })
  const panel = overlay.widget('woke-market-tracker')
  await expect(panel.locator('.w-row', { hasText: 'Divine Orb' }).first()).toBeVisible({ timeout: 20_000 })
  await panel.getByRole('searchbox').fill('mirror of')
  const mirror = panel.locator('.w-row', { hasText: 'Mirror of Kalandra' }).first()
  await expect(mirror).toContainText('90,000')
  await overlay.snap('market mirror with separator')
  await panel.getByRole('searchbox').fill('')
  await noBareThousands(overlay, 'Divine Orb')
})

test('PoE 2 Market prices: no bare 4-digit prices either', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', overlayActive: true, patch: poe2League, widgets: [MARKET] })
  await noBareThousands(overlay, 'Divine Orb')
  await overlay.snap('poe2 market prices separators')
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
  // The last click was in the table, so its keys would work; then the window
  // goes away by a click event with no pointer press (one in the title bar
  // would move the keys off the table anyway).
  const hint = panel.locator('[data-table-keys-hint]')
  await hint.click()
  await panel.getByRole('button', { name: 'Minimize' }).dispatchEvent('click')
  await expect(panel.getByRole('searchbox')).toBeHidden()
  await untouched()
  await panel.getByRole('button', { name: 'Restore' }).dispatchEvent('click')
  await hint.click()
  await panel.getByRole('button', { name: /^(hide|close)$/i }).dispatchEvent('click')
  await expect(panel.getByRole('searchbox')).toBeHidden()
  await expect(panel.locator('[data-table-keys]')).toHaveCount(1)
  await untouched()
  expect(overlay.errors).toEqual([])
})
