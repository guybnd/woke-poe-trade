// Equipment › Rare gear › Special (Guy 2026-12-15): PoE 2 lists Extra socket
// (an exceptional base, one socket over its class), pinned to always show.
// PoE 1 has no such row: its sockets are links.
import fs from 'fs'
import os from 'os'
import path from 'path'
import zlib from 'zlib'
import { test, expect, FIXTURES } from './harness'
import type { Overlay } from './harness'
import { lootFilter, openEditor } from './loot-filter-kit'
import { poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

async function openRareGear (overlay: Overlay) {
  const page = overlay.page
  await page.getByRole('tab', { name: 'Gear' }).click()
  await page.locator('[data-equip-class="rares"]').click()
  const special = page.locator('[data-goto-spot="gear-special"]')
  await expect(special).toBeVisible({ timeout: 20_000 })
  return special
}

test('PoE 2 Rare gear: Special lists Extra socket, pinned', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F', fieldsGame: 'poe2', presets: { weights: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  const special = await openRareGear(overlay)
  await expect(special).toContainText('Extra socket')
  await expect(special).toContainText('Enchanted or anointed')
  await expect(overlay.page.getByLabel('Points for Extra socket', { exact: true })).toHaveValue(/^\+?50$/)
  await overlay.snap('PoE 2 rare gear, Special with Extra socket')
})

test('PoE 1 Rare gear: Special has no Extra socket row', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/3-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { weights: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  const special = await openRareGear(overlay)
  await expect(special).toContainText('Fractured')
  await expect(special).not.toContainText('Extra socket')
  await overlay.snap('PoE 1 rare gear, Special unchanged')
})
