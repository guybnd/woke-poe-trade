// Alt+F on an identified rare, As unidentified (Guy's E, 2026-12-16,
// WOKEPOET-1030): the card's second tab tries the base as an unidentified
// drop. Setting the drop moves the score; the base rank is the player's.
// PoE 1 offers links and quality, PoE 2 an extra socket chip instead.
import fs from 'fs'
import os from 'os'
import path from 'path'
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { lootFilter } from './loot-filter-kit'
import { poe2League, poe2Item, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

const MACE = 'Item Class: One Hand Maces\nRarity: Rare\nHate Knell\nFlanged Mace\n--------\nOne Hand Mace\nPhysical Damage: 30-60\n--------\nRequirements:\nLevel: 47\nStr: 107\n--------\nItem Level: 84\n--------\n+20 to Strength\n'

async function tryUnid (overlay: Overlay, game: 'poe1' | 'poe2', shot: string) {
  const page = overlay.page
  const tabs = page.locator('[data-altf-tabs]')
  const score = page.locator('[data-score-card]')
  await expect(tabs.or(score)).toBeVisible({ timeout: 30_000 })
  // PoE 1 with the mod table: Rare weights scores this rare by its mods, on
  // the Score card (no tabs there). PoE 2 never scores identified mods.
  if (game === 'poe1' && await score.isVisible()) return false
  const panel = page.locator('[data-w-panel]').filter({ has: tabs }).first()
  await expect(panel.locator('[data-altf-tab="item"]')).toHaveAttribute('aria-selected', 'true')
  await panel.locator('[data-altf-tab="unid"]').click()
  const card = panel.locator('[data-rare-try]')
  await expect(card).toBeVisible()
  // The item's own verdict and keys wait on the other tab.
  await expect(panel.locator('[data-altf-rule]')).toHaveCount(0)
  const pts = async () => Number((await card.locator('[data-rare-try-pts]').innerText()).replace(/[^\d.-]/g, ''))
  const start = await pts()
  await card.locator('[data-rare-try-tier="5"]').click()
  await expect.poll(pts).toBeGreaterThan(start)
  if (game === 'poe1') {
    await expect(card.locator('[data-rare-try-links="6"]')).toBeVisible()
    await expect(card.locator('[data-rare-try-quality]')).toBeVisible()
    await expect(card.locator('[data-rare-try-mark="extraSocket"]')).toHaveCount(0)
  } else {
    await expect(card.locator('[data-rare-try-links="6"]')).toHaveCount(0)
    await expect(card.locator('[data-rare-try-quality]')).toHaveCount(0)
    await expect(card.locator('[data-rare-try-mark="influenced"]')).toHaveCount(0)
    const before = await pts()
    await card.locator('[data-rare-try-mark="extraSocket"]').click()
    await expect.poll(pts).toBeGreaterThan(before)
  }
  // The base rank: a lane click is the player's rank, and the score follows.
  const lane = card.locator('[data-rare-try-rank][aria-pressed="false"]').first()
  const key = await lane.getAttribute('data-rare-try-rank')
  await lane.click()
  await expect(card.locator(`[data-rare-try-rank="${key}"]`)).toHaveAttribute('aria-pressed', 'true')
  await expect(page.locator('[data-filter-card-status]')).toContainText('Unsaved')
  await overlay.snap(shot)
  // From this item puts the drop back; the rank stays.
  await card.locator('[data-rare-try-tier="0"]').click()
  await card.locator('[data-rare-try-reset]').click()
  await expect(card.locator(`[data-rare-try-rank="${key}"]`)).toHaveAttribute('aria-pressed', 'true')
  await panel.locator('[data-altf-tab="item"]').click()
  await expect(panel.locator('[data-altf-rule]')).toBeVisible()
  return true
}

test('Alt+F rare as unidentified in PoE 1: links, quality, the rank', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  try {
    await overlay.boot({ widgets: [{ ...lootFilter(folder), sourceName: '', ownBase: true, reloadWhenSafe: false, presets: { currency: { on: true }, weights: { on: true } } }] })
    await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
    await overlay.copyItem(MACE, 'Alt + F')
    await tryUnid(overlay, 'poe1', 'alt f rare as unidentified poe1')
  } finally {
    fs.rmSync(folder, { recursive: true, force: true })
  }
})

test('Alt+F rare as unidentified in PoE 2: an extra socket chip, no links', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F', fieldsGame: 'poe2', ownBase: true, presets: { currency: { on: true }, weights: { on: true } } }] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem(poe2Item('RareItem'), 'Alt + F')
  expect(await tryUnid(overlay, 'poe2', 'alt f rare as unidentified poe2')).toBe(true)
})
