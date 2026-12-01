// PoE 2's Map mods Juice tab (map-mods/poe2/Poe2Juice.vue): a goal chip lists
// the tablet mods that give it and the waystone mods that add the same reward.
import { test, expect } from './harness'

test.describe.configure({ mode: 'parallel' })

test('Juice tab: a goal lists its tablet and waystone mods, and the goal is kept', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', overlayActive: true, widgets: [{ wmType: 'woke-map-mods', wmWants: 'show' }] })
  const panel = overlay.widget('woke-map-mods')

  await panel.getByRole('tab', { name: /^Juice/ }).click()
  const juice = panel.getByTestId('poe2-juice')
  await expect(juice).toBeVisible()
  // Item rarity by default: its tablet mod and a waystone mod that adds rarity.
  const goals = juice.getByTestId('poe2-juice-goals')
  await expect(juice.locator('[data-poe2-juice-tablet]').filter({ hasText: 'increased Rarity of Items found in Map' }).first()).toBeVisible()
  await expect(juice.locator('[data-poe2-juice-waystone]').first()).toBeVisible()
  await overlay.snap('poe2 map mods juice rarity')

  await goals.getByText('Breach', { exact: true }).click()
  const breach = juice.locator('[data-poe2-juice-tablet]')
  await expect(breach.first()).toBeVisible()
  await expect(breach.first()).toContainText('Breach')
  // A league mechanic has no waystone reward.
  await expect(juice.locator('[data-poe2-juice-waystone]')).toHaveCount(0)

  // A rating made here is the Waystones tab's own: it stays after a tab switch.
  await goals.getByText('Pack size', { exact: true }).click()
  const row = juice.locator('[data-poe2-juice-waystone]').first()
  const chip = row.locator('[data-map-rate]')
  const before = await chip.innerText()
  await chip.click()
  await expect(chip).not.toHaveText(before)
  const after = await chip.innerText()

  await panel.getByRole('tab', { name: /^Waystones/ }).click()
  await expect(panel.getByTestId('poe2-map-mods')).toBeVisible()
  await panel.getByRole('tab', { name: /^Juice/ }).click()
  await expect(juice.locator('[data-poe2-juice-waystone]').first().locator('[data-map-rate]')).toHaveText(after)
})

test('What\'s new Show me opens Map mods on the Juice tab', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', overlayActive: true, whatsNew: ['map-mods-juice-poe2'] })
  const icon = overlay.dockIcon('whats-new')
  await icon.click()
  await overlay.page.mouse.move(5, 5)
  await icon.locator('[data-whats-new-line]').getByRole('button', { name: 'Show me' }).click()
  await expect(overlay.page.getByRole('tab', { name: 'Juice', selected: true }).first()).toBeVisible()
  await expect(overlay.page.getByTestId('poe2-juice')).toBeVisible()
})
