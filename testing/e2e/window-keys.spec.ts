// Window keys: Esc closes Settings, and the loot filter editor's Ctrl + Z /
// Ctrl + Y step its changes back and forth while it's up.
import fs from 'fs'
import path from 'path'
import { test, expect, FIXTURES, tempDir } from './harness'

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
  const folder = tempDir('woke-filters-')
  fs.copyFileSync(path.join(FIXTURES, 'filters', 'neversink-sample.filter'), path.join(folder, 'NeverSink.filter'))
  await overlay.boot({ widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F', folder, sourceName: 'NeverSink.filter' }] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+Shift+F')
  await overlay.pressHotkey('Alt + Shift + F')
  const page = overlay.page
  await page.getByRole('tab', { name: 'Rules' }).click()
  await page.getByRole('button', { name: /Tier 1/ }).first().click()
  const slider = page.locator('input[type="range"][min="18"]').first()
  const start = await slider.inputValue()
  await slider.fill('20')
  await slider.dispatchEvent('change')
  await page.waitForTimeout(700)
  await page.getByRole('tab', { name: 'Rules' }).click()
  await page.keyboard.press('Control+z')
  await expect(slider).toHaveValue(start)
  await page.keyboard.press('Control+Shift+z')
  await expect(slider).toHaveValue('20')
  await page.keyboard.press('Control+z')
  await expect(slider).toHaveValue(start)
  await page.keyboard.press('Control+y')
  await expect(slider).toHaveValue('20')

  // The window's ? lists its keys.
  await page.getByRole('img', { name: /Keys and mouse in this window/ }).first().hover()
  const card = page.getByRole('tooltip')
  await expect(card).toContainText('Undo')
  await expect(card).toContainText('Redo')
  await expect(card).toContainText('Mouse back')
})
