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

test('socketables: runes for a slot, each with what it gives there', async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  await expect(async () => {
    await box.fill('boots runes')
    await expect(panel.getByText('Runes for boots').first()).toBeVisible({ timeout: 1000 })
  }).toPass({ timeout: 20_000 })
  await expect(panel.getByText('In boots').first()).toBeVisible()
  await overlay.snap('poe2 boots runes')
  await box.fill('soul cores')
  await expect(panel.getByText('Soul cores').first()).toBeVisible({ timeout: 10_000 })
  await overlay.snap('poe2 soul cores')
})
