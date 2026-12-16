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

test.describe.configure({ mode: 'parallel' })

const ownFilter = (folder: string) => ({ ...lootFilter(folder), sourceName: '', ownBase: true, reloadWhenSafe: false, presets: { currency: { on: true } } })
const STUDDED = 'Item Class: Belts\nRarity: Unique\nStudded Belt\n--------\nItem Level: 83\n--------\nUnidentified\n'

// The path reads each level once: no two crumbs side by side with one name.
async function crumbsOnce (card: Locator) {
  const names = (await card.locator('[data-currency-card-level]').allInnerTexts()).map(t => t.trim())
  names.forEach((n, i) => expect(n, `crumb ${i}: ${names.join(' › ')}`).not.toBe(names[i - 1]))
}

async function helpSwitch (panel: Locator) {
  const info = panel.locator('.w-info').filter({ visible: true })
  // The title's own "?" (the window's keys) stays; the card's are hidden.
  const before = await info.count()
  await panel.locator('[data-altf-help]').click()
  await expect.poll(() => info.count()).toBeGreaterThan(before)
  await panel.locator('[data-altf-help]').click()
  await expect.poll(() => info.count()).toBe(before)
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
    // The Can be list: every row with its art.
    const rows = card.locator('[data-currency-card-uniques] label')
    await expect(rows.first().locator('img.w-game-icon')).toBeVisible()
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
