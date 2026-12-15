// Equipment › Rare gear: the mouse wheel over a points number the player
// clicked into saves on its own (Guy, 2026-12-15: it changed on screen but
// nothing applied until Enter). PoE 1 and PoE 2 (its own item level bands).
import fs from 'fs'
import os from 'os'
import path from 'path'
import zlib from 'zlib'
import { test, expect, FIXTURES } from './harness'
import type { Overlay } from './harness'
import { lootFilter, openEditor } from './loot-filter-kit'
import { poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

async function wheelSaves (overlay: Overlay, label: string, game: string) {
  const page = overlay.page
  await page.getByRole('tab', { name: 'Gear' }).click()
  await page.locator('[data-equip-class="rares"]').click()
  const box = page.getByLabel(`Points for ${label}`, { exact: true })
  await expect(box).toBeVisible({ timeout: 20_000 })
  const before = Number(await box.inputValue())

  // Not clicked into: the wheel scrolls the page and leaves the number alone.
  await box.hover()
  await page.mouse.wheel(0, -100)
  await page.waitForTimeout(600)
  await expect(box).toHaveValue(String(before))

  // Clicked into: two notches up, then the wheel rests.
  await box.click()
  await page.mouse.wheel(0, -100)
  await page.mouse.wheel(0, -100)
  await expect(box).toHaveValue(String(before + 2))
  await page.waitForTimeout(800)
  // Saved: Esc puts back the saved number, which is now the wheeled one
  // (before the fix it went back to the old number: nothing had saved).
  await box.press('Escape')
  await expect(box).toHaveValue(String(before + 2))
  await overlay.snap(`${game} rare gear, wheel saved the item level points`)

  // Down one notch, and leaving the box at once saves it too.
  await box.click()
  await page.mouse.wheel(0, 100)
  await page.locator('[data-equip-class="rares"]').click()
  await expect(box).toHaveValue(String(before + 1))
}

test('PoE 1 Rare gear: a wheel step on a points number saves without Enter', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/3-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { weights: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  await wheelSaves(overlay, '68 to 74', 'PoE 1')
})

test('PoE 2 Rare gear: a wheel step on a points number saves without Enter', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F', fieldsGame: 'poe2', presets: { weights: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  await wheelSaves(overlay, '65 to 74', 'PoE 2')
})
