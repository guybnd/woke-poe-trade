// PoE 2's own Ctrl+Space answers (search/poe2/*): this card with its real
// rows, so the item tooltip gate sees them.
import { test, expect } from './harness'
import type { Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })

async function palette (overlay: Overlay) {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', widgets: [] })
  const panel = overlay.widget('woke-search')
  const box = panel.getByRole('textbox', { name: 'Search', exact: true })
  // The palette mounts lazily: a key pressed before it's there opens nothing.
  await expect(async () => {
    if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
    await expect(box).toBeFocused({ timeout: 1000 })
  }).toPass({ timeout: 15_000 })
  return { panel, box }
}

test('instilling: the notables that give it, cheapest emotions first', async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  await expect(async () => {
    await box.fill('anoint life')
    await expect(panel.getByText('Anoints: life').first()).toBeVisible({ timeout: 1000 })
  }).toPass({ timeout: 20_000 })
  // Each emotion in a row is its item, priced beside it.
  await expect(panel.locator('table tbody tr').first().locator('[data-item-tip]')).toHaveCount(3)
  // Each emotion shows its game art before its short name (Guy, Dec 3).
  const emotions = panel.locator('table tbody tr').first().locator('[data-cell-item]')
  await expect(emotions.locator('img.w-game-icon')).toHaveCount(3)
  for (let i = 0; i < 3; i++) {
    expect(await emotions.nth(i).getAttribute('aria-label')).toMatch(/Liquid /)
    await expect.poll(() => emotions.nth(i).locator('img').evaluate(el => (el as HTMLImageElement).naturalWidth)).toBeGreaterThan(0)
  }
  await overlay.snap('poe2 anoint life')
  await box.fill('anoint')
  await expect(panel.getByText('Distilled Emotions').first()).toBeVisible({ timeout: 10_000 })
  await overlay.snap('poe2 instilling')
})
