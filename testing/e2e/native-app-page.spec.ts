// The native app's page script takes the overlay's own keys before the page
// does, but a hotkey field that waits for a new one gets every key.
import type { Page } from '@playwright/test'
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

type Game = 'poe1' | 'poe2'
const native = (page: Page) => page.addInitScript(() => { (window as { wokeNative?: string[] }).wokeNative = ['menu', 'price-check'] })
async function boot (overlay: Overlay, game: Game) {
  if (game === 'poe2') await routePoe2(overlay)
  await overlay.boot({ overlayActive: true, game, patch: (c: Record<string, unknown>) => { if (game === 'poe2') poe2League(c as never) } })
}

for (const game of ['poe1', 'poe2'] as const) {
  test(`a hotkey field takes Alt, the overlay's own key and a tool's key (${game})`, async ({ overlay, page }) => {
    await native(page)
    await boot(overlay, game)
    await overlay.widget('menu').locator('.fa-cog').click({ force: true })
    const win = overlay.widget('settings')
    await win.locator('nav').getByText('Hotkeys', { exact: true }).click()
    const field = win.locator('[data-hotkey-label="Reload the saved loot filter in game"] button[title*="press" i]')
    const own = overlay.config.overlayKey as string
    for (const key of ['Alt + G', 'Ctrl + Alt + F7', own]) {
      await field.click()
      await field.press(key.replaceAll(' ', '').replace('Ctrl', 'Control'))
      await expect(field).toHaveText(key.replaceAll(' + ', ''))
      await expect(win).toBeVisible()
    }
    // Escape only leaves the field.
    await field.click()
    await field.press('Escape')
    await expect(field).toHaveText(own.replaceAll(' + ', ''))
    await expect(win).toBeVisible()
    await field.click()
    await field.press('Backspace')
    await expect(field).toHaveText('No key')
    expect(overlay.errors).toEqual([])
  })
}
