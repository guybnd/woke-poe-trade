// Craft on a unique (Guy, 20 Dec, picks A and B): one view with no tabs:
// Implicits, Rolls, Socketed (PoE 2), and what corrupting it can do; runes that
// only change crafting fold away at the end. Real uniques from each game.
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

test('Craft uniques, poe2: Briskwrap (corrupted, 3 sockets): one view, Architect and Cultivation, crafting-only runes folded', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/UniqueBriskwrapCorrupted3Sockets.txt', 'poe2')
  await expect(win.locator('[data-craft-card]')).toContainText('Briskwrap', SLOW)
  await expect(win.locator('[data-craft-tabs]')).toHaveCount(0)
  await expect(win.locator('[data-craft-roll]').first()).toBeVisible()
  await expect(win.locator('[data-craft-socketed]')).toBeVisible()
  // Rolls sit above Socketed, Socketed above Corruption.
  const y = async (sel: string) => (await win.locator(sel).first().boundingBox())!.y
  expect(await y('[data-craft-roll]')).toBeLessThan(await y('[data-craft-socketed]'))
  expect(await y('[data-craft-socketed]')).toBeLessThan(await y('[data-craft-unique-vaal]'))
  // Corrupted once: the Architect's Orb's two outcomes, and the Cultivation Orb (not a Vaal unique).
  const vaal = win.locator('[data-craft-unique-vaal]')
  await expect(vaal.locator('[data-craft-vaal-block="architect"]')).toContainText("Architect's Orb")
  await expect(vaal.locator('[data-craft-vaal-outcome="arch-destroy"]')).toBeVisible()
  await expect(vaal.locator('[data-craft-vaal-block="cultivate"]')).toContainText('Not a Vaal unique')
  // Crafting-only runes: one closed group at the end, nothing lost.
  const away = win.locator('[data-craft-rune-group="craftonly"]')
  await expect(away).toContainText('Only matter when crafting')
  await expect(away).toHaveClass(/shut/)
  await expect(win.locator('[data-craft-rune-group]').last()).toHaveAttribute('data-craft-rune-group', 'craftonly')
  await expect(win.locator('[data-craft-rune-group="special"] [data-craft-rune]', { hasText: "Serle's Triumph" })).toHaveCount(0)
  await away.locator('[data-craft-fold]').click()
  await expect(away.locator('[data-craft-rune]', { hasText: "Serle's Triumph" })).toBeVisible()
  await overlay.snap('craft-uniques-briskwrap-poe2')
})

test('Craft uniques, poe2: The Eternal Spark (not corrupted): the Vaal Orb block; holding the orb lights it and unfolds its lists', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/UniqueItem.txt', 'poe2')
  await expect(win.locator('[data-craft-card]')).toContainText('The Eternal Spark', SLOW)
  await expect(win.locator('[data-craft-tabs]')).toHaveCount(0)
  await expect(win.locator('[data-craft-divine]')).toContainText('Elemental resistance')
  const vaal = win.locator('[data-craft-unique-vaal] [data-craft-vaal-block="vaal"]')
  await expect(vaal).toContainText('Vaal Orb')
  await expect(vaal.locator('[data-craft-vaal-outcome="multiply"]')).toContainText('×0.78')
  await overlay.snap('craft-uniques-spark-poe2')
  await win.locator('[data-craft-action="vaal"]').click()
  // Its results stay on the right, in the same place, never under the item (Guy, 24 Dec).
  await expect(vaal).toHaveClass(/lit/)
  await expect(vaal.locator('[data-craft-vaal-list]')).toBeVisible()
  await expect(vaal).toBeInViewport()
  await expect(win.locator('[data-craft-left] [data-craft-corrupt]')).toHaveCount(0)
})

test('Craft uniques, poe1: Carcass Jack: one view, no Socketed, the Vaal Orb block', async ({ overlay }) => {
  const win = await open(overlay, 'items/unique-carcass-jack-6l.txt')
  await expect(win.locator('[data-craft-card]')).toContainText('Carcass Jack', SLOW)
  await expect(win.locator('[data-craft-tabs]')).toHaveCount(0)
  await expect(win.locator('[data-craft-roll]').first()).toBeVisible()
  await expect(win.locator('[data-craft-socketed]')).toHaveCount(0)
  const vaal = win.locator('[data-craft-unique-vaal] [data-craft-vaal-block="vaal"]')
  await expect(vaal.locator('[data-craft-vaal-outcome]')).toHaveCount(4)
  await expect(vaal.locator('[data-craft-vaal-outcome="brick"]')).toBeVisible()
  await overlay.snap('craft-uniques-carcass-poe1')
})
