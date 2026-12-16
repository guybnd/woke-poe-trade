// The Alt+F card's head (Guy 2026-12-16, WOKEPOET-1027): the item's art and
// name in its rarity's colour with its base under it, one rule path (no
// "Uniques › Uniques"), the (i) icons behind one switch in the title, a knob
// on the needle you drag for the price bias, and the Can be list's art.
import fs from 'fs'
import os from 'os'
import path from 'path'
import type { Locator } from '@playwright/test'
import { test, expect } from './harness'
import { lootFilter } from './loot-filter-kit'
import { poe2League, poe2Item, routePoe2 } from './poe2-world'
import type { Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })

const ownFilter = (folder: string) => ({ ...lootFilter(folder), sourceName: '', ownBase: true, reloadWhenSafe: false, presets: { currency: { on: true } } })
const STUDDED = 'Item Class: Belts\nRarity: Unique\nStudded Belt\n--------\nItem Level: 83\n--------\nUnidentified\n'

// The path reads each level once: no two crumbs side by side with one name.
async function crumbsOnce (card: Locator) {
  const names = (await card.locator('[data-currency-card-level]').allInnerTexts()).map(t => t.trim())
  names.forEach((n, i) => expect(n, `crumb ${i}: ${names.join(' › ')}`).not.toBe(names[i - 1]))
}

// The card's (i) icons hide until the title's switch is on; the title's own
// "?" (the window's keys) always shows.
async function helpSwitch (panel: Locator) {
  const body = panel.locator('[data-altf-icon]').locator('xpath=ancestor::div[contains(@class, "body")][1]')
  const info = body.locator('.w-info').first()
  const has = await info.count()
  if (has) await expect(info).toBeHidden()
  await panel.locator('[data-altf-help]').click()
  await expect(body).toHaveAttribute('data-altf-help-on', '')
  if (has) await expect(info).toBeVisible()
  await panel.locator('[data-altf-help]').click()
  await expect(body).not.toHaveAttribute('data-altf-help-on', '')
  if (has) await expect(info).toBeHidden()
}

test('Alt+F head in PoE 1: unique art, one path, help behind a switch', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  try {
    await overlay.boot({ widgets: [ownFilter(folder)] })
    await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
    await overlay.copyItem(STUDDED, 'Alt + F')
    const card = overlay.page.locator('[data-currency-card="Studded Belt"]')
    await expect(card).toBeVisible({ timeout: 15_000 })
    const panel = overlay.page.locator('[data-w-panel]').filter({ has: card }).first()
    await expect(panel.locator('[data-altf-icon]')).toBeVisible()
    await expect(panel.locator('[data-altf-name]')).toHaveText('Studded Belt')
    await crumbsOnce(card)
    // The Can be list: every row has its art's box, 28px (art isn't fetched in tests).
    const artCol = () => card.locator('[data-currency-card-uniques] label').first().evaluate(el => parseFloat(getComputedStyle(el).gridTemplateColumns.split(' ')[1]))
    await expect.poll(artCol).toBeGreaterThanOrEqual(26)
    await helpSwitch(panel)
    await overlay.snap('alt f head poe1 unique')
  } finally {
    fs.rmSync(folder, { recursive: true, force: true })
  }
})

test('Alt+F head in PoE 2: unique name over its base, art, help behind a switch', async ({ overlay, fakeApp }) => {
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
  const card = panel.locator('[data-currency-card]')
  if (await card.count()) await crumbsOnce(card)
  await helpSwitch(panel)
  await overlay.snap('alt f head poe2 unique')
})

// The rare card (Guy's D): an identified rare the Rare weights rules don't
// score still shows its base's rank, and a click changes it (Guy 2026-12-16:
// "D should definitely allow me to change the RANK").
async function rankFromRare (overlay: Overlay, itemName: string, shot: string) {
  const page = overlay.page
  const head = page.locator('[data-altf-name]')
  const score = page.locator('[data-score-card]')
  await expect(head.or(score)).toBeVisible({ timeout: 30_000 })
  // With the mod table loaded Rare weights scores an identified rare by its
  // mods: the Score card, whose rank row changes the base's rank.
  if (await score.isVisible()) {
    const pick = score.locator('[data-score-rank][aria-pressed="false"]').first()
    const key = await pick.getAttribute('data-score-rank')
    await pick.click()
    await expect(score.locator(`[data-score-rank="${key}"]`)).toHaveAttribute('aria-pressed', 'true')
    await overlay.snap(`${shot} (score card)`)
    return
  }
  const panel = page.locator('[data-w-panel]').filter({ has: head }).first()
  await expect(panel.locator('[data-weight-rank-unscored]')).toBeVisible()
  await expect(panel.locator('[data-altf-name]')).toHaveText(itemName)
  const lanes = panel.locator('[data-weight-rank-lane]')
  const other = lanes.and(page.locator('[aria-pressed="false"]')).first()
  const to = await other.getAttribute('data-weight-rank-lane')
  await other.click()
  await expect(panel.locator(`[data-weight-rank-lane="${to}"]`)).toHaveAttribute('aria-pressed', 'true')
  // The rule button opens on the conditions and the other rules for the base.
  await panel.locator('[data-altf-rule]').click()
  await expect(panel.locator('[data-altf-rule]')).toHaveAttribute('aria-expanded', 'true')
  await overlay.snap(shot)
}

const MACE = 'Item Class: One Hand Maces\nRarity: Rare\nHate Knell\nFlanged Mace\n--------\nOne Hand Mace\nPhysical Damage: 30-60\n--------\nRequirements:\nLevel: 47\nStr: 107\n--------\nItem Level: 84\n--------\n+20 to Strength\n'

test('Alt+F rare card in PoE 1: an identified rare changes its base rank', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  try {
    await overlay.boot({ widgets: [{ ...ownFilter(folder), presets: { currency: { on: true }, weights: { on: true } } }] })
    await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
    await overlay.copyItem(MACE, 'Alt + F')
    await rankFromRare(overlay, 'Hate Knell', 'alt f rare card poe1')
  } finally {
    fs.rmSync(folder, { recursive: true, force: true })
  }
})

test('Alt+F rare card in PoE 2: an identified rare changes its base rank', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F', fieldsGame: 'poe2', ownBase: true, presets: { currency: { on: true }, weights: { on: true } } }] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem(poe2Item('RareItem'), 'Alt + F')
  await rankFromRare(overlay, 'Oblivion Strike', 'alt f rare card poe2')
})
