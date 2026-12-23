// Quick theme switches: the rail's layout popup and the price check's palette button.
import { test, expect } from './harness'

const theme = (page: import('@playwright/test').Page) =>
  page.evaluate(() => document.documentElement.dataset.wokeTheme)

test('the rail layout popup switches the theme', async ({ overlay }) => {
  const { page } = overlay
  await overlay.boot({ overlayActive: true })
  const rail = overlay.widget('menu').locator('.w-surface').first()
  await rail.hover()
  await overlay.widget('menu').getByRole('button', { name: 'Toolbar layout and size', exact: true }).click()
  const row = page.locator('[data-rail-theme]')
  // One shared list: the game look with PoE 1's or PoE 2's art first, then the themes.
  await expect(row.getByRole('button')).toHaveText(['PoE 1', 'PoE 2', 'Hybrid', 'Native', 'Modern', 'Classic'])
  expect(await theme(page)).toBe('hybrid')
  await row.getByRole('button', { name: 'Modern', exact: true }).click()
  expect(await theme(page)).toBe('modern')
  expect(await page.evaluate(() => localStorage.getItem('woke.theme'))).toBe('modern')
  await expect(row.getByRole('button', { name: 'Modern', exact: true })).toHaveAttribute('aria-pressed', 'true')
})

test('the price check palette switches the look, and closes with the window', async ({ overlay }) => {
  const { page } = overlay
  await page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-es.txt')
  const win = page.locator('#price-window')
  await expect(win).toContainText('Energy Shield')

  const palette = win.getByRole('button', { name: 'Look and size' })
  const pop = win.getByRole('dialog', { name: 'Look and size' })
  // Esc closes the menu, not the window.
  await palette.click()
  await expect(pop).toBeVisible()
  await page.keyboard.press('Escape')
  await expect(pop).toHaveCount(0)
  await expect(win).toBeVisible()

  await palette.click()
  await expect(pop).toBeVisible()
  // PoE 1's art is the default look.
  await expect(pop.getByRole('button', { name: 'PoE 1' })).toHaveAttribute('aria-pressed', 'true')
  await overlay.snap('price check style menu')

  await pop.getByRole('button', { name: 'PoE-native' }).click()
  expect(await theme(page)).toBe('native')
  // The menu stays open.
  await expect(pop).toBeVisible()

  // A click outside closes it, and the window stays put.
  const before = await win.boundingBox()
  await page.mouse.click(2500, 1400)
  await expect(pop).toHaveCount(0)
  expect(await win.boundingBox()).toEqual(before)

  // A menu left open when the window hid is gone.
  await palette.click()
  await expect(pop).toBeVisible()
  overlay.app.sendToOverlay({ name: 'MAIN->OVERLAY::hide-exclusive-widget', payload: undefined })
  await expect(win).toBeHidden()
  await overlay.copyItem('items/rare-body-armour-es.txt')
  await expect(win).toContainText('Energy Shield')
  await expect(pop).toHaveCount(0)
})
