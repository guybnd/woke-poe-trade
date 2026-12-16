// PoE 2's Uniques page: a box per exceptional unique kind to set its
// multiplier (WOKEPOET-1026). PoE 1 has no exceptional uniques: no boxes.
import fs from 'fs'
import os from 'os'
import path from 'path'
import zlib from 'zlib'
import { test, expect, FIXTURES } from './harness'
import { lootFilter, openEditor } from './loot-filter-kit'
import { poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

test('PoE 2 Uniques page: set a multiplier, it stays, and undo puts the built-in one back', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F' }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await expect(page.locator('[data-loot-class="currency"]')).toHaveAttribute('aria-pressed', 'true', { timeout: 20_000 })
  await expect(page.locator('[data-loot-exceptional]')).toHaveCount(0)
  await page.locator('[data-loot-class="uniques"]').click()
  const card = page.locator('[data-loot-exceptional]')
  await expect(card).toBeVisible()
  await expect(card.locator('[data-loot-exceptional-row]')).toHaveCount(7)
  const socket = card.locator('[data-loot-exceptional-row="socket"]')
  const box = socket.getByRole('spinbutton')
  await expect(box).toHaveValue('25')
  await expect(card.locator('[data-loot-exceptional-row="twice"]').getByRole('spinbutton')).toHaveValue('50')
  await expect(socket.locator('[data-loot-exceptional-undo]')).toHaveCount(0)
  await overlay.snap('poe2 exceptional uniques, built-in')

  await box.fill('40')
  await box.press('Enter')
  await expect(socket.locator('[data-loot-exceptional-undo]')).toBeVisible()
  // Kept when you leave the page and come back.
  await page.locator('[data-loot-class="currency"]').click()
  await page.locator('[data-loot-class="uniques"]').click()
  await expect(page.locator('[data-loot-exceptional-row="socket"]').getByRole('spinbutton')).toHaveValue('40')
  await overlay.snap('poe2 exceptional uniques, extra socket set to 40')

  await page.locator('[data-loot-exceptional-row="socket"] [data-loot-exceptional-undo]').click()
  await expect(page.locator('[data-loot-exceptional-row="socket"]').getByRole('spinbutton')).toHaveValue('25')
  await expect(page.locator('[data-loot-exceptional-undo]')).toHaveCount(0)
})

test('PoE 2 What\'s new: Show me opens the Uniques page and flashes the boxes', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, overlayActive: true, whatsNew: ['loot-exceptional-rows'], widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F' }] })
  const page = overlay.page
  await overlay.dockIcon('whats-new').click()
  await page.mouse.move(5, 5)
  await (await overlay.whatsNewLine('exceptional unique multipliers')).getByRole('button', { name: 'Show me' }).click()
  const card = page.locator('[data-loot-exceptional]')
  await expect(card).toBeVisible({ timeout: 20_000 })
  await expect(card).toHaveAttribute('data-goto-flashed', '', { timeout: 10_000 })
  await overlay.snap('poe2 What\'s new Show me flashes the exceptional unique boxes')
})

test('PoE 1 Uniques page has no exceptional unique boxes', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/3-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^Loot/ }).click()
  await page.locator('[data-loot-class="uniques"]').click()
  await expect(page.locator('[data-currency-cat]').first()).toBeVisible({ timeout: 20_000 })
  await expect(page.locator('[data-loot-exceptional]')).toHaveCount(0)
  await overlay.snap('poe1 Uniques page, no exceptional boxes')
})
