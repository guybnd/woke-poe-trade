// The Loot tab's Always show pin (WOKEPOET-1004, Guy 2026-12-15): a row whose
// small stacks hide gets a pin beside its pencil and a click on its striped
// piece; either keeps every stack showing, at least Small. In both games.
import fs from 'fs'
import os from 'os'
import path from 'path'
import zlib from 'zlib'
import { test, expect, FIXTURES } from './harness'
import type { Page } from '@playwright/test'
import type { Overlay } from './harness'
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

  // Unticked while pinned: hidden for real, and the pin comes off (before, the
  // row still said "always" while every stack hid, with no pin to take off).
  const on = it.locator('[data-loot-row-on]')
  await on.click()
  await expect(on).not.toBeChecked()
  await expect(it.locator('[data-loot-pinned]')).toHaveCount(0)
  await expect(it.locator('[data-loot-stack-bar]')).toHaveAttribute('aria-label', /^Hidden, set by you/)
  // The pin stays offered on the unticked row, and shows it again.
  await expect(pin).toHaveAttribute('aria-pressed', 'false')
  await pin.click()
  await expect(pin).toHaveAttribute('aria-pressed', 'true')
  await expect(on).toBeChecked()
  await expect(it.locator('[data-loot-stack-bar]')).toHaveAttribute('aria-label', /^Small any/)
}

// What's new's Show me on the pin line opens the Loot tab on Regal Orb's row
// and flashes that row's pin, shown though the row isn't hovered (before, the
// spot was the first striped piece on the page: another row, or none).
async function showMePin (overlay: Overlay, game: string) {
  const page = overlay.page
  const showMe = async () => {
    await overlay.dockIcon('whats-new').click()
    await page.mouse.move(5, 5)
    await (await overlay.whatsNewLine('pin a Loot tab row')).getByRole('button', { name: 'Show me' }).click()
  }
  // The first Show me opens the editor on the Loot tab at Regal Orb's row
  // (a cold load can outlast the flash's few seconds of retries).
  await showMe()
  const row = page.locator('[data-currency-item="Regal Orb"]')
  await expect(row).toBeVisible({ timeout: 20_000 })
  // From another tab, with the editor loaded: Show me brings the Loot tab and
  // the row back, and flashes the row's pin.
  await page.getByRole('tab', { name: 'Gear' }).click()
  await expect(row).toBeHidden()
  await showMe()
  const pin = row.locator('[data-loot-pin]')
  await expect(pin).toHaveAttribute('data-goto-flashed', '', { timeout: 10_000 })
  await expect(pin).toHaveCSS('opacity', '1')
  await expect(page.locator('[data-goto-spot="loot-pin"]')).toHaveCount(1)
  await overlay.snap(`${game} What's new Show me flashes Regal Orb's pin`)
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

test('PoE 1 What\'s new: Show me on the pin line flashes the pin of the row it opens', async ({ overlay }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/5-UBER-STRICT.filter.gz'))))
  await overlay.boot({ overlayActive: true, whatsNew: ['loot-always-show-pin'], widgets: [{ ...lootFilter(folder), presets: { currency: { on: true } } }] })
  await showMePin(overlay, 'poe1')
})

test('PoE 2 What\'s new: Show me on the pin line flashes the pin of the row it opens', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, overlayActive: true, whatsNew: ['loot-always-show-pin'], widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F' }] })
  await showMePin(overlay, 'poe2')
})
