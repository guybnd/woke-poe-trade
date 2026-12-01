// PoE 2's loot filter in shadow mode (WOKEPOET-853): NeverSink's PoE 2 filter
// from the app's cache (no GitHub), our own filter judged beside it, and the
// editor's Shadow page listing where they disagree.
import fs from 'fs'
import os from 'os'
import path from 'path'
import zlib from 'zlib'
import { test, expect, FIXTURES } from './harness'
import { lootFilter, openEditor } from './loot-filter-kit'

const VERSION = '0.10.4a'

test("PoE 2 Shadow page: every item judged by both filters, marks stick", async ({ overlay, fakeApp }) => {
  test.slow()
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  // NeverSink's Strict file where main's cache keeps it.
  const userData = path.dirname(path.dirname(fakeApp.configPath()))
  const cache = path.join(userData, 'woke', 'neversink-poe2', VERSION, 'DEFAULT')
  fs.mkdirSync(cache, { recursive: true })
  fs.writeFileSync(path.join(cache, '3-STRICT.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink2/3-STRICT.filter.gz'))))
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  await overlay.boot({
    game: 'poe2',
    widgets: [{
      ...lootFilter(folder),
      poe2Loot: { ns: { version: VERSION, style: '', level: 3, latest: VERSION, checkedAt: Date.now() }, vis: {}, moves: [], output: 'NeverSink 2 (woke).filter', savedSig: null }
    }]
  })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  const editor = page.locator('[data-loot2-editor]')
  await expect(editor.locator('[data-loot2-class="currency"]')).toBeVisible({ timeout: 20_000 })
  await editor.locator('[data-loot2-class="shadow"]').click()
  const shadow = page.locator('[data-loot2-shadow]')
  await expect(shadow.locator('[data-shadow-checklist]')).toContainText('0 of 7 days of play logged')
  // Nothing checked in game yet: the In game list says how to fill it.
  await expect(shadow.getByText(/Price check or Alt\+F items in game/)).toBeVisible()
  // Every item: the sweep judges every PoE 2 item with both filters.
  await shadow.locator('[data-shadow-source]').getByText('Every item').click()
  const rows = shadow.locator('[data-shadow-row]')
  await expect(rows.first()).toBeVisible({ timeout: 30_000 })
  expect(await rows.count()).toBeGreaterThan(10)
  // A mark sticks to its row.
  const first = rows.first()
  await first.locator('[data-shadow-mark="ours"]').click()
  await expect(first.locator('[data-shadow-mark="ours"]')).toHaveClass(/on/)
  await overlay.snap('poe2 loot filter shadow page')
  // The Switch stays locked: NeverSink is still the game's filter.
  await expect(shadow.getByRole('button', { name: 'Switch' })).toBeDisabled()
})
