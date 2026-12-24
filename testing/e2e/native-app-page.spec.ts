// What the native app needs from the page beside its windows: a hotkey field
// that gets every key, and word of a notice waiting for the player.
import type { Page } from '@playwright/test'
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

type Game = 'poe1' | 'poe2'
const native = (page: Page) => page.addInitScript(() => {
  const w = window as unknown as { wokeNative?: string[], told: unknown[] }
  w.wokeNative = ['menu', 'price-check']
  w.told = []
  let real: ((what: unknown) => void) | undefined
  Object.defineProperty(w, 'wokeTell', { get: () => (what: unknown) => { w.told.push(what); real?.(what) }, set: f => { real = f } })
})
const told = (page: Page) => page.evaluate(() => (window as unknown as { told: Array<{ notices?: boolean }> }).told.filter(t => t.notices != null).map(t => t.notices))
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

  test(`the app hears of a notice while the overlay is closed, and that it is gone (${game})`, async ({ overlay, page }) => {
    await native(page)
    await page.route(u => u.pathname === '/config', async route => {
      const got = await route.fetch()
      await route.fulfill({ json: { ...await got.json(), configNotice: 'restored' } })
    })
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({ game, patch: (c: Record<string, unknown>) => { if (game === 'poe2') poe2League(c as never) } })
    const notice = page.getByText('settings came back from a backup')
    await expect.poll(() => told(page)).toContain(true)
    await expect(notice).toHaveCount(0)
    await overlay.pressHotkey(overlay.config.overlayKey as string)
    await expect(notice).toBeVisible()
    await page.getByRole('button', { name: 'Dismiss', exact: true }).click()
    await expect(notice).toHaveCount(0)
    expect((await told(page)).at(-1)).toBe(false)
    expect(overlay.errors).toEqual([])
  })
}
