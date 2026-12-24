// The no-app copy: the editor's No-app copy button writes the filter one Strictness looser to a file
// of its own, in PoE 1 (PoE 2 now runs the same editor); and in PoE 1 the dock card offers Rebuild
// when the saved file's prices are days old.
import fs from 'fs'
import path from 'path'
import { test, expect, tempDir } from './harness'
import { lootFilter, openEditor } from './loot-filter-kit'

test.describe.configure({ mode: 'parallel' })

const MARK = '# WOKE-NO-APP-COPY'

test('PoE 1: No-app copy writes our filter one looser to its own file', async ({ overlay, fakeApp }) => {
  const folder = tempDir('woke-filters-')
  await overlay.boot({ widgets: [{ ...lootFilter(folder), sourceName: '', ownBase: true, reloadWhenSafe: false, neversink: { on: false, version: null, prevVersion: null, style: '', level: 3, latest: null, latestChanges: '', checkedAt: null }, presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  const button = page.locator('[data-filter-noapp]')
  await expect(button).toBeEnabled({ timeout: 20_000 })
  await expect(page.locator('[data-filter-noapp-info]')).toBeVisible()
  // Your Strictness unless you ask for looser (your filter as it is, by default).
  await overlay.snap('no-app copy button')
  await button.click()
  // Its Strictness, picked as you save it.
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
  const folder = tempDir('woke-filters-')
  const out = path.join(folder, 'Loot filter (woke).filter')
  fs.writeFileSync(out, '# WOKE-LOOT-FILTER-EDITOR\nShow\n')
  await overlay.boot({ widgets: [{ ...lootFilter(folder), wmFlags: ['invisible-on-blur'], sourceName: '', ownBase: true, reloadWhenSafe: false, savedExtraSig: 'x', presets: { currency: { on: true } } }] })
  // An earlier save: the app writes the file by itself, then five days pass.
  const saved = () => fakeApp.readConfig().widgets.find((w: { wmType: string }) => w.wmType === 'woke-loot-filter')
  await expect.poll(() => fs.readFileSync(out, 'utf8').length, { timeout: 60_000 }).toBeGreaterThan(100)
  await expect.poll(async () => {
    // Settings reach the disk as the overlay loses focus.
    await overlay.page.evaluate(() => { window.dispatchEvent(new Event('blur')) })
    return saved().savedPricesAt ?? 0
  }, { timeout: 30_000 }).toBeGreaterThan(0)
  await fakeApp.settled(2000)
  const later = fakeApp.readConfig()
  const then = later.widgets.find((w: { wmType: string }) => w.wmType === 'woke-loot-filter')
  then.savedPricesAt = Date.now() - 5 * 86400000
  // Without this the app may write the file again before the note can show.
  delete then.savedExtraSig
  await fakeApp.writeConfig(later)
  fakeApp.clearReceived()
  await overlay.page.reload()
  await fakeApp.waitForReceived('CLIENT->MAIN::update-host-config', undefined, 20_000)
  fakeApp.focusGame(true)
  await overlay.pressHotkey(overlay.config.overlayKey)
  await expect(overlay.dockIcon('loot-filter')).toBeVisible({ timeout: 20_000 })
  const page = overlay.page
  const card = page.locator('[data-filter-prices-old]')
  await expect(async () => {
    await overlay.moveMouse(300, 500)
    await overlay.hoverDockIcon('loot-filter')
    await expect(card).toBeVisible({ timeout: 2000 })
  }).toPass({ timeout: 60_000 })
  await expect(page.getByText(/Your filter's prices are 5 days old/)).toBeVisible()
  await expect(card.getByRole('button', { name: 'Other league' })).toBeVisible()
  await overlay.snap('prices 5 days old')
  await card.getByRole('button', { name: 'Rebuild' }).click()
  // The save stamps today's prices: the note goes.
  await expect(page.getByText(/Your filter's prices are 5 days old/)).toHaveCount(0, { timeout: 10_000 })
})
