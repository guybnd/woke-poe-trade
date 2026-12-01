// League mechanics in PoE 2: PoE 2's own mechanics on the rail, their prices
// and tips, and Ctrl+Space's card for one.
import { test, expect } from './harness'

const MECHANICS = {
  wmType: 'woke-mechanics',
  wmWants: 'show',
  wmFlags: ['invisible-on-blur'],
  anchor: { pos: 'tl', x: 2, y: 8 },
  tab: 'breach',
  expanded: true,
  autoSwitch: true,
  hidden: [],
  betrayalStars: [],
  betrayalOverrides: {},
  posChecked: true
}

test("PoE 2's league mechanics: its own list, prices and tips", async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', overlayActive: true, widgets: [MECHANICS] })
  const panel = overlay.widget('woke-mechanics')
  const rail = panel.getByRole('tablist')
  await expect(rail.getByRole('tab')).toHaveCount(6)
  await expect(rail.getByRole('tab', { name: /Trials|TRL/ })).toBeVisible()
  // PoE 1's mechanics aren't there.
  await expect(rail.getByRole('tab', { name: /Delve|DLV/ })).toHaveCount(0)
  await expect(panel.getByText(/Refined catalysts are worth many times/)).toBeVisible()
  await expect(panel.getByText(/Written for 3\.29/)).toHaveCount(0)
  await overlay.snap('poe2 mechanics breach')
  await rail.getByRole('tab', { name: /Delirium|DLR/ }).click()
  await expect(panel.getByText(/Ancient and Potent emotions/)).toBeVisible()
  await overlay.snap('poe2 mechanics delirium')
})

test("Ctrl+Space shows a PoE 2 mechanic's prices", async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', widgets: [{ ...MECHANICS, expanded: false, wmWants: 'hide' }] })
  const palette = overlay.widget('woke-search')
  const box = palette.getByRole('textbox', { name: 'Search', exact: true })
  await expect(async () => {
    if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
    await expect(box).toBeFocused({ timeout: 1000 })
  }).toPass({ timeout: 15_000 })
  await expect(async () => {
    await box.fill('breach prices')
    await expect(palette.getByText('Breach prices').first()).toBeVisible({ timeout: 1000 })
  }).toPass({ timeout: 20_000 })
  await overlay.snap('poe2 search breach prices')
})
