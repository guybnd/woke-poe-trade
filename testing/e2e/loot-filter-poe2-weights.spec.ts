// Bug hunt 2026-12-15, group B: PoE 2's rare weights as a player meets them.
// A new PoE 2 filter starts with Rare weights on, as PoE 1's does (3); its
// rows read PoE 2's own defaults, not PoE 1's (4); the Score card counts
// Large as the filter does at this Strictness (17: PoE 2 lifts it through
// Strict, PoE 1 never does).
import fs from 'fs'
import os from 'os'
import path from 'path'
import zlib from 'zlib'
import { test, expect, FIXTURES } from './harness'
import type { Overlay } from './harness'
import { lootFilter, openEditor } from './loot-filter-kit'
import { poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

const keys = { wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F' }
// Our own filter at Strict, the level held (no ladder by area level).
const strict = { ownBase: true, neversink: { on: false, version: null, prevVersion: null, style: '', level: 3, latest: null, latestChanges: '', checkedAt: null }, strictAuto: { on: false, paused: false } }

test('PoE 2 first start: Rare weights start on, at PoE 2\'s own defaults', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  // A config that only ran PoE 1 (no fieldsGame): PoE 2's first start gives it a fresh filter.
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [keys] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: 'Gear' }).click()
  const rares = page.locator('[data-equip-class="rares"]')
  await expect(rares).toContainText('On', { timeout: 20_000 })
  await rares.click()
  // 65 to 74 sits at PoE 2's default: not marked as moved from PoE 1's.
  const row = page.locator('[data-weight-row="i68"]')
  await expect(row).toBeVisible({ timeout: 20_000 })
  await expect(row).not.toHaveAttribute('title', /default/)
  await overlay.snap('PoE 2 first start, Rare gear on')
})

test('PoE 1 first start: Rare weights start on (unchanged)', async ({ overlay, fakeApp }) => {
  await overlay.boot({ widgets: [{ ...keys, ownBase: true, lootFresh: true }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: 'Gear' }).click()
  const rares = page.locator('[data-equip-class="rares"]')
  await expect(rares).toContainText('On', { timeout: 20_000 })
  await rares.click()
  const row = page.locator('[data-weight-row="i68"]')
  await expect(row).toBeVisible({ timeout: 20_000 })
  await expect(row).not.toHaveAttribute('title', /default/)
})

const largePts = (overlay: Overlay) => overlay.page.locator('[data-score-term="big"] > span').last()

test('PoE 2 Score card at Strict: Large counts nothing, as the filter has it', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ ...keys, fieldsGame: 'poe2', ...strict, presets: { currency: { on: true }, weights: { on: true } } }] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem(['Item Class: Body Armours', 'Rarity: Rare', 'Soldier Cuirass', '--------', 'Sockets: S S', '--------', 'Item Level: 80', '--------', 'Unidentified'].join('\n'), 'Alt + F')
  await expect(overlay.page.locator('[data-score-card]')).toBeVisible({ timeout: 30_000 })
  await expect(largePts(overlay)).toHaveText('0')
  await overlay.snap('PoE 2 score card, Large at Strict')
})

test('PoE 1 Score card at Strict: Large still counts', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/3-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { weights: { on: true } } }] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem(['Item Class: Body Armours', 'Rarity: Rare', 'Astral Plate', '--------', 'Sockets: R-R-R', '--------', 'Item Level: 84', '--------', 'Unidentified'].join('\n'), 'Alt + F')
  await expect(overlay.page.locator('[data-score-card]')).toBeVisible({ timeout: 30_000 })
  await expect(largePts(overlay)).toHaveText(/^-\d+$/)
})
