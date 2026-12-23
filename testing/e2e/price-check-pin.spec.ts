// A pinned price check (WOKEPOET-1092, Guy's picks A + C): the pin keeps the
// window open when the game takes focus back, see-through until hovered; the
// price check key with no item under the mouse brings the last check back.
// PoE 1 with a divine's exchange window, PoE 2 with a real rare ring.
import type { Page } from '@playwright/test'
import { test, expect } from './harness'
import { siteDir } from './site-snap'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

const SLOW = { timeout: 20_000 }
const windowCheck = (config: any) => { // eslint-disable-line @typescript-eslint/no-explicit-any
  config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check').wokeNinjaInstant = false
}
const gameFocus = { name: 'MAIN->OVERLAY::focus-change', payload: { game: true, overlay: false, usingHotkey: false } }
const overlayFocus = { name: 'MAIN->OVERLAY::focus-change', payload: { game: false, overlay: true, usingHotkey: false } }
const missed = { name: 'MAIN->CLIENT::item-text-failed', payload: { target: 'price-check' } }
const opacity = (page: Page) => page.locator('[data-price-pinned]').evaluate(el => getComputedStyle(el).opacity)

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: pinned, the window stays while you play, see-through, and close unpins it`, async ({ overlay, fakeApp }) => {
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot(game === 'poe2' ? { game, patch: poe2League } : { patch: windowCheck })
    await overlay.copyItem(game === 'poe2' ? poe2Item('RareRingResLife') : 'items/currency-divine.txt')
    const page = overlay.page
    const panel = page.locator('#price-window')
    await expect(panel).toContainText(game === 'poe2' ? 'total maximum Life' : 'Divine Orb', SLOW)

    const pin = page.getByTestId('price-window-pin')
    await expect(pin).toHaveAttribute('aria-pressed', 'false')
    await pin.click()
    await expect(pin).toHaveAttribute('aria-pressed', 'true')

    // The game takes focus (a whisper, a hideout load) and the mouse leaves the window: it stays.
    // Main's mouse too: it starts each test in the middle of the screen, which the
    // PoE 2 ring's window can reach (its bottom edge is near y 540), and over the
    // window it rightly stays solid.
    await page.mouse.move(2, 2)
    await overlay.moveMouse(2, 2)
    fakeApp.sendToOverlay(gameFocus)
    fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::hide-exclusive-widget', payload: undefined })
    await expect(panel).toBeVisible()
    await expect.poll(() => opacity(page)).toBe('0.45')
    // The website's picture is over the game, or legible on the tests' black.
    if (siteDir && game === 'poe1') await overlay.showScreen('screens/map-real-01.png')
    if (siteDir) await page.locator('[data-price-pinned]').evaluate(el => { (el as HTMLElement).style.opacity = '0.8' })
    await overlay.snap(`${game} pinned price check, see-through`)
    if (siteDir) return
    // Back in the overlay: solid.
    fakeApp.sendToOverlay(overlayFocus)
    await expect.poll(() => opacity(page)).toBe('1')

    // Close unpins it, and the next blur hides it as before.
    await panel.locator('[data-price-close]').click()
    await expect(panel).toBeHidden()
    await expect(page.locator('[data-price-pinned]')).toHaveCount(0)
  })

  test(`${game}: the price check key with nothing under the mouse brings the last check back`, async ({ overlay, fakeApp }) => {
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot(game === 'poe2' ? { game, patch: poe2League } : { patch: windowCheck })
    await overlay.copyItem(game === 'poe2' ? poe2Item('RareRingResLife') : 'items/currency-divine.txt')
    const page = overlay.page
    const panel = page.locator('#price-window')
    const text = game === 'poe2' ? 'total maximum Life' : 'Divine Orb'
    await expect(panel).toContainText(text, SLOW)
    // Unpinned, it goes when the game takes focus, as before.
    fakeApp.sendToOverlay(gameFocus)
    await expect(panel).toBeHidden()

    fakeApp.clearReceived()
    fakeApp.sendToOverlay(missed)
    await expect(panel).toBeVisible()
    await expect(panel).toContainText(text)
    // No "no item" toast. It opens like the locked key's check: the overlay takes
    // the mouse, and no mouse tracking that would close it on the first move.
    await expect(page.getByText('No item under the mouse')).toHaveCount(0)
    await fakeApp.waitForReceived('OVERLAY->MAIN::stop-track-area')
    await fakeApp.waitForReceived('OVERLAY->MAIN::woke-open-overlay')
    expect(fakeApp.received.filter(r => r.name === 'OVERLAY->MAIN::track-area')).toHaveLength(0)
    // The mouse going anywhere doesn't close it (it did while tracked, Guy 20 Dec).
    fakeApp.moveMouse(5, 5)
    fakeApp.moveMouse(900, 700)
    await page.waitForTimeout(500)
    await expect(panel).toBeVisible()
  })
}

test('with no check yet, the key on empty space still says there is no item', async ({ overlay, fakeApp }) => {
  await overlay.boot()
  fakeApp.sendToOverlay(missed)
  await expect(overlay.page.getByText('No item under the mouse')).toBeVisible()
  await expect(overlay.page.locator('#price-window')).toBeHidden()
})
