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
  // A wager has no chip, only its Trade-off tag.
  const wager = trials.locator('[data-poe2-trial-chaos][data-trial-key^="chaos:Wager"]').first()
  await expect(wager.locator('[data-trial-rate]')).toHaveCount(0)
  await expect(wager).toContainText('Trade-off')
  await overlay.snap('poe2 map mods trials')

  // Reduced Resistances is deadly by default; rate it Mild.
  await trials.getByRole('searchbox').fill('reduced resist')
  const row = trials.locator('[data-trial-key="chaos:Reduced Resistances"]')
  await expect(row).toHaveCount(1)
  await expect(trials.locator('[data-poe2-trial-chaos]')).toHaveCount(1)
  // One chip per row: it shows the default (no gold mark), and a click steps to
  // the next rating, which is then yours.
  const chip = row.getByRole('button', { name: /^Rating:/ })
  await expect(chip).toHaveCount(1)
  await expect(chip).toHaveAttribute('data-trial-rate', 'Deadly')
  await expect(chip).not.toHaveAttribute('data-trial-own', '')
  await expect(chip).toHaveAttribute('title', /the default rating/)
  await chip.click()
  await expect(chip).toHaveAttribute('data-trial-rate', 'Mild')
  await expect(chip).toHaveAttribute('data-trial-own', '')
  await expect(chip).toHaveAttribute('title', /your rating/)
  await chip.click()
  await expect(chip).toHaveAttribute('data-trial-rate', 'Care')

  // Kept after leaving the tab and coming back; the tab counts your ratings.
  await panel.getByRole('tab', { name: /^Waystones/ }).click()
  await expect(panel.getByTestId('poe2-map-mods')).toBeVisible()
  await expect(panel.getByRole('tab', { name: /^Trials/ })).toHaveText(/Trials\s*1$/)
  await panel.getByRole('tab', { name: /^Trials/ }).click()
  await trials.getByRole('searchbox').fill('reduced resist')
  const kept = trials.locator('[data-trial-key="chaos:Reduced Resistances"]').getByRole('button', { name: /^Rating:/ })
  await expect(kept).toHaveAttribute('data-trial-rate', 'Care')

  // Right-click picks one, or goes back to the default.
  await kept.click({ button: 'right' })
  await overlay.page.getByRole('menuitem', { name: 'Deadly', exact: true }).click()
  await expect(kept).toHaveAttribute('data-trial-rate', 'Deadly')
  await expect(kept).toHaveAttribute('title', /your rating/)
  await kept.click({ button: 'right' })
  await overlay.page.getByRole('menuitem', { name: /^Default/ }).click()
  await expect(kept).toHaveAttribute('data-trial-rate', 'Deadly')
  await expect(kept).toHaveAttribute('title', /the default rating/)
  await expect(kept).not.toHaveAttribute('data-trial-own', '')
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
