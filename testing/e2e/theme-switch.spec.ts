// Quick theme switches: the rail's layout popup and the price check's palette button.
import { test, expect } from './harness'
import { poe2League } from './poe2-world'

const theme = (page: import('@playwright/test').Page) =>
  page.evaluate(() => document.documentElement.dataset.wokeArt)

test('the rail layout popup switches the theme', async ({ overlay }) => {
  const { page } = overlay
  await overlay.boot({ overlayActive: true })
  const rail = overlay.widget('menu').locator('.w-surface').first()
  await rail.hover()
  await overlay.widget('menu').getByRole('button', { name: 'Toolbar layout and size', exact: true }).click()
  const row = page.locator('[data-rail-theme]')
  await expect(row.getByRole('button')).toHaveText(['PoE 1', 'PoE 2'])
  expect(await theme(page)).toBe('poe1')
  await row.getByRole('button', { name: 'PoE 2', exact: true }).click()
  expect(await theme(page)).toBe('poe2')
  expect(await page.evaluate(() => localStorage.getItem('woke.uiArt'))).toBe('poe2')
  await expect(row.getByRole('button', { name: 'PoE 2', exact: true })).toHaveAttribute('aria-pressed', 'true')
})

// The four looks that went: someone on one opens on the game's own.
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: a saved Modern theme opens on the game's own look`, async ({ overlay }) => {
    const { page } = overlay
    await page.addInitScript(() => {
      localStorage.setItem('woke.theme', 'modern')
      localStorage.setItem('woke.uiArt', 'simple')
      localStorage.setItem('woke.uiArt.poe2', 'simple')
    })
    await overlay.boot({ overlayActive: true, ...(game === 'poe2' ? { game, patch: poe2League } : {}) })
    expect(await theme(page)).toBe(game)
    await overlay.widget('menu').locator('.fa-cog').click()
    const settings = overlay.widget('settings')
    await settings.getByText('Look & icon row', { exact: true }).first().click()
    await expect(settings.locator('input[name="woke-theme"]')).toHaveCount(2)
    await expect(settings.locator('input[name="woke-theme"]:checked')).toHaveAttribute('value', game)
    await overlay.snap(`${game} settings look`)
  })
}

test('the price check palette switches the look and the filter layout', async ({ overlay }) => {
  const { page } = overlay
  await page.setViewportSize({ width: 2560, height: 1440 })
  // A config that never picked a layout: Tooltip lines.
  await overlay.boot({
    patch: (config) => { delete config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check').wokeWindowStyle }
  })
  await overlay.copyItem('items/rare-body-armour-es.txt')
  const win = page.locator('#price-window')
  await expect(win).toContainText('Energy Shield')
  await expect(win).toHaveClass(/w-poe/)

  const palette = win.getByRole('button', { name: 'Look and filter layout' })
  const pop = win.getByRole('dialog', { name: 'Look and filter layout' })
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
  await expect(pop.getByRole('button', { name: 'Tooltip lines' })).toHaveAttribute('aria-pressed', 'true')
  await overlay.snap('price check style menu')

  await pop.getByRole('button', { name: 'PoE 2' }).click()
  expect(await theme(page)).toBe('poe2')

  // Rows: the window redraws at once and the menu stays open.
  await pop.getByRole('button', { name: 'Rows', exact: true }).click()
  await expect(win).not.toHaveClass(/w-poe/)
  await expect(pop).toBeVisible()

  // A click outside closes it, and the window stays put.
  const before = await win.boundingBox()
  await page.mouse.click(2500, 1400)
  await expect(pop).toHaveCount(0)
  expect(await win.boundingBox()).toEqual(before)

  // The next check keeps Rows, and a menu left open when the window hid is gone.
  await palette.click()
  await expect(pop).toBeVisible()
  overlay.app.sendToOverlay({ name: 'MAIN->OVERLAY::hide-exclusive-widget', payload: undefined })
  await expect(win).toBeHidden()
  await expect.poll(() => overlay.savedWidget('price-check')?.wokeWindowStyle).toBe('standard')
  await overlay.copyItem('items/rare-body-armour-es.txt')
  await expect(win).toContainText('Energy Shield')
  await expect(win).not.toHaveClass(/w-poe/)
  await expect(pop).toHaveCount(0)
})
