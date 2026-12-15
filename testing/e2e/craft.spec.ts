// Craft (Alt + V): a hovered item's prefixes and suffixes with tiers, and what
// a picked currency can add or remove, with chances. One real item per game.
import { test, expect } from './harness'

const SLOW = { timeout: 20_000 }

test('Craft, PoE 1: a rare body armour, Exalted Orb adds suffixes and the free prefix', async ({ overlay }) => {
  await overlay.boot()
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem('items/rare-body-armour-tiers.txt', 'Alt + V')
  const win = overlay.widget('woke-craft')
  await expect(win.locator('[data-craft]')).toBeVisible(SLOW)
  await expect(win).toContainText('Doom Shell')
  await expect(win.locator('[data-craft-side="prefix"]')).toContainText('Prefixes 2/3')
  await expect(win.locator('[data-craft-side="suffix"]')).toContainText('Suffixes 1/3')
  await expect(win.locator('[data-craft-side="suffix"]')).toContainText('2 free')

  await win.locator('[data-craft-action="exalt"]').click()
  await expect(win.locator('[data-craft-picked]')).toContainText('Exalted Orb')
  // Life is on the item: the plain life prefix can't come again.
  const prefixAdds = win.locator('[data-craft-side="prefix"] [data-craft-add]')
  await expect(prefixAdds.first()).toBeVisible()
  await expect(prefixAdds.filter({ hasText: /^T\d+(–T\d+)?\s*[\d.<]+%\+\(\d+-\d+\) to maximum Life$/ })).toHaveCount(0)
  await expect(win.locator('[data-craft-side="suffix"] [data-craft-add]', { hasText: 'Cold Resistance' })).toBeVisible()
  await overlay.snap('craft-poe1-exalt')

  // Chaos Orb rerolls: the add list turns into what it can roll.
  await win.locator('[data-craft-action="chaos"]').click()
  await expect(win.locator('[data-craft-side="prefix"]')).toContainText('Can roll')

  // An essence: the list for this kind of gear, its guaranteed mod.
  await win.locator('[data-craft-essences]').click()
  const greed = win.locator('[data-craft-essence="Screaming Essence of Greed"]')
  await expect(greed).toBeVisible()
  await greed.click()
  await expect(win.locator('[data-craft-forced]')).toContainText('maximum Life')
  await overlay.snap('craft-poe1-essence')
})

test('Craft, PoE 2: a rare ring, Greater Exalted Orb and an omen', async ({ overlay }) => {
  await overlay.boot({ game: 'poe2' })
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem('poe2/RareRingResLife.txt', 'Alt + V')
  const win = overlay.widget('woke-craft')
  await expect(win.locator('[data-craft]')).toBeVisible(SLOW)
  await expect(win).toContainText('Glyph Turn')
  await expect(win.locator('[data-craft-side="prefix"]')).toContainText('1 free')
  await expect(win.locator('[data-craft-side="suffix"]')).toContainText('full')

  await win.locator('[data-craft-action="exalt"]').click()
  const prefixAdds = win.locator('[data-craft-side="prefix"] [data-craft-add]')
  await expect(prefixAdds.first()).toBeVisible()
  await expect(win.locator('[data-craft-side="suffix"] [data-craft-add]')).toHaveCount(0)
  // Greater: level 35+ only.
  await win.locator('[data-craft-picked]').getByText('Greater', { exact: true }).click()
  await expect(win.locator('[data-craft-picked]')).toContainText('Greater Exalted Orb')
  await expect(win).toContainText('level 35 or more')
  await overlay.snap('craft-poe2-greater-exalt')

  // Dextral Exaltation: suffixes only, and the ring has no room for one.
  await win.locator('[data-craft-omen="Omen of Dextral Exaltation"]').click()
  await expect(win.locator('[data-craft-why]')).toContainText('No free suffix slot')

  // Chaos Orb: every mod may go, the list turns red.
  await win.locator('[data-craft-action="chaos"]').click()
  await expect(win.locator('[data-craft-side="suffix"]')).toContainText('Can add')
  await expect(win.locator('[data-craft-side="suffix"]')).toContainText('−20%')
  await overlay.snap('craft-poe2-chaos')
})

test('Craft, PoE 2: a waystone has no mod list, and says so', async ({ overlay }) => {
  await overlay.boot({ game: 'poe2' })
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem('poe2/RareMap.txt', 'Alt + V')
  const win = overlay.widget('woke-craft')
  await expect(win).toContainText('No mod list for Waystones yet.', SLOW)
  await expect(win.locator('[data-craft-side]')).toHaveCount(0)
})

test('Craft, PoE 1: a rare map has no mod list, and says so', async ({ overlay }) => {
  await overlay.boot()
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem('items/map-rare-t16.txt', 'Alt + V')
  const win = overlay.widget('woke-craft')
  await expect(win).toContainText('No mod list for Maps yet.', SLOW)
  await expect(win.locator('[data-craft-side]')).toHaveCount(0)
})
