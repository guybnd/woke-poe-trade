// The native app's dock opens a window by changing the settings it hands to
// the page, and learns what is open from the settings it gets back. So there
// Settings has to stay open when settings arrive, and be saved as open.
import type { Page } from '@playwright/test'
import { test, expect } from './harness'
import type { FakeApp } from '../fake-host/app'
import type { Overlay } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

test.skip(!!process.env.WOKE_NATIVE_HOST, 'plays the native app\'s side by hand, on the fake app')

type Game = 'poe1' | 'poe2'
// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Config = any

const native = (page: Page) => page.addInitScript(() => { (window as { wokeNative?: string[] }).wokeNative = ['menu', 'price-check'] })
const wants = (c: Config, type: string) => c.widgets.find((w: Config) => w.wmType === type).wmWants
const setWants = (c: Config, type: string, wmWants: string) => { c.widgets.find((w: Config) => w.wmType === type).wmWants = wmWants }

// What the native side does: asks for the page's settings, changes them, sends them.
async function flush (app: FakeApp): Promise<Config> {
  app.clearReceived()
  app.sendToOverlay({ name: 'MAIN->CLIENT::config-flush', payload: undefined })
  await app.waitForReceived('CLIENT->MAIN::config-flushed')
  return JSON.parse(app.lastSavedContents()!)
}
async function change (app: FakeApp, edit: (c: Config) => void) {
  const c = await flush(app)
  edit(c)
  app.sendToOverlay({ name: 'MAIN->CLIENT::config-changed', payload: { contents: JSON.stringify(c) } })
}
async function boot (overlay: Overlay, game: Game, patch?: (c: Config) => void) {
  if (game === 'poe2') await routePoe2(overlay)
  await overlay.boot({ overlayActive: true, game, patch: (c: Config) => { if (game === 'poe2') poe2League(c); patch?.(c) } })
  // Its first saves come right after the start. One on its way while the settings change here
  // comes back over them: only the native app puts the two together (merge.rs), the fake one doesn't.
  await settle(overlay)
}
const head = (overlay: Overlay) => overlay.widget('settings').locator('[data-page-head]')
// Longer than the hide that used to follow.
const settle = (overlay: Overlay) => overlay.page.waitForTimeout(600)

for (const game of ['poe1', 'poe2'] as const) {
  test(`the first click opens Settings, and both sides know (${game})`, async ({ overlay, fakeApp, page }) => {
    await native(page)
    await boot(overlay, game)
    await change(fakeApp, c => setWants(c, 'settings', 'show'))
    await expect(head(overlay)).toBeVisible()
    await settle(overlay)
    await expect(head(overlay)).toBeVisible()
    expect(wants(await flush(fakeApp), 'settings')).toBe('show')
    await expect(head(overlay)).toBeVisible()

    await overlay.widget('settings').getByTitle('Close', { exact: true }).click()
    await expect(head(overlay)).toBeHidden()
    expect(wants(await flush(fakeApp), 'settings')).toBe('hide')

    // A second time, its page already made.
    await change(fakeApp, c => setWants(c, 'settings', 'show'))
    await expect(head(overlay)).toBeVisible()
    await settle(overlay)
    await expect(head(overlay)).toBeVisible()
    expect(overlay.errors).toEqual([])
  })

  test(`Settings clicked before the page is ready opens with it (${game})`, async ({ overlay, fakeApp, page }) => {
    await native(page)
    await boot(overlay, game, c => setWants(c, 'settings', 'show'))
    await expect(head(overlay)).toBeVisible()
    await settle(overlay)
    await expect(head(overlay)).toBeVisible()
    expect(wants(await flush(fakeApp), 'settings')).toBe('show')
  })

  test(`another setting changing leaves Settings open, with the edits in it (${game})`, async ({ overlay, fakeApp, page }) => {
    await native(page)
    await boot(overlay, game)
    await change(fakeApp, c => setWants(c, 'settings', 'show'))
    await expect(head(overlay)).toBeVisible()
    const win = overlay.widget('settings')
    await win.locator('nav').getByText('Hotkeys', { exact: true }).click()
    await expect(head(overlay)).toContainText('Hotkeys')
    const before = await flush(fakeApp)
    // The native side's copy is from before the edit: it asks first, as it does.
    const box = win.locator('input[type="checkbox"], [role="switch"]').first()
    await page.waitForTimeout(900)
    await box.click()
    const edited = await flush(fakeApp)
    const flat = (c: Config) => JSON.stringify({ ...c, fontSize: 0 })
    expect(flat(edited)).not.toBe(flat(before))
    await change(fakeApp, c => { c.fontSize = 17 })
    await settle(overlay)
    await expect(head(overlay)).toContainText('Hotkeys')
    await expect(head(overlay)).toBeVisible()
    await win.getByTitle('Close', { exact: true }).click()
    await expect(head(overlay)).toBeHidden()
    const last = await flush(fakeApp)
    expect(last.fontSize).toBe(17)
    setWants(last, 'settings', 'show')
    expect(flat(last)).toBe(flat(edited))
  })

  // As in today's app: Escape is the app's key, and goes back to the game.
  test(`Escape puts Settings away with the overlay, and it's back with it (${game})`, async ({ overlay, fakeApp, page }) => {
    await native(page)
    await boot(overlay, game)
    await change(fakeApp, c => setWants(c, 'settings', 'show'))
    await expect(head(overlay)).toBeVisible()
    const focus = (on: boolean) => { fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::focus-change', payload: { game: !on, overlay: on, usingHotkey: false } }) }
    focus(false)
    await expect(head(overlay)).toBeHidden()
    expect(wants(await flush(fakeApp), 'settings')).toBe('show')
    focus(true)
    await expect(head(overlay)).toBeVisible()
    await overlay.widget('settings').getByTitle('Close', { exact: true }).click()
    await expect(head(overlay)).toBeHidden()
    expect(wants(await flush(fakeApp), 'settings')).toBe('hide')
    focus(false)
    focus(true)
    await settle(overlay)
    await expect(head(overlay)).toBeHidden()
  })

  test(`a tool opened from the dock takes Settings' place (${game})`, async ({ overlay, fakeApp, page }) => {
    await native(page)
    await boot(overlay, game)
    await change(fakeApp, c => setWants(c, 'settings', 'show'))
    await expect(head(overlay)).toBeVisible()
    await change(fakeApp, c => setWants(c, 'woke-regex-library', 'show'))
    await expect(head(overlay)).toBeHidden()
    await expect(overlay.widget('woke-regex-library').getByRole('button', { name: 'New', exact: true })).toBeVisible()
    const now = await flush(fakeApp)
    expect([wants(now, 'settings'), wants(now, 'woke-regex-library')]).toEqual(['hide', 'show'])
  })

  test(`today's app: settings from another page show in Settings, which stays, and it is saved closed (${game})`, async ({ overlay, fakeApp }) => {
    await boot(overlay, game, c => setWants(c, 'settings', 'show'))
    await settle(overlay)
    await expect(head(overlay)).toBeHidden()
    await overlay.widget('menu').locator('.fa-cog').click()
    await expect(head(overlay)).toBeVisible()
    expect(wants(await flush(fakeApp), 'settings')).toBe('hide')
    await expect(head(overlay)).toBeVisible()
    await change(fakeApp, c => { c.fontSize = 17 })
    await settle(overlay)
    await expect(head(overlay)).toBeVisible()
    const now = await flush(fakeApp)
    expect([now.fontSize, wants(now, 'settings')]).toEqual([17, 'hide'])
  })
}
