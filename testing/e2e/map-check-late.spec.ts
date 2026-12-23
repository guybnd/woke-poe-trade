// Alt+M, Alt+C or Ctrl+Space, then back to the game before the tool has
// loaded: it stays closed. It used to open over the game once it was ready,
// and hid the dock's icons until the overlay was next closed. Both games.
import { test, expect, type Overlay } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

const SLOW = { timeout: 20_000 }

// Holds a file back, set up before the boot. What it returns goes back to the
// game while that file is still on its way, then lets it land.
async function hold ({ page, app }: Overlay, late: string) {
  let asked = 0
  let land = () => {}
  const held = new Promise<void>(resolve => { land = resolve })
  await page.route(late, async (route) => { asked++; await held; await route.fallback() })
  return async () => {
    await expect.poll(() => asked, SLOW).toBeGreaterThan(0)
    app.focusGame(true)
    await page.waitForTimeout(300)
    const landed = page.waitForResponse(late, SLOW).catch(() => {})
    land()
    await landed
    await page.waitForTimeout(1500)
  }
}

async function mapCheckLeft (overlay: Overlay, item: string, late: string) {
  const land = await hold(overlay, late)
  return async () => {
    const card = overlay.widget('woke-map-check').getByRole('button', { name: 'Close', exact: true })
    await overlay.copyItem(item, 'Alt + M')
    await land()
    await expect(card).toBeHidden()
    // The next press opens it as ever.
    await overlay.copyItem(item, 'Alt + M')
    await expect(card).toBeVisible(SLOW)
    expect(overlay.errors).toEqual([])
  }
}

test('PoE 1: a map check you left before it loaded stays closed', async ({ overlay }) => {
  // PoE 1 waits for the check's own code only.
  const run = await mapCheckLeft(overlay, 'items/map-rare-t16-deadly.txt', '**/WidgetMapCheck*.js')
  await overlay.boot({ widgets: [{ wmType: 'woke-map-mods' }] })
  await run()
})

test('PoE 2: a waystone check you left before it loaded stays closed', async ({ overlay }) => {
  await routePoe2(overlay)
  const run = await mapCheckLeft(overlay, poe2Item('RareWaystoneT15Corrupted'), '**/poe2/waystone-mods.json*')
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-map-mods' }] })
  await run()
})

// Craft and Ctrl+Space keep a press from just after the start the same way.
for (const game of ['poe1', 'poe2'] as const) {
  const name = game === 'poe1' ? 'PoE 1' : 'PoE 2'

  test(`${name}: Craft you left before it loaded stays closed`, async ({ overlay }) => {
    if (game === 'poe2') await routePoe2(overlay)
    const ring = game === 'poe2' ? poe2Item('RareRingResLife') : 'items/rare-ring.txt'
    const land = await hold(overlay, '**/WidgetCraft*.js')
    await overlay.boot({ game, ...(game === 'poe2' ? { patch: poe2League } : {}) })
    const shown = overlay.widget('woke-craft').getByTitle('Close').first()
    await overlay.copyItem(ring, 'Alt + C')
    await land()
    await expect(shown).toBeHidden()
    await overlay.copyItem(ring, 'Alt + C')
    await expect(shown).toBeVisible(SLOW)
    expect(overlay.errors).toEqual([])
  })

  test(`${name}: a pinned Craft you left before it loaded still opens`, async ({ overlay }) => {
    if (game === 'poe2') await routePoe2(overlay)
    const land = await hold(overlay, '**/WidgetCraft*.js')
    await overlay.boot({ game,
      patch: (config) => {
        if (game === 'poe2') poe2League(config)
        config.widgets.find((w: { wmType: string }) => w.wmType === 'woke-craft').pinned = true
      } })
    await overlay.copyItem(game === 'poe2' ? poe2Item('RareRingResLife') : 'items/rare-ring.txt', 'Alt + C')
    await land()
    await expect(overlay.widget('woke-craft').getByTitle('Close').first()).toBeVisible(SLOW)
    expect(overlay.errors).toEqual([])
  })

  test(`${name}: Ctrl+Space you left before it loaded stays closed`, async ({ overlay }) => {
    if (game === 'poe2') await routePoe2(overlay)
    const land = await hold(overlay, '**/WidgetSearch*.js')
    await overlay.boot({ game, ...(game === 'poe2' ? { patch: poe2League } : {}) })
    const shown = overlay.widget('woke-search').getByRole('textbox', { name: 'Search', exact: true })
    await overlay.pressHotkey('Ctrl + Space')
    await land()
    await expect(shown).toBeHidden()
    await overlay.pressHotkey('Ctrl + Space')
    await expect(shown).toBeVisible(SLOW)
    expect(overlay.errors).toEqual([])
  })
}
