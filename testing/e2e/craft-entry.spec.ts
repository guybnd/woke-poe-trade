// Craft from the price check's title bar and from Ctrl + Space search (Guy's
// picks, 16 Dec: 1 A, 2 C). The price check hands Craft the checked copy;
// search a fresh one, a base Normal at item level 82 or a unique at typical
// rolls, by the Craft button or the Craft key. Both games, real items.
import { test, expect } from './harness'
import type { Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })
const SLOW = { timeout: 20_000 }

async function palette (overlay: Overlay) {
  const panel = overlay.widget('woke-search')
  const box = panel.getByRole('textbox', { name: 'Search', exact: true })
  await expect(async () => {
    if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
    await expect(box).toBeFocused({ timeout: 1000 })
  }).toPass({ timeout: 15_000 })
  return { panel, box }
}

for (const [game, fixture, name] of [['poe1', 'items/rare-body-armour-tiers.txt', 'Doom Shell'], ['poe2', 'poe2/RareRingResLife.txt', 'Glyph Turn']] as const) {
  test(`Price check, ${game}: the Craft button opens Craft on the checked item`, async ({ overlay }) => {
    await overlay.boot(game === 'poe2' ? { game } : {})
    await overlay.copyItem(fixture)
    const pc = overlay.widget('price-check')
    const button = pc.getByTestId('price-window-craft')
    await expect(button).toBeVisible(SLOW)
    await expect(button).toHaveAttribute('title', /Alt \+ V/)
    await button.click()
    const craft = overlay.widget('woke-craft')
    await expect(craft.locator('[data-craft-card]')).toContainText(name, SLOW)
  })
}

test('Price check: a map has no Craft button', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/map-rare-t16.txt')
  const pc = overlay.widget('price-check')
  await expect(pc.locator('[data-price-title]')).toBeVisible(SLOW)
  await expect(pc.getByTestId('price-window-craft')).toHaveCount(0)
})

test('Search, PoE 2: Craft on a base opens it Normal at item level 82; the Craft key does too', async ({ overlay }) => {
  await overlay.boot({ game: 'poe2' })
  const { panel, box } = await palette(overlay)
  const button = panel.locator('[data-search-craft]')
  await expect(async () => {
    await box.fill('gemini crossbow')
    await expect(button).toBeVisible({ timeout: 1000 })
  }).toPass(SLOW)
  await expect(button).toContainText('Alt')
  await button.click()
  const card = overlay.widget('woke-craft').locator('[data-craft-card]')
  await expect(card).toContainText('Gemini Crossbow', SLOW)
  await expect(card).toContainText('Item Level 82')
  // Again from the keyboard.
  await overlay.widget('woke-craft').locator('[data-craft]').press('Escape')
  const again = await palette(overlay)
  await again.box.fill('gemini crossbow')
  await expect(again.panel.locator('[data-search-craft]')).toBeVisible(SLOW)
  await again.box.press('Alt+V')
  await expect(card).toContainText('Gemini Crossbow', SLOW)
})

test('Search, PoE 1: Craft on a unique opens it with its mods', async ({ overlay }) => {
  await overlay.boot()
  const { panel, box } = await palette(overlay)
  const button = panel.locator('[data-search-craft]')
  await expect(async () => {
    await box.fill('headhunter')
    await expect(button).toBeVisible({ timeout: 1000 })
  }).toPass(SLOW)
  await button.click()
  const card = overlay.widget('woke-craft').locator('[data-craft-card]')
  await expect(card).toContainText('Headhunter', SLOW)
  await expect(card).toContainText('Leather Belt')
  await expect(card).toContainText('Strength')
})

test('Search: currency has no Craft button', async ({ overlay }) => {
  await overlay.boot()
  const { panel, box } = await palette(overlay)
  await expect(async () => {
    await box.fill('chaos orb')
    await expect(panel.locator('[data-item-actions]')).toBeVisible({ timeout: 1000 })
  }).toPass(SLOW)
  await expect(panel.locator('[data-search-craft]')).toHaveCount(0)
})
