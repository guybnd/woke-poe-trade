// The Loot filter editor polish (Guy's picks, 2026-12-19, WOKEPOET-1093), in
// both games: Strictness as seven notches, one search field, quiet rail and
// tabs, icon column heads, item rows whose prices line up under a solid head,
// and a Drops preview whose labels fit and count shown and hidden apart.
import fs from 'fs'
import os from 'os'
import path from 'path'
import zlib from 'zlib'
import { test, expect, FIXTURES } from './harness'
import type { Page } from '@playwright/test'
import { lootFilter, openEditor } from './loot-filter-kit'
import { poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

async function polish (page: Page, snap: (name: string) => Promise<void>, game: string) {
  await page.getByRole('tab', { name: /^Loot/ }).click()
  await expect(page.locator('[data-currency-cat]').first()).toBeVisible({ timeout: 20_000 })

  // Rail and tabs: no "On" beside every class, no "0" on History.
  for (const cls of ['currency', 'fragments', 'uniques']) {
    await expect(page.locator(`[data-loot-class="${cls}"]`)).not.toContainText(/\bOn\b/)
  }
  await expect(page.getByRole('tab', { name: /^History/ })).not.toContainText(/\d/)

  // Section column heads: icons with their words on hover, no uppercase words.
  const head = page.locator('[data-loot-col-head]')
  await expect(head).not.toContainText(/Section|Looks|Shows/i)
  await expect(head.locator('[aria-label="Shows"]')).toHaveAttribute('title', /^Shows/)

  // Strictness: seven notches; a click on a notch picks that level.
  const ladder = page.locator('[data-strict-ladder]').first()
  await expect(ladder.locator('i')).toHaveCount(7)
  const slider = ladder.getByRole('slider', { name: 'Strictness' })
  const before = Number(await slider.inputValue())
  const pick = before === 3 ? 4 : 3
  const box = (await ladder.boundingBox())!
  await page.mouse.click(box.x + box.width * (pick + 0.5) / 7, box.y + 8)
  await expect(slider).toHaveValue(String(pick))
  await expect(page.locator('[data-currency-strict-level]').first()).toHaveText(pick === 3 ? 'Strict' : 'Very strict')
  await snap(`${game} loot polish, strictness notches`)

  // Rows: the sticky head is solid, and prices' digits line up (the tag
  // has its own column).
  const cat = page.locator('[data-currency-cat]').first()
  if (await cat.locator('[aria-expanded="false"]').first().count()) await cat.locator('[aria-expanded="false"]').first().click({ position: { x: 12, y: 10 } })
  const bg = await cat.locator('[data-loot-row-head]').first().evaluate(e => getComputedStyle(e).backgroundColor)
  expect(bg, 'row head colour').not.toMatch(/rgba\(.*,\s*0?\.\d+\)$/)
  // The number's own text, not the cell: on master " est." sat after it in the cell.
  const rights = await cat.locator('[data-loot-price]').evaluateAll(els => els.slice(0, 8).flatMap(e => {
    const t = [...e.childNodes].find(n => n.nodeType === 3 && /\d/.test(n.textContent ?? ''))
    if (!t) return []
    const r = document.createRange(); r.selectNodeContents(t)
    return [Math.round(r.getBoundingClientRect().right)]
  }))
  expect(rights.length).toBeGreaterThan(3)
  expect(new Set(rights).size, `price right edges ${rights.join(', ')}`).toBe(1)
  await expect(cat.locator('[data-loot-row-state]').first()).toHaveAttribute('data-loot-row-state', /price|hidden|always/)
  await snap(`${game} loot polish, rows`)

  // Drops preview: shown and hidden counted apart; every label inside the ground.
  await expect(page.locator('[data-pile-shown]')).toBeVisible()
  await expect(page.locator('[data-pile-filtered]')).not.toContainText(' of ')
  const ground = page.locator('[data-currency-pile]')
  const g = (await ground.boundingBox())!
  const overs = await ground.locator('[role="button"]').evaluateAll((els, right) => els.map(e => e.getBoundingClientRect().right).filter(r => r > right + 1).length, g.x + g.width)
  expect(overs, 'labels running past the ground').toBe(0)

  // One search field: the toolbar's filters the page; the page has none.
  await expect(page.getByPlaceholder('Find an item', { exact: true })).toHaveCount(0)
  const search = page.getByPlaceholder('Find any item, or paste one')
  await search.fill('regal')
  const names = await page.locator('[data-currency-item]').evaluateAll(els => els.map(e => e.getAttribute('data-currency-item') ?? ''))
  expect(names.length).toBeGreaterThan(0)
  expect(names.filter(n => !/regal/i.test(n)), 'rows left that don\'t match').toEqual([])
  await snap(`${game} loot polish, one search`)
  await search.fill('')
}

test('PoE 1 Loot filter editor polish: notches, one search, quiet rail, icon heads, rows, preview', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/5-UBER-STRICT.filter.gz'))))
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  await polish(overlay.page, n => overlay.snap(n), 'poe1')
})

test('PoE 2 Loot filter editor polish: notches, one search, quiet rail, icon heads, rows, preview', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F' }] })
  await openEditor(overlay, fakeApp)
  await expect(overlay.page.locator('[data-loot-class="currency"]')).toHaveAttribute('aria-pressed', 'true', { timeout: 20_000 })
  await polish(overlay.page, n => overlay.snap(n), 'poe2')
})
