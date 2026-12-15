// The Loot tab's Always show pin (WOKEPOET-1004, Guy 2026-12-15): a row whose
// small stacks hide gets a pin beside its pencil and a click on its striped
// piece; either keeps every stack showing, at least Small. In both games.
import fs from 'fs'
import os from 'os'
import path from 'path'
import zlib from 'zlib'
import { test, expect, FIXTURES } from './harness'
import type { Page } from '@playwright/test'
import { lootFilter, openEditor } from './loot-filter-kit'
import { poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

// Opens sections until a row whose small stacks hide shows (it has a striped
// piece that offers the pin) and returns it. It stops at the first: opening
// every PoE 2 section one click at a time ran past the test's 45 s limit.
async function hiddenRow (page: Page) {
  const cats = page.locator('[data-currency-cat]')
  await expect(cats.first()).toBeVisible({ timeout: 20_000 })
  const seg = page.locator('[data-loot-pin-seg]').filter({ visible: true }).first()
  const total = await cats.count()
  for (let i = 0; i < total && !await seg.isVisible(); i++) {
    const fold = cats.nth(i).locator('[aria-expanded="false"]').first()
    if (await fold.count()) await fold.click({ position: { x: 12, y: 10 } })
  }
  await expect(seg).toBeVisible()
  return page.locator('[data-currency-item]').filter({ has: seg }).first()
}

async function pinFlow (page: Page, snap: (name: string) => Promise<void>, game: string) {
  await page.getByRole('tab', { name: /^Loot/ }).click()
  const row = await hiddenRow(page)
  const name = (await row.getAttribute('data-currency-item'))!
  const it = page.locator(`[data-currency-item="${name}"]`)
  const pin = it.locator('[data-loot-pin]')
  await expect(pin).toHaveAttribute('aria-pressed', 'false')
  await expect(it.locator('[data-loot-pin-seg]')).toHaveAttribute('title', /Click to always show/)
  await it.hover()
  await snap(`${game} loot pin, before`)
  // The pin: every stack shows, nothing striped is left, the row says always.
  await pin.click()
  await expect(pin).toHaveAttribute('aria-pressed', 'true')
  await expect(it.locator('[data-loot-pinned]')).toBeVisible()
  await expect(it.locator('[data-loot-pin-seg]')).toHaveCount(0)
  await expect(it.locator('[data-loot-stack-bar]')).toHaveAttribute('aria-label', /^Small any/)
  await snap(`${game} loot pin, pinned`)
  // Again: the price decides again, and the striped piece is back.
  await pin.click()
  await expect(pin).toHaveAttribute('aria-pressed', 'false')
  await expect(it.locator('[data-loot-pinned]')).toHaveCount(0)
  // The striped piece pins too, without opening the row's editor.
  await it.locator('[data-loot-pin-seg]').first().click()
  await expect(pin).toHaveAttribute('aria-pressed', 'true')
  await expect(page.locator('[data-currency-editor]')).toHaveCount(0)
}

test('PoE 1 Loot tab: the pin keeps every stack of a cheap item showing', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/5-UBER-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  await pinFlow(overlay.page, n => overlay.snap(n), 'poe1')
})

test('PoE 2 Loot tab: the pin keeps every stack of a cheap currency showing', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F' }] })
  await openEditor(overlay, fakeApp)
  await expect(overlay.page.locator('[data-loot-class="currency"]')).toHaveAttribute('aria-pressed', 'true', { timeout: 20_000 })
  await pinFlow(overlay.page, n => overlay.snap(n), 'poe2')
})
