// PoE 2's Map mods presets (WOKEPOET-865): a build weakness chip rates all its
// waystone mods at once, Care then Bad then off, as PoE 1's presets do.
import { test, expect } from './harness'

test.describe.configure({ mode: 'parallel' })

test('Waystones tab: a preset chip rates its mods together', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', overlayActive: true, widgets: [{ wmType: 'woke-map-mods', wmWants: 'show' }] })
  const panel = overlay.widget('woke-map-mods')
  const presets = panel.getByTestId('poe2-waystone-presets')
  await expect(presets).toBeVisible()
  // Folded: only the fresh profile's two Care presets, and the rest behind +N.
  await expect(presets.getByRole('button', { name: 'Max res down' })).toBeVisible()
  await expect(presets.getByRole('button', { name: 'Less recovery' })).toBeVisible()
  await expect(presets.getByRole('button', { name: 'Cursed' })).toHaveCount(0)
  await overlay.snap('poe2 map mods presets folded')

  await presets.getByRole('button', { name: /^Presets/ }).click()
  const cursed = presets.getByRole('button', { name: 'Cursed' })
  await cursed.click()
  await cursed.click()
  // Bad: all three curse mods sit under Bad in the list.
  const list = panel.getByTestId('poe2-map-mods')
  await expect(list.getByText(/^Bad · \d+/)).toBeVisible()
  for (const curse of ['Enfeeble', 'Temporal Chains', 'Elemental Weakness']) {
    await expect(list.locator('[data-poe2-mod]').filter({ hasText: `Players are periodically Cursed with ${curse}` })).toBeVisible()
  }
  await overlay.snap('poe2 map mods presets cursed bad')
  // A third click takes them out.
  await cursed.click()
  await expect(list.getByText(/^Bad · \d+/)).toHaveCount(0)
})
