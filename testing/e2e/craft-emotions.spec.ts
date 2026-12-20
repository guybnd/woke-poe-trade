// Liquid Emotions on PoE 2 jewels (Guy, 18 Dec, pick A2): a list under a rare
// jewel's card, one row per emotion with the mod it adds to this jewel; held,
// a click on the item removes a random mod and adds it, crafted. PoE 1 has none.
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

test('Liquid Emotions, poe2: a Ruby lists them with its own mods; Paranoia swaps Attack Damage in', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/RareRubyJewel.txt', 'poe2')
  const list = win.locator('[data-craft-emotions]')
  await expect(list.locator('[data-craft-emotion]').first()).toBeVisible(SLOW)
  expect(new Set(await list.locator('[data-craft-emotion]').evaluateAll(els => els.map(e => e.getAttribute('data-craft-emotion'))))).toHaveProperty('size', 13)
  // Grouped by side (Guy, 20 Dec, pick C); Contempt adds to either, so it shows in both.
  await expect(list.locator('[data-craft-emotion-side]')).toHaveText(['PPrefixes', 'SSuffixes'])
  await expect(list.locator('[data-craft-emotion="Potent Liquid Contempt"]')).toHaveCount(2)
  const paranoia = list.locator('[data-craft-emotion="Liquid Paranoia"]')
  await expect(paranoia.locator('[data-craft-emotion-grade]')).toHaveText('Liquid')
  await expect(paranoia).toContainText('increased Attack Damage')
  await expect(list.locator('[data-craft-emotion="Potent Liquid Contempt"]').first()).toContainText('+1 Suffix Modifier allowed')
  await overlay.snap('craft-emotions-poe2')
  await paranoia.click()
  await expect(paranoia).toHaveAttribute('aria-pressed', 'true')
  await expect(overlay.page.locator('[data-craft-held]')).toBeVisible()
  await win.locator('[data-craft-use]').click()
  const mods = win.locator('[data-craft-card] [data-craft-mod]')
  await expect(mods).toHaveCount(4, SLOW)
  // The step's note: what went, and the Attack Damage that came.
  await expect(win.locator('[data-craft-last]')).toContainText(/Removed .*, added \d+% increased Attack Damage/)
})

test('Liquid Emotions, poe1: a PoE 1 item has no Delirium list', async ({ overlay }) => {
  const win = await open(overlay, 'items/rare-body-armour-tiers.txt')
  await expect(win.locator('[data-craft-card]')).toContainText('Doom Shell', SLOW)
  await expect(win.locator('[data-craft-emotions]')).toHaveCount(0)
})
