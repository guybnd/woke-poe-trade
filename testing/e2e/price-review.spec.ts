// The loot filter's Prices tab with real moves waiting (Guy's picks,
// 2026-12-15): item art and drop labels, Going up / Going down, tick boxes
// with Apply and Undo, and the three modes. The filter's saved prices are
// seeded far from poe.ninja's so moves wait, in PoE 1 and PoE 2.
import fs from 'fs'
import os from 'os'
import path from 'path'
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { lootFilter, openEditor } from './loot-filter-kit'
import { POE2_LEAGUE, poe2League, routePoe2 } from './poe2-world'

// The filter's saved prices, a few times under (rises) or over (drops)
// what the fixtures' poe.ninja says (chaos in PoE 1, exalts in PoE 2). The
// filter boots on Review all: on Automatic, the first build would take
// today's prices for these big jumps at once.
function seed (userData: string, collection: string, league: string, cat: string, was: Record<string, number>) {
  const p: Record<string, number> = {}
  for (const [n, v] of Object.entries(was)) p[`${cat}|${n}`] = v
  const dir = path.join(userData, 'woke-docs', collection)
  fs.mkdirSync(dir, { recursive: true })
  fs.writeFileSync(path.join(dir, 'step-hold.json'), JSON.stringify({ league, p, s: {}, h: {} }))
}

// WOKEPOET-998 (Guy's picks row=B, label=A, change=A, trend=A): two lines
// per row, line 2 on fixed columns so every row's labels and prices start at
// the same spot; step labels named by the step, all one width; ×N or %; a
// week line or "no week" on every row; 30px art.
const STEPS = ['Hidden', 'Small', 'Normal', 'Decent', 'Big', 'Tink']
async function twoLineRows (overlay: Overlay, label: string, count: number) {
  const page = overlay.page
  const rows = page.locator('[data-price-review-row]')
  const tags = page.locator('[data-price-review-row] [data-price-review-step]')
  await expect(tags).toHaveCount(count * 2)
  for (const t of await tags.allTextContents()) expect(STEPS).toContain(t)
  for (const c of await page.locator('[data-price-review-change]').allTextContents()) expect(c).toMatch(/^(×[\d,.]+|[+−]\d+%|0%)$/)
  await expect(page.locator('[data-price-review-row] :is([data-price-review-week], [data-price-review-no-week])')).toHaveCount(count)
  const geo = await rows.evaluateAll(els => els.map(r => {
    const box = (s: string) => r.querySelector(s)!.getBoundingClientRect()
    const name = box('[data-item-row] .w-trunc')
    return {
      steps: box('[data-price-review-steps]').left,
      oldRight: box('[data-price-review-old]').right,
      newLeft: box('[data-price-review-new]').left,
      change: (box('[data-price-review-change]').left + box('[data-price-review-change]').right) / 2,
      tagW: [...r.querySelectorAll('[data-price-review-step]')].map(t => Math.round(t.getBoundingClientRect().width)),
      art: box('[data-item-row] > :first-child').height,
      // Line 2 sits under the name.
      under: box('[data-price-review-steps]').top >= name.bottom - 1
    }
  }))
  const same = (k: 'steps' | 'oldRight' | 'newLeft' | 'change') => { const xs = geo.map(g => g[k]); expect(Math.max(...xs) - Math.min(...xs), `${k} lines up on every row`).toBeLessThan(1.5) }
  // The chip is centred in its column: its middle lines up.
  same('steps'); same('oldRight'); same('newLeft'); same('change')
  expect(new Set(geo.flatMap(g => g.tagW)).size, 'every step label is one width').toBe(1)
  for (const g of geo) { expect(g.under).toBe(true); expect(g.art).toBeGreaterThanOrEqual(24) }
  // Hovering the step labels shows the full drop labels, with the name.
  const first = rows.first()
  await first.locator('[data-price-review-steps]').hover()
  await expect(first.locator('[data-price-review-full]')).toBeVisible()
  await expect(first.locator('[data-price-review-full] [data-label-preview]').first()).toBeVisible()
  await overlay.snap(`${label} prices tab, full labels on hover`)
  await page.mouse.move(0, 0)
  await expect(first.locator('[data-price-review-full]')).toBeHidden()
}

