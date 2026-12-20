// Odds unknown (Guy, 18 Dec, pick A): gear with no known spawn weights (PoE 2's
// jewels) says "odds unknown" over its mod lists, never a guessed share. Gear
// with weights keeps "share of the pool". With no odds on any row the list drops
// its odds column and the dashes with it (Guy, 20 Dec, pick A). Both games.
import { test, expect, type Overlay } from './harness'

const SLOW = { timeout: 20_000 }

async function open (overlay: Overlay, fixture: string, game?: 'poe2') {
  await overlay.boot(game ? { game } : {})
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem(fixture, 'Alt + C')
  const win = overlay.widget('woke-craft')
  await expect(win.locator('[data-craft]')).toBeVisible(SLOW)
  return win
}

test('Odds unknown, poe2: a rare Ruby says so, and its list has no odds column', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/RareRubyJewel.txt', 'poe2')
  await expect(win.locator('[data-craft-card]')).toContainText('Dread Glimmer', SLOW)
  const pre = win.locator('[data-craft-side="prefix"]')
  await expect(pre.locator('[data-craft-odds-unknown]')).toHaveText('odds unknown')
  await expect(pre.locator('[data-craft-list-note]')).not.toContainText('share of the pool')
  // Both prefixes are on: nothing can roll yet, so no dashes.
  await expect(pre.locator('[data-craft-unknown]')).toHaveCount(0)
  // Remove one: the prefixes that fit can roll, still no percent and no dash,
  // and every row is T1, so the list is just the mods.
  await pre.locator('[data-craft-remove]').first().click()
  await expect.poll(() => pre.locator('[data-craft-unknown]').count(), SLOW).toBeGreaterThan(5)
  await expect(pre.locator('[data-craft-unknown]').first()).toHaveText('')
  await expect(pre.locator('[data-craft-list]')).toHaveAttribute('data-craft-cols', 'minmax(0, 1fr) auto')
  await expect(pre.locator('[data-craft-tier-text]')).toHaveCount(0)
  await overlay.snap('craft-odds-unknown-poe2')
})

test('Odds unknown, poe1: a rare body armour keeps its share of the pool', async ({ overlay }) => {
  const win = await open(overlay, 'items/rare-body-armour-tiers.txt')
  const pre = win.locator('[data-craft-side="prefix"]')
  await expect(pre.locator('[data-craft-list-note]')).toContainText('share of the pool', SLOW)
  await expect(win.locator('[data-craft-odds-unknown]')).toHaveCount(0)
  await expect(win.locator('[data-craft-unknown]')).toHaveCount(0)
})
