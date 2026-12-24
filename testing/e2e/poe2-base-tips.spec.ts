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
  await overlay.searchReady('poe2')
  return { panel, box }
}

test('a PoE 2 base: evasion, requirements, top tiers and the uniques on it', async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  const tip = overlay.page.getByRole('tooltip')
  await expect(async () => {
    await box.fill('hunter hood')
    await panel.getByRole('button', { name: /^Hunter Hood/ }).first().hover({ timeout: 1000 })
    await expect(tip).toContainText('Requires: Level', { timeout: 2000 })
  }).toPass({ timeout: 20_000 })
  await expect(tip).toContainText('Evasion Rating: 158')
  await expect(tip).toContainText('Requires: Level 33, 48 Dex')
  await expect(tip).toContainText('Top tier needs')
  await expect(tip).toContainText('Resistances: item level 82')
  await expect(tip).toContainText('Elevore')
  // Its uniques are item names (v-item-tip), but the tooltip takes no pointer,
  // so it never opens a tooltip over itself.
  await expect(tip.locator('[data-item-tip]', { hasText: 'Elevore' })).toHaveCount(1)
  expect(await tip.evaluate(el => getComputedStyle(el).pointerEvents)).toBe('none')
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
  await expect(tip).toContainText('Requires: Level 72, 79 Dex, 79 Int')
  await overlay.snap('poe2 trap tooltip')
  expect(overlay.errors).toEqual([])
})

test('a 1.0 Legacy rune: its slot and bonded lines', async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  const tip = overlay.page.getByRole('tooltip')
  await expect(async () => {
    await box.fill("legacy of winter's bite")
    await panel.getByRole('button', { name: /Legacy of Winter's Bite/ }).first().hover({ timeout: 1000 })
    await expect(tip).toContainText('Treat Cold Damage as though it was Physical', { timeout: 2000 })
  }).toPass({ timeout: 20_000 })
  await expect(tip).toContainText('Bonded:')
  await expect(tip).toContainText('40% increased Freeze Buildup')
  await expect(tip).toContainText("Limited to: 1 Aldur's Legacy")
  // Its gear group is a tag with art before each line (tooltip colour pick 5C).
  await expect(tip.locator('[data-tip-tags]', { hasText: /^Daggers$/ })).toHaveCount(2)
  await overlay.snap('poe2 augment tooltip')
  // Its card (the first result's, shown beside the list): the same lines and the limit.
  await expect(panel.getByText("Limited to: 1 Aldur's Legacy", { exact: true })).toBeVisible()
  await overlay.snap('poe2 augment card')
  expect(overlay.errors).toEqual([])
})

test("a PoE 2 base listed more than once: each version's defences, the same on its card", async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  const tip = overlay.page.getByRole('tooltip')
  await expect(async () => {
    await box.fill('runemastered grasping mail')
    await panel.getByRole('button', { name: /Runemastered Grasping Mail/ }).first().hover({ timeout: 1000 })
    await expect(tip).toContainText('Requires: Level', { timeout: 2000 })
  }).toPass({ timeout: 20_000 })
  await expect(tip).toContainText('Armour: 421')
  await expect(tip).toContainText('Armour / Evasion Rating / Energy Shield: 136 / 124 / 38')
  await expect(panel.getByText('136 / 124 / 38')).toBeVisible()
  await overlay.snap('poe2 base versions tooltip')
  expect(overlay.errors).toEqual([])
})

// Conjurer Mantle showed no requirements or implicit, and its tiers read
// like rolls.
test('a PoE 2 body armour: requirements, its implicit, one top tier a line', async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  const tip = overlay.page.getByRole('tooltip')
  await expect(async () => {
    await box.fill('conjurer mantle')
    await panel.getByRole('button', { name: /^Conjurer Mantle/ }).first().hover({ timeout: 1000 })
    await expect(tip).toContainText('Requires: Level 70, 67 Str, 67 Int', { timeout: 2000 })
  }).toPass({ timeout: 20_000 })
  await expect(tip).toContainText('+(20-30) to Spirit')
  await expect(tip).toContainText('Chaos Res: item level 81')
  await expect(tip).not.toContainText('Best tiers need')
  await overlay.snap('poe2 base requirements tooltip')
  expect(overlay.errors).toEqual([])
})

test("a rune: its card has the tooltip's 1.0 numbers", async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  const tip = overlay.page.getByRole('tooltip')
  await expect(async () => {
    await box.fill('perfect body rune')
    await panel.getByRole('button', { name: /Perfect Body Rune/ }).first().hover({ timeout: 1000 })
    await expect(tip).toContainText('+90 to maximum Life', { timeout: 2000 })
  }).toPass({ timeout: 20_000 })
  // Its gear group is a tag with art before the line (tooltip colour pick 5C).
  await expect(tip.locator('[data-tip-tags]', { hasText: /^Armour$/ }).first()).toBeVisible()
  await expect(panel.getByText('Armour: +90 to maximum Life')).toBeVisible()
  await expect(panel.getByText('+75 to maximum Life')).toHaveCount(0)
  await overlay.snap('poe2 rune card and tooltip')
  expect(overlay.errors).toEqual([])
})
