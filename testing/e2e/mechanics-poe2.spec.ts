// League mechanics in PoE 2: PoE 2's own mechanics on the rail, their prices
// and tips, and Ctrl+Space's card for one.
import { test, expect } from './harness'
import { enter } from './poe2-world'
import { expectTabsClearOfRail } from './mechanics-clear'

const MECHANICS = {
  wmType: 'woke-mechanics',
  wmWants: 'show',
  wmFlags: ['invisible-on-blur'],
  // The old default spot, under the tool rail: the config fix-up moves it.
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
  await expect(rail.getByRole('tab')).toHaveCount(7)
  await expect(rail.getByRole('tab', { name: /Trials|TRL/ })).toBeVisible()
  // PoE 1's mechanics aren't there.
  await expect(rail.getByRole('tab', { name: /Delve|DLV/ })).toHaveCount(0)
  await expect(panel.getByText(/Refined catalysts are worth many times/)).toBeVisible()
  await expect(panel.getByText(/Written for 3\.29/)).toHaveCount(0)
  // A saved panel on the old default spot moves clear of the tool rail.
  await expectTabsClearOfRail(overlay)
  await overlay.snap('poe2 mechanics breach')
  await rail.getByRole('tab', { name: /Delirium|DLR/ }).click()
  await expect(panel.getByText(/Ancient and Potent emotions/)).toBeVisible()
  await overlay.snap('poe2 mechanics delirium')
})

test('A fresh PoE 2 League mechanics panel opens clear of the tool rail at 1920x1080', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', widgets: [{ wmType: 'woke-mechanics' }], overlayActive: true })
  await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
  await overlay.page.getByRole('button', { name: /League mechanics/ }).first().click()
  await expectTabsClearOfRail(overlay)
})

test("A fresh PoE 2 window opens on Breach, not the league's Conquerors card", async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  // A new widget's tab is PoE 1's first ('delve'), unknown in PoE 2.
  await overlay.boot({ game: 'poe2', overlayActive: true, widgets: [{ ...MECHANICS, tab: 'delve' }] })
  const panel = overlay.widget('woke-mechanics')
  await expect(panel.getByText(/Refined catalysts are worth many times/)).toBeVisible({ timeout: 20_000 })
  await expect(panel.getByText(/Mark of Silas puts a Bloodmoon/)).toHaveCount(0)
})

test("PoE 2's Conquerors league: a castle switches to its card, priced once poe.ninja lists its items", async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', overlayActive: true, widgets: [MECHANICS] })
  const panel = overlay.widget('woke-mechanics')
  await expect(panel.getByText(/Refined catalysts are worth many times/)).toBeVisible()
  // Rathmire Castle, an Atlas castle (Conquerors_* in the area table).
  await overlay.log(enter('Conquerors_Castle_Ezomyte', 'Rathmire Castle', 80))
  await expect(panel.getByText(/Mark of Silas puts a Bloodmoon on a castle/)).toBeVisible({ timeout: 20_000 })
  await expect(panel.getByText('Forgemark metals, hides and gold')).toBeVisible()
  await expect(panel.getByText('Bloodvials')).toBeVisible()
  await overlay.snap('poe2 mechanics conquerors')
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
