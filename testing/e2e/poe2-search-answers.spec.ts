// PoE 2's own Ctrl+Space answers (search/poe2/*): each card shown with its
// real rows, so the item tooltip gate sees them.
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

test('omen guide: every omen by the craft it changes, and a craft\'s omens with what each does', async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  await expect(async () => {
    await box.fill('omen guide')
    await expect(panel.getByText('Exalted Orb omens').first()).toBeVisible({ timeout: 1000 })
  }).toPass({ timeout: 20_000 })
  await expect(panel.getByText('Omen of Sinistral Exaltation').first()).toBeVisible()
  await overlay.snap('poe2 omen guide')
  await box.fill('omens for exalted orb')
  await expect(panel.getByText('What each does').first()).toBeVisible({ timeout: 10_000 })
  await expect(panel.getByText(/Sinistral Exaltation: Next Exalted Orb will add only prefix modifiers/).first()).toBeVisible()
  await overlay.snap('poe2 omens for exalted orb')
})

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
