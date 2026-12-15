// Equipment › Rare gear: the mouse wheel over a points number saves on its
// own (Guy, 2026-12-15: it changed on screen but nothing applied until Enter). PoE 1 and PoE 2 (its own item level bands).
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

  // Hovered, not clicked into (Guy's case): two notches up, then the wheel rests.
  await box.hover()
  await page.mouse.wheel(0, -100)
  await page.mouse.wheel(0, -100)
  await expect(box).toHaveValue(String(before + 2))
  await page.waitForTimeout(800)
  // Saved: Esc puts back the saved number, which is now the wheeled one
  // (on master it went back to the old number: nothing had saved).
  await box.click()
  await box.press('Escape')
  await expect(box).toHaveValue(String(before + 2))
  await overlay.snap(`${game} rare gear, wheel saved the item level points`)

  // Clicked into: down one notch, and leaving the box at once saves it too.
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
  // 81, not 65 to 74: PoE 2's defaults put 65 to 74, 75 to 80 and 81 all at
  // 0 points (#1564), and the bands go in order (each at least the one
  // before), so 65 to 74 can't rise above 75 to 80's 0: the wheel rightly
  // saves 0 there. 81 has room up to 82's points.
  await wheelSaves(overlay, '81', 'PoE 2')
})
