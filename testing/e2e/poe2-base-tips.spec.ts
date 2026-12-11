// PoE 2 item tooltips for gear bases and the 1.0 augments (pick basetip and
// augments): hovering a base in Ctrl+Space shows its defences, the item level
// it drops from, the item level its best tiers need and its uniques; a 1.0
// Legacy rune shows its slot lines from the game files. PoE 1's base tooltip
// is search.spec.ts's Shagreen Boots check, unchanged.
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

test('a PoE 2 base: evasion, drop level, best tiers and the uniques on it', async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  const tip = overlay.page.getByRole('tooltip')
  await expect(async () => {
    await box.fill('hunter hood')
    await panel.getByRole('button', { name: /^Hunter Hood/ }).first().hover({ timeout: 1000 })
    await expect(tip).toContainText('Drops from item level', { timeout: 2000 })
  }).toPass({ timeout: 20_000 })
  await expect(tip).toContainText('Evasion Rating: 158')
  await expect(tip).toContainText('Drops from item level 33')
  await expect(tip).toContainText('Best tiers need item level 82 Resistances')
  await expect(tip).toContainText('Elevore')
  await overlay.snap('poe2 base tooltip')
  expect(overlay.errors).toEqual([])
})

test('a PoE 2 trap: the skill it grants, from the game files', async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  const tip = overlay.page.getByRole('tooltip')
  await expect(async () => {
    await box.fill('amphora trap')
    await panel.getByRole('button', { name: /Amphora Trap/ }).first().hover({ timeout: 1000 })
    await expect(tip).toContainText('Grants Skill: Release Toxins', { timeout: 2000 })
  }).toPass({ timeout: 20_000 })
  await expect(tip).toContainText('Drops from item level 72')
  await overlay.snap('poe2 trap tooltip')
  expect(overlay.errors).toEqual([])
})

test('a 1.0 Legacy rune: its slot and bonded lines', async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  const tip = overlay.page.getByRole('tooltip')
  await expect(async () => {
    await box.fill("legacy of winter's bite")
    await panel.getByRole('button', { name: /Legacy of Winter's Bite/ }).first().hover({ timeout: 1000 })
    await expect(tip).toContainText('Daggers: Treat Cold Damage as though it was Physical', { timeout: 2000 })
  }).toPass({ timeout: 20_000 })
  await expect(tip).toContainText('Bonded:')
  await expect(tip).toContainText('Daggers: 40% increased Freeze Buildup')
  await overlay.snap('poe2 augment tooltip')
  // Its card (the first result's, shown beside the list): the same lines and the limit.
  await expect(panel.getByText("1 Aldur's Legacy")).toBeVisible()
  await overlay.snap('poe2 augment card')
  expect(overlay.errors).toEqual([])
})
