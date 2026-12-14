// Quest item lookup in both games: the price check on a quest item shows its
// card (what it does, where it's from, quest and act) instead of "Unknown
// item", and Ctrl+Space finds quest items by name.
import { test, expect } from './harness'
import type { Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })

async function palette (overlay: Overlay, game: 'poe1' | 'poe2') {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game, widgets: [] })
  const panel = overlay.widget('woke-search')
  const box = panel.getByRole('textbox', { name: 'Search', exact: true })
  await expect(async () => {
    if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
    await expect(box).toBeFocused({ timeout: 1000 })
  }).toPass({ timeout: 15_000 })
  return { panel, box }
}

test('PoE 1 price check: Baleful Gem shows its quest and quest log', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('quest-items/baleful-gem.txt')
  const card = overlay.widget('price-check').locator('[data-quest-item-check]')
  await expect(card).toContainText('Act 2 · The Root of the Problem', { timeout: 20_000 })
  await expect(card).toContainText('Get the Baleful Gem from the Chamber of Sins')
  await expect(overlay.widget('price-check').getByText('Unknown item')).toHaveCount(0)
  await expect.poll(() => card.locator('img[src*="quest-art/poe1/baleful-gem"]').first().evaluate(el => (el as HTMLImageElement).naturalWidth)).toBeGreaterThan(0)
  await overlay.snap('poe1 quest item baleful gem')
  expect(overlay.errors).toEqual([])
})

test('PoE 2 price check: Sacrificial Heart says what it gives and where it drops', async ({ overlay }) => {
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem('quest-items/poe2-sacrificial-heart.txt')
  const card = overlay.widget('price-check').locator('[data-quest-item-check]')
  await expect(card).toContainText('Drops randomly from Vaal Goliaths in Utzaal and Aggorat.', { timeout: 20_000 })
  await expect(card).toContainText('Act 3')
  await expect(card).toContainText('two Weapon Set Passive Skill Points')
  await expect(overlay.widget('price-check').getByText('Unknown item')).toHaveCount(0)
  // The long Use and drop lines wrap; their labels show whole, not "U." / "Where fr...".
  for (const label of ['Use', 'Where from']) {
    const el = card.getByText(label, { exact: true })
    expect(await el.evaluate(e => e.scrollWidth <= e.clientWidth)).toBe(true)
  }
  await overlay.snap('poe2 quest item sacrificial heart')
  expect(overlay.errors).toEqual([])
})

for (const [game, query, name, line] of [
  ['poe1', 'baleful', 'Baleful Gem', 'The Root of the Problem'],
  ['poe2', 'sacrificial heart', 'Sacrificial Heart', 'Vaal Goliaths']
] as const) {
  test(`${game} Ctrl+Space: finds ${name} by name`, async ({ overlay }) => {
    const { panel, box } = await palette(overlay, game)
    await expect(async () => {
      await box.fill(query)
      await expect(panel.getByRole('button', { name: new RegExp(name) }).first()).toBeVisible({ timeout: 1000 })
    }).toPass({ timeout: 20_000 })
    await panel.getByRole('button', { name: new RegExp(name) }).first().click()
    await expect(panel.getByText(line).first()).toBeVisible()
    await overlay.snap(`${game} quest item search`)
  })
}
