// The Alt+F card's head (Guy 2026-12-16, WOKEPOET-1027): the item's art and
// name in its rarity's colour with its base under it. Then a rare's base rank
// from the card's step keys.
import fs from 'fs'
import { test, expect, tempDir } from './harness'
import { lootFilter } from './loot-filter-kit'
import { poe2League, poe2Item, routePoe2 } from './poe2-world'
import type { Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })

const ownFilter = (folder: string) => ({ ...lootFilter(folder), sourceName: '', ownBase: true, reloadWhenSafe: false, presets: { currency: { on: true } } })
const STUDDED = 'Item Class: Belts\nRarity: Unique\nStudded Belt\n--------\nItem Level: 83\n--------\nUnidentified\n'

test('Alt+F head in PoE 1: unique art', async ({ overlay, fakeApp }) => {
  const folder = tempDir('woke-filters-')
  try {
    await overlay.boot({ widgets: [ownFilter(folder)] })
    await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
    await overlay.copyItem(STUDDED, 'Alt + F')
    const card = overlay.page.locator('[data-altf-card="Studded Belt"]')
    await expect(card).toBeVisible({ timeout: 15_000 })
    const panel = overlay.page.locator('[data-w-panel]').filter({ has: card }).first()
    await expect(panel.locator('[data-altf-icon]')).toBeVisible()
    await expect(panel.locator('[data-altf-name]')).toHaveText('Studded Belt')
    await overlay.snap('alt f head poe1 unique')
  } finally {
    fs.rmSync(folder, { recursive: true, force: true })
  }
})

test('Alt+F head in PoE 2: unique name over its base, art', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F' }] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem(poe2Item('UniqueItem'), 'Alt + F')
  const name = overlay.page.locator('[data-altf-name]')
  await expect(name).toHaveText('The Eternal Spark', { timeout: 30_000 })
  const panel = overlay.page.locator('[data-w-panel]').filter({ has: name }).first()
  await expect(panel.locator('[data-altf-base]')).toHaveText('Crystal Focus')
  await expect(panel.locator('[data-altf-icon]')).toBeVisible()
  await overlay.snap('alt f head poe2 unique')
})

// Guy 2026-12-16: "D should definitely allow me to change the RANK". A step
// key ranks the rare's base for that step.
async function rankFromRare (overlay: Overlay, itemName: string, shot: string, scored = true) {
  const page = overlay.page
  await expect(page.locator('[data-altf-name]')).toHaveText(itemName, { timeout: 30_000 })
  const card = page.locator('[data-altf-card]')
  if (!scored) {
    // No mod table: no score to change, and Go to rule still opens its rule.
    await expect(card.locator('[data-altf-verdict]')).toBeVisible()
    await expect(card.locator('[data-altf-why]')).not.toContainText('points')
    await expect(page.locator('[data-altf-goto]')).toBeVisible()
    await overlay.snap(shot)
    return
  }
  await expect(card.locator('[data-altf-why]')).toContainText('points, shows from', { timeout: 30_000 })
  const key = card.locator('[data-card-key]:not([data-card-key="0"])[aria-pressed="false"]:enabled').first()
  const at = await key.getAttribute('data-card-key')
  await key.click()
  await expect(card.locator(`[data-card-key="${at}"]`)).toHaveAttribute('aria-pressed', 'true')
  await expect(page.locator('[data-filter-card-status]')).toContainText('Unsaved')
  await overlay.snap(shot)
}

const MACE = 'Item Class: One Hand Maces\nRarity: Rare\nHate Knell\nFlanged Mace\n--------\nOne Hand Mace\nPhysical Damage: 30-60\n--------\nRequirements:\nLevel: 47\nStr: 107\n--------\nItem Level: 84\n--------\n+20 to Strength\n'

for (const scored of [true, false]) test(`Alt+F rare card in PoE 1: an identified rare ${scored ? 'changes its base rank' : 'with no mod table'}`, async ({ overlay, fakeApp }) => {
  const folder = tempDir('woke-filters-')
  if (!scored) await overlay.page.route('**/affix-tiers.json*', route => route.fulfill({ json: {} }))
  try {
    await overlay.boot({ widgets: [{ ...ownFilter(folder), presets: { currency: { on: true }, weights: { on: true } } }] })
    await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
    await overlay.copyItem(MACE, 'Alt + F')
    await rankFromRare(overlay, 'Hate Knell', 'alt f rare card poe1', scored)
  } finally {
    fs.rmSync(folder, { recursive: true, force: true })
  }
})

// PoE 2 has no score for an identified rare: the plain rule shows it.
test('Alt+F rare card in PoE 2: an identified rare names its rule', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F', fieldsGame: 'poe2', ownBase: true, presets: { currency: { on: true }, weights: { on: true } } }] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem(poe2Item('RareItem'), 'Alt + F')
  await rankFromRare(overlay, 'Oblivion Strike', 'alt f rare card poe2', false)
  await expect(overlay.page.locator('[data-altf-why]')).toHaveText('Rule: Everything else › Rares.')
  await overlay.page.locator('[data-altf-goto]').click()
  await expect(overlay.page.getByRole('tab', { name: /^Gear/ })).toHaveAttribute('aria-selected', 'true')
})
