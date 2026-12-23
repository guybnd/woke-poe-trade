// Window keys: Esc closes Settings, and the loot filter editor's Ctrl + Z /
// Ctrl + Y step its changes back and forth while it's up.
import { test, expect, tempDir } from './harness'
import { lootFilter } from './loot-filter-kit'

test('Esc closes Settings', async ({ overlay }) => {
  await overlay.boot({ overlayActive: true })
  await overlay.widget('menu').locator('.fa-cog').click()
  const settings = overlay.widget('settings')
  await expect(settings.getByText('League mechanics', { exact: true }).first()).toBeVisible()
  // Out of the search box (there Esc clears it).
  await settings.getByText('Set once here', { exact: false }).click()
  await overlay.page.keyboard.press('Escape')
  await expect(settings.getByText('League mechanics', { exact: true }).first()).toBeHidden()
})

for (const game of ['poe1', 'poe2'] as const) {
  test(`Settings opened just as the overlay saves stays open (${game})`, async ({ overlay }) => {
    await overlay.boot({ overlayActive: true, game })
    const cog = overlay.widget('menu').locator('.fa-cog')
    await expect(cog).toBeVisible()
    // A change to save: with none, losing focus sends nothing.
    await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
    await overlay.page.locator('[data-w-popup]').getByRole('button', { name: /^Pin .+ to the toolbar$/ }).first().click()
    overlay.app.clearReceived()
    // Losing focus saves; Settings opens before that save's echo is back.
    await cog.evaluate(async (el) => {
      window.dispatchEvent(new Event('blur'))
      await new Promise<void>(resolve => { queueMicrotask(resolve) })
      await Promise.resolve()
      ;(el.closest('button') as HTMLElement).click()
    })
    await overlay.app.waitForReceived('CLIENT->MAIN::save-config')
    await overlay.page.waitForTimeout(500)
    await expect(overlay.widget('settings').locator('[data-page-head]')).toBeVisible()
  })
}

test('loot filter: Ctrl + Z and Ctrl + Y step a change back and forth', async ({ overlay, fakeApp }) => {
  await overlay.boot({ widgets: [{ ...lootFilter(tempDir('woke-filters-')), presets: { currency: { on: true } } }] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+Shift+F')
  await overlay.pressHotkey('Alt + Shift + F')
  const page = overlay.page
  await page.locator('[data-loot-class="gold"]').click()
  const small = page.locator('[data-gold-ruler]').getByRole('switch', { name: 'Gold: Show Small' })
  const shown = async (on: boolean) => { await expect(small).toHaveAttribute('aria-checked', String(on)) }
  await shown(true)
  await small.click()
  await shown(false)
  await page.waitForTimeout(700)
  await page.keyboard.press('Control+z')
  await shown(true)
  await page.keyboard.press('Control+Shift+z')
  await shown(false)
  await page.keyboard.press('Control+z')
  await shown(true)
  await page.keyboard.press('Control+y')
  await shown(false)

  // The window's ? lists its keys.
  await page.getByRole('img', { name: /Keys and mouse in this window/ }).first().hover()
  const card = page.getByRole('tooltip')
  await expect(card).toContainText('Undo')
  await expect(card).toContainText('Redo')
  await expect(card).toContainText('Mouse back')
})