// WOKEPOET-999 (Guy's picks unit=A, group=A, head=A): divines past one
// divine, the bar's Select menu instead of tick links, bulk Keep and
// Tomorrow on the right-click menu, no Catch up card.
async function topBar (overlay: Overlay, label: string, count: number) {
  const page = overlay.page
  const rows = page.locator('[data-price-review-row]')
  // The Divine Orb's own new price reads in divines (about one).
  await expect(page.locator('[data-price-review-new]', { hasText: / div$/ }).first()).toBeVisible()
  await expect(page.locator('[data-price-review-later-picked], [data-price-review-keep-picked], [data-price-review-catch-up]')).toHaveCount(0)
  // Select ▾ > Going up ticks the rises; Apply moves them; Undo brings them back.
  await page.locator('[data-price-review-select]').click()
  await expect(page.getByRole('menuitem', { name: /^All · \d+/ })).toBeVisible()
  await expect(page.getByRole('menuitem', { name: /^Needs a second look · \d+$/ })).toBeVisible()
  await overlay.snap(`${label} prices tab, Select menu`)
  await page.getByRole('menuitem', { name: /^Going up · \d+/ }).click()
  await page.locator('[data-price-review-apply-picked]').click()
  await expect(rows).not.toHaveCount(count)
  await page.locator('[data-price-review-undo]').click()
  await expect(rows).toHaveCount(count)
  // Select ▾ > All, then right-click a ticked row: Keep every ticked one.
  await page.locator('[data-price-review-select]').click()
  await page.getByRole('menuitem', { name: /^All · / }).click()
  await rows.nth(1).click({ button: 'right' })
  await page.getByRole('menuitem', { name: `Keep ${count} where they are` }).click()
  await expect(rows).toHaveCount(0)
  await page.locator('[data-price-review-undo]').click()
  await expect(rows).toHaveCount(count)
}

async function reviewMoves (overlay: Overlay, label: string) {
  const page = overlay.page
  await page.getByRole('tab', { name: /^Prices/ }).click()
  await page.locator('[data-price-review-mode="all"]').click()
  const rows = page.locator('[data-price-review-row]')
  await expect(rows.first()).toBeVisible({ timeout: 20_000 })
  await expect(page.locator('[data-price-review-fold="up"]')).toBeVisible()
  // Each row: its art and item tooltip, and the label now and after.
  await expect(rows.first().locator('[data-item-row]')).toBeVisible()
  // Needs a second look (WOKEPOET-997): the Divine Orb's 10x+ jump waits in
  // its own fold on top, unticked, with where its price came from.
  const second = page.locator('[data-price-review-fold="second"]')
  await expect(second).toBeVisible()
  await expect(page.locator('[data-price-review-why]').first()).toContainText('poe.ninja')
  await expect(rows.first().locator('input[type="checkbox"]')).not.toBeChecked()
  await overlay.snap(`${label} prices tab, moves waiting`)
  const count = await rows.count()
  await twoLineRows(overlay, label, count)
  await topBar(overlay, label, count)
  // Tomorrow takes one off the list into Asking again later (the last row:
  // the first is the doubtful one, checked again under Review drops).
  await rows.last().locator('[data-price-review-later]').click()
  await expect(rows).toHaveCount(count - 1)
  await expect(page.locator('[data-price-review-fold="later"]')).toBeVisible()
  // Review drops only: the sure rises leave the list; the doubtful one stays.
  await page.locator('[data-price-review-mode="drops"]').click()
  await expect(page.locator('[data-price-review-fold="up"]')).toHaveCount(0)
  await expect(second).toBeVisible()
  await overlay.snap(`${label} prices tab, review drops only`)
  await page.locator('[data-price-review-mode="off"]').click()
  await expect(page.locator('[data-price-review]')).toContainText('moves by itself')
}

test('PoE 1 Prices tab: moves waiting, ticked, applied, undone, snoozed', async ({ overlay, fakeApp }) => {
  seed(fakeApp.opts.userData, 'loot-filter', 'Testleague', 'orbs', { 'Divine Orb': 2, 'Orb of Annulment': 2, 'Exalted Orb': 40, 'Vaal Orb': 3 })
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ widgets: [{ ...lootFilter(folder), sourceName: '', ownBase: true, reloadWhenSafe: false, presets: { currency: { on: true, review: true } } }] })
  await openEditor(overlay, fakeApp)
  await reviewMoves(overlay, 'poe1')
})

test('PoE 2 Prices tab: moves waiting, ticked, applied, undone, snoozed', async ({ overlay, fakeApp }) => {
  seed(fakeApp.opts.userData, 'loot-filter-poe2', POE2_LEAGUE, 'orbs2', { 'Perfect Chaos Orb': 1500, 'Divine Orb': 10, "Gemcutter's Prism": 6, 'Greater Exalted Orb': 90, 'Regal Orb': 5 })
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F', fieldsGame: 'poe2', presets: { currency: { on: true, review: true } } }] })
  await openEditor(overlay, fakeApp)
  await expect(overlay.page.locator('[data-loot-class="currency"]')).toHaveAttribute('aria-pressed', 'true', { timeout: 20_000 })
  await reviewMoves(overlay, 'poe2')
})
