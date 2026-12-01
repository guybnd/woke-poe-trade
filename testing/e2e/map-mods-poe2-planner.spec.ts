// PoE 2 Map mods: the Planner tab lists the waystone mods that add a reward,
// and builds a stash search and a trade search for waystones with enough of them.
import { test, expect } from './harness'

test('the PoE 2 Planner picks waystone mods by reward and builds the searches', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', overlayActive: true, widgets: [{ wmType: 'woke-map-mods', wmWants: 'show' }] })
  const panel = overlay.widget('woke-map-mods')
  await panel.getByRole('tab', { name: /^Planner/ }).click()
  const planner = panel.getByTestId('poe2-map-planner')
  await expect(planner).toBeVisible()
  // Item Rarity first: its mods, each with what it adds.
  const rows = planner.locator('[data-poe2-plan-row]')
  await expect(rows.first()).toBeVisible()
  expect(await rows.count()).toBeGreaterThan(2)
  // 2 of the ticked mods by default: a stash search fits.
  const stash = planner.getByTestId('poe2-planner-search').locator('code')
  await expect(stash).toContainText('|')
  await expect(planner.getByTestId('poe2-planner-trade').getByRole('button', { name: 'Search trade' })).toBeEnabled()
  await overlay.snap('poe2 planner rarity')

  // Another reward, and an untick: the unticked mod is avoided.
  await planner.getByText('Pack Size', { exact: true }).first().click()
  await rows.first().getByRole('checkbox').click()
  await expect(stash).toContainText('"!')
  await overlay.snap('poe2 planner pack')
})
