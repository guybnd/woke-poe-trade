// League mechanics in PoE 2: PoE 2's own mechanics on the rail, their prices
// and tips, and Ctrl+Space's card for one.
import fs from 'fs'
import { fileURLToPath } from 'url'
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

// poe.ninja's real 1.0 replies (12 Dec 2026): its Abyss category holds only the
// bones; the Abyss omens are filed under Ritual with every other omen.
const NINJA_1_0: Record<string, string> = {
  Abyss: fs.readFileSync(fileURLToPath(new URL('../fixtures/http/poe.ninja/poe2/1.0-abyss.json', import.meta.url)), 'utf8'),
  Ritual: fs.readFileSync(fileURLToPath(new URL('../fixtures/http/poe.ninja/poe2/1.0-ritual.json', import.meta.url)), 'utf8')
}

test("PoE 2's Abyss card shows the Abyss omens and every group, not only the bones", async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  const empty = JSON.stringify({ core: JSON.parse(NINJA_1_0.Abyss).core, items: [], lines: [] })
  await overlay.page.route('**/poe.ninja/poe2/api/economy/exchange/current/overview*', route => {
    const type = new URL(route.request().url()).searchParams.get('type') ?? ''
    return route.fulfill({ contentType: 'application/json', body: NINJA_1_0[type] ?? empty })
  })
  await overlay.page.route('**/poe.ninja/poe2/api/economy/stash/current/item/overview*', route => route.fulfill({ json: { core: JSON.parse(NINJA_1_0.Abyss).core, lines: [] } }))
  await overlay.boot({ game: 'poe2', widgets: [{ wmType: 'woke-mechanics' }] })
  await overlay.log(enter('MapAbyss_NoBoss', 'Abyssal Depths', 79))
  const icon = overlay.dockIcon('mechanics')
  await expect(icon).toBeVisible({ timeout: 20_000 })
  const body = overlay.page.locator('body')
  await expect(async () => {
    await overlay.hoverDockIcon('mechanics')
    await expect(overlay.page.getByText('Omen of Light').first()).toBeVisible({ timeout: 2000 })
  }).toPass({ timeout: 30_000 })
  // Omens first (Omen of Light is the priciest Abyss drop), then the bones.
  await expect(body).toContainText('Best: Omen of Light')
  for (const name of ['Omen of Abyssal Echoes', 'Omen of Sinistral Necromancy', 'Preserved Cranium', 'Preserved Collarbone', 'Preserved Jawbone']) {
    await expect(body).toContainText(name)
  }
  for (const label of ['Omens', 'Bones']) await expect(overlay.page.locator('.w-group-label', { hasText: label }).first()).toBeVisible()
  // poe.ninja prices no gazes and no Kulemak's Invitation yet: those groups stay off the card.
  await expect(body).not.toContainText('poe.ninja has no prices for these')
  // Not an Abyss omen: Ritual's own.
  await expect(body).not.toContainText('Omen of Greater Exaltation')
  await overlay.snap('poe2 abyss card')
})
