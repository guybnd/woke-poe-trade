// The no-app copy (WOKEPOET-861): the editor's No-app copy button writes the
// filter one Strictness looser to a file of its own, in PoE 1 (PoE 2 now runs the same editor); and in
// PoE 1 the dock card offers Rebuild when the saved file's prices are days old.
import fs from 'fs'
import os from 'os'
import path from 'path'
import { test, expect } from './harness'
import { lootFilter, openEditor } from './loot-filter-kit'

test.describe.configure({ mode: 'parallel' })

const MARK = '# WOKE-NO-APP-COPY'

test('PoE 1: No-app copy writes our filter one looser to its own file', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), sourceName: '', ownBase: true, reloadWhenSafe: false, neversink: { on: false, version: null, prevVersion: null, style: '', level: 3, latest: null, latestChanges: '', checkedAt: null }, presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  const button = page.locator('[data-filter-noapp]')
  await expect(button).toBeEnabled({ timeout: 20_000 })
  await expect(page.locator('[data-filter-noapp-info]')).toBeVisible()
  // Your Strictness unless you ask for looser (Guy: your filter as it is, by default).
  await overlay.snap('no-app copy button')
  await button.click()
  // Its Strictness, picked as you save it (Guy's pick C).
  await page.getByRole('menuitem', { name: 'One looser (Semi-strict)' }).click()
  const file = path.join(folder, 'Loot filter (offline).filter')
  await expect.poll(() => fs.existsSync(file), { timeout: 10_000 }).toBe(true)
  const text = fs.readFileSync(file, 'utf8')
  expect(text.startsWith(MARK)).toBe(true)
  expect(text).toContain('Semi-strict: one looser than your Strict')
  expect(text).toContain('#TYPE: 2-SEMI-STRICT')
  // Our own woke filter is untouched by it.
  expect(fs.existsSync(path.join(folder, 'Loot filter (woke).filter'))).toBe(false)
  await expect(page.locator('[data-filter-noapp-saved]')).toContainText('Loot filter (offline).filter')
  await overlay.snap('no-app copy saved')
})

test('PoE 1: a saved filter with prices 5 days old offers a rebuild', async ({ overlay, fakeApp }) => {
  // The dock card waits 30 s for prices to settle after a start.
  test.slow()
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  // An earlier save: the file is there, and the config says when its prices were from.
  fs.writeFileSync(path.join(folder, 'Loot filter (woke).filter'), '# WOKE-LOOT-FILTER-EDITOR\nShow\n')
  await overlay.boot({ widgets: [{ ...lootFilter(folder), wmFlags: ['invisible-on-blur'], sourceName: '', ownBase: true, reloadWhenSafe: false, savedExtraSig: 'x', savedPricesAt: Date.now() - 5 * 86400000, safetyNet: { on: false, minChaos: 20 }, presets: { currency: { on: true } } }] })
  fakeApp.focusGame(true)
  await overlay.pressHotkey(overlay.config.overlayKey)
  await expect(overlay.dockIcon('loot-filter')).toBeVisible({ timeout: 20_000 })
  const page = overlay.page
  const card = page.locator('[data-filter-prices-old]')
  await expect(async () => {
    await overlay.moveMouse(1000, 900)
    await overlay.hoverDockIcon('loot-filter')
    await expect(card).toBeVisible({ timeout: 2000 })
  }).toPass({ timeout: 60_000 })
  await expect(page.getByText(/Your filter's prices are 5 days old/)).toBeVisible()
  await expect(card.getByRole('button', { name: 'Other league' })).toBeVisible()
  await overlay.snap('prices 5 days old')
  const out = path.join(folder, 'Loot filter (woke).filter')
  await card.getByRole('button', { name: 'Rebuild' }).click()
  // The save writes the filter and stamps today's prices: the note goes.
  await expect.poll(() => fs.readFileSync(out, 'utf8').length, { timeout: 20_000 }).toBeGreaterThan(100)
  await expect(page.getByText(/Your filter's prices are 5 days old/)).toHaveCount(0, { timeout: 10_000 })
})
