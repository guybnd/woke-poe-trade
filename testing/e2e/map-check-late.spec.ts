// Alt+M, then back to the game before the map check has loaded: it stays
// closed. It used to open over the game once it was ready, and hid the dock's
// icons until the overlay was next closed. Both games.
import { test, expect, type Overlay } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

const SLOW = { timeout: 20_000 }

// Set up before the boot; what it returns runs after it.
async function leftBeforeItLoads (overlay: Overlay, item: string, late: string) {
  const { page } = overlay
  let asked = 0
  let land = () => {}
  const held = new Promise<void>(resolve => { land = resolve })
  await page.route(late, async (route) => { asked++; await held; await route.fallback() })
  return async () => {
    const card = overlay.widget('woke-map-check').getByRole('button', { name: 'Close', exact: true })
    await overlay.copyItem(item, 'Alt + M')
    await expect.poll(() => asked, SLOW).toBeGreaterThan(0)
    overlay.app.focusGame(true)
    await page.waitForTimeout(300)
    land()
    await page.waitForResponse(late, SLOW).catch(() => {})
    await page.waitForTimeout(1500)
    await expect(card).toBeHidden()
    // The next press opens it as ever.
    await overlay.copyItem(item, 'Alt + M')
    await expect(card).toBeVisible(SLOW)
    expect(overlay.errors).toEqual([])
  }
}

test('PoE 1: a map check you left before it loaded stays closed', async ({ overlay }) => {
  // PoE 1 waits for the check's own code only.
  const run = await leftBeforeItLoads(overlay, 'items/map-rare-t16-deadly.txt', '**/WidgetMapCheck*.js')
  await overlay.boot({ widgets: [{ wmType: 'woke-map-mods' }] })
  await run()
})

test('PoE 2: a waystone check you left before it loaded stays closed', async ({ overlay }) => {
  await routePoe2(overlay)
  const run = await leftBeforeItLoads(overlay, poe2Item('RareWaystoneT15Corrupted'), '**/poe2/waystone-mods.json*')
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-map-mods' }] })
  await run()
})
