// League mechanics in PoE 2: PoE 2's own mechanics on the rail, their prices
// and tips, and Ctrl+Space's card for one.
import fs from 'fs'
import { fileURLToPath } from 'url'
import { test, expect } from './harness'
import { enter, poe2League, routePoe2 } from './poe2-world'
import { expectTabsClearOfRail } from './mechanics-clear'
import type { Locator } from '@playwright/test'

// Rules of thumb starts folded to its heading: open it to read the tips.
async function openTips (panel: Locator) {
  const head = panel.getByRole('button', { name: /Rules of thumb/ })
  if (await head.getAttribute('aria-expanded', { timeout: 20_000 }) !== 'true') await head.click()
}

const MECHANICS = {
  wmType: 'woke-mechanics',
  wmWants: 'show',
  wmFlags: ['invisible-on-blur'],
  anchor: { pos: 'tl', x: 20, y: 12 },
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
  const rail = panel.locator('[data-mech-rail]')
  await expect(rail.getByRole('tab')).toHaveCount(8)
  await expect(rail.getByRole('tab', { name: /Trials|TRL/ })).toBeVisible()
  // PoE 1's mechanics aren't there.
  await expect(rail.getByRole('tab', { name: /Delve|DLV/ })).toHaveCount(0)
  // Each mechanic is a bag slot with its art, not a three-letter code; the name is its tip.
  await expect(rail.getByRole('tab', { name: 'Breach' })).toHaveText('')
  await expect(rail.getByRole('tab', { name: 'Breach' })).toHaveAttribute('title', 'Breach')
  await openTips(panel)
  await expect(panel.getByText(/Don't hoard Wombgifts/)).toBeVisible()
  // PoE 1's guide version chip isn't on PoE 2's tips.
  await expect(panel.locator('[data-guide-version]')).toHaveCount(0)
  await overlay.snap('poe2 mechanics breach')
  await rail.getByRole('tab', { name: /Delirium|DLR/ }).click()
  await expect(panel.getByText(/Potent ones need area level 65/)).toBeVisible()
  await overlay.snap('poe2 mechanics delirium')
  await rail.getByRole('tab', { name: 'Ritual' }).click()
  await expect(panel.getByText(/Keep enough tribute back when you reroll/)).toBeVisible()
  await overlay.snap('poe2 mechanics ritual')
  // A mechanic with no tips has no Rules of thumb heading either.
  await rail.getByRole('tab', { name: 'Trials' }).click()
  await expect(panel.getByText('Rules of thumb')).toHaveCount(0)
  await overlay.snap('poe2 mechanics trials')
})

test('A fresh PoE 2 League mechanics panel opens clear of the tool rail at 1920x1080', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', widgets: [{ wmType: 'woke-mechanics' }], overlayActive: true })
  await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
  await overlay.page.locator('[data-w-popup]').getByRole('button', { name: /League mechanics/ }).first().click()
  await expectTabsClearOfRail(overlay)
})

test("A fresh PoE 2 window opens on Breach, not the league's Conquerors card", async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  // A new widget's tab is PoE 1's first ('delve'), unknown in PoE 2.
  await overlay.boot({ game: 'poe2', overlayActive: true, widgets: [{ ...MECHANICS, tab: 'delve' }] })
  const panel = overlay.widget('woke-mechanics')
  await openTips(panel)
  await expect(panel.getByText(/Don't hoard Wombgifts/)).toBeVisible({ timeout: 20_000 })
  await expect(panel.getByText(/Enemy armies often scale/)).toHaveCount(0)
})

test("PoE 2's Conquerors league: a castle switches to its card, priced once poe.ninja lists its items", async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', overlayActive: true, widgets: [MECHANICS] })
  const panel = overlay.widget('woke-mechanics')
  await openTips(panel)
  await expect(panel.getByText(/Don't hoard Wombgifts/)).toBeVisible()
  // Rathmire Castle, an Atlas castle (Conquerors_* in the area table).
  await overlay.log(enter('Conquerors_Castle_Ezomyte', 'Rathmire Castle', 80))
  await expect(panel.getByText(/Enemy armies often scale/)).toBeVisible({ timeout: 20_000 })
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

// poe.ninja's real 1.0 replies: its Abyss category holds only the bones; the
// Abyss omens are filed under Ritual with every other omen.
const NINJA_1_0: Record<string, string> = {
  Abyss: fs.readFileSync(fileURLToPath(new URL('../fixtures/http/poe.ninja/poe2/1.0-abyss.json', import.meta.url)), 'utf8'),
  Ritual: fs.readFileSync(fileURLToPath(new URL('../fixtures/http/poe.ninja/poe2/1.0-ritual.json', import.meta.url)), 'utf8')
}

test("PoE 2's Abyss card shows the Abyss omens and every group, not only the bones", async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  // PoE 2's world (its league, poe.ninja's Currency), with poe.ninja's real Abyss and Ritual replies on top.
  await routePoe2(overlay)
  await overlay.page.route('**/poe.ninja/poe2/api/economy/exchange/current/overview*', route => {
    const type = new URL(route.request().url()).searchParams.get('type') ?? ''
    return NINJA_1_0[type] ? route.fulfill({ contentType: 'application/json', body: NINJA_1_0[type] }) : route.fallback()
  })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-mechanics' }] })
  await overlay.log(enter('Abyss_Depths1', 'Abyssal Depths', 79))
  const icon = overlay.dockIcon('mechanics')
  await expect(icon).toBeVisible({ timeout: 20_000 })
  const body = overlay.page.locator('body')
  await expect(async () => {
    await overlay.hoverDockIcon('mechanics')
    await expect(overlay.page.getByText('Omen of Light').first()).toBeVisible({ timeout: 2000 })
  }).toPass({ timeout: 30_000 })
  // Omens first (Omen of Light is the priciest Abyss drop, tagged best), then the bones.
  await expect(overlay.page.locator('.w-row', { has: overlay.page.locator('[data-rank="best"]') }).first()).toContainText('Omen of Light')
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
