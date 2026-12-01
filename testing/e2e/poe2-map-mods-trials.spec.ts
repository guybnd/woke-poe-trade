// PoE 2's Map mods Trials tab (map-mods/poe2/Poe2Trials.vue): each Trial of
// Chaos modifier and Sekhemas affliction with a Mild / Care / Deadly rating;
// the player's pick is kept.
import { test, expect } from './harness'

test.describe.configure({ mode: 'parallel' })

test('Trials tab: rate a modifier and the rating sticks', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', overlayActive: true, widgets: [{ wmType: 'woke-map-mods', wmWants: 'show' }] })
  const panel = overlay.widget('woke-map-mods')

  await panel.getByRole('tab', { name: /^Trials/ }).click()
  const trials = panel.getByTestId('poe2-trials')
  await expect(trials).toBeVisible()
  await expect(trials.locator('[data-poe2-trial-chaos]').first()).toBeVisible()
  await expect(trials.locator('[data-poe2-trial-sekhemas]').first()).toBeVisible()
  // A wager has no chips, only its Trade-off tag.
  const wager = trials.locator('[data-poe2-trial-chaos][data-trial-key^="chaos:Wager"]').first()
  await expect(wager.locator('[data-trial-rate]')).toHaveCount(0)
  await expect(wager).toContainText('Trade-off')
  await overlay.snap('poe2 map mods trials')

  // Reduced Resistances is deadly by default; rate it Mild.
  await trials.getByRole('searchbox').fill('reduced resist')
  const row = trials.locator('[data-trial-key="chaos:Reduced Resistances"]')
  await expect(row).toHaveCount(1)
  await expect(trials.locator('[data-poe2-trial-chaos]')).toHaveCount(1)
  await expect(row.locator('[data-trial-rate="Deadly"]')).toHaveAttribute('aria-pressed', 'true')
  await row.locator('[data-trial-rate="Mild"]').click()
  await expect(row.locator('[data-trial-rate="Mild"]')).toHaveAttribute('aria-pressed', 'true')
  await expect(row.locator('[data-trial-rate="Deadly"]')).toHaveAttribute('aria-pressed', 'false')

  // Kept after leaving the tab and coming back.
  await panel.getByRole('tab', { name: /^Waystones/ }).click()
  await expect(panel.getByTestId('poe2-map-mods')).toBeVisible()
  await panel.getByRole('tab', { name: /^Trials/ }).click()
  await trials.getByRole('searchbox').fill('reduced resist')
  const kept = trials.locator('[data-trial-key="chaos:Reduced Resistances"]')
  await expect(kept.locator('[data-trial-rate="Mild"]')).toHaveAttribute('aria-pressed', 'true')

  // Clicking your own rating again goes back to the default.
  await kept.locator('[data-trial-rate="Mild"]').click()
  await expect(kept.locator('[data-trial-rate="Deadly"]')).toHaveAttribute('aria-pressed', 'true')
  await expect(kept.locator('[data-trial-rate="Deadly"]')).toHaveAttribute('title', /the default rating/)
  // Picking the default saves it too (for every tier); clicking it again clears it.
  await kept.locator('[data-trial-rate="Deadly"]').click()
  await expect(kept.locator('[data-trial-rate="Deadly"]')).toHaveAttribute('title', /your rating/)
  await kept.locator('[data-trial-rate="Deadly"]').click()
  await expect(kept.locator('[data-trial-rate="Deadly"]')).toHaveAttribute('title', /the default rating/)
})

test('What\'s new Show me opens Map mods on the Trials tab', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', overlayActive: true, whatsNew: ['map-mods-trials-poe2'] })
  const icon = overlay.dockIcon('whats-new')
  await icon.click()
  await overlay.page.mouse.move(5, 5)
  await icon.locator('[data-whats-new-line]').getByRole('button', { name: 'Show me' }).click()
  await expect(overlay.page.getByRole('tab', { name: 'Trials', selected: true }).first()).toBeVisible()
  await expect(overlay.page.getByTestId('poe2-trials')).toBeVisible()
})
