// PoE 2's alloys in Craft: a row of them under the essence grid, "Alloy" on the
// mod rows only an alloy gives; held, a click on a Rare item swaps a random mod
// for the alloy's. PoE 1 has none.
import { test, expect, type Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })
const SLOW = { timeout: 20_000 }

async function open (overlay: Overlay, fixture: string, game?: 'poe2') {
  await overlay.boot(game ? { game } : {})
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem(fixture, 'Alt + C')
  const win = overlay.widget('woke-craft')
  await expect(win.locator('[data-craft]')).toBeVisible(SLOW)
  return win
}

test('Alloys, poe2: a rare ring lists its alloys; Runic Alloy swaps a mod for Runic Ward', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/RareRingResLife.txt', 'poe2')
  const alloys = win.locator('[data-craft-essence-grid] [data-craft-alloys]')
  await expect(alloys).toBeVisible(SLOW)
  await expect(alloys.locator('[data-craft-essence]')).toHaveCount(3)
  const runic = alloys.locator('[data-craft-essence="Runic Alloy"]')
  await expect(runic).toBeVisible()
  // Its mod is a row of its own, marked Alloy.
  await expect(win.locator('[data-craft-row="special"] [data-craft-row-essence]', { hasText: 'Alloy' }).first()).toBeVisible()
  await overlay.snap('craft-alloys-poe2')
  const before = await win.locator('[data-craft-card] [data-craft-mod]').count()
  await runic.click()
  await expect(overlay.page.locator('[data-craft-held]')).toBeVisible()
  await win.locator('[data-craft-use]').click()
  await expect(win.locator('[data-craft-last]')).toContainText(/Removed .*, added .*Runic Ward/, SLOW)
  await expect(win.locator('[data-craft-card] [data-craft-mod]')).toHaveCount(before)
})

test('Alloys, poe1: a PoE 1 item has no alloy row', async ({ overlay }) => {
  const win = await open(overlay, 'items/rare-body-armour-tiers.txt')
  await expect(win.locator('[data-craft-card]')).toContainText('Doom Shell', SLOW)
  await expect(win.locator('[data-craft-essence-grid] [data-craft-essence]').first()).toBeVisible(SLOW)
  await expect(win.locator('[data-craft-alloys]')).toHaveCount(0)
})
