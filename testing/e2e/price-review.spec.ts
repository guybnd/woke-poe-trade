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

// Prices far under (rises) and far over (drops) what poe.ninja says. The
// filter boots on Review all: on Automatic, the first build would take
// today's prices for these big jumps at once.
function seed (userData: string, collection: string, league: string, cat: string, names: string[]) {
  const p: Record<string, number> = {}
  names.forEach((n, i) => { p[`${cat}|${n}`] = i % 2 ? 1e6 : 0.001 })
  const dir = path.join(userData, 'woke-docs', collection)
  fs.mkdirSync(dir, { recursive: true })
  fs.writeFileSync(path.join(dir, 'step-hold.json'), JSON.stringify({ league, p, s: {}, h: {} }))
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
  await overlay.snap(`${label} prices tab, moves waiting`)
  const count = await rows.count()
  // Up only ticks the rises; Apply moves them; Undo brings them back.
  await page.locator('[data-price-review-up-only]').click()
  await page.locator('[data-price-review-apply-picked]').click()
  await expect(rows).not.toHaveCount(count)
  await page.locator('[data-price-review-undo]').click()
  await expect(rows).toHaveCount(count)
  // Tomorrow takes one off the list into Asking again later.
  await rows.first().locator('[data-price-review-later]').click()
  await expect(rows).toHaveCount(count - 1)
  await expect(page.locator('[data-price-review-fold="later"]')).toBeVisible()
  // Review drops only: the rises leave the list.
  await page.locator('[data-price-review-mode="drops"]').click()
  await expect(page.locator('[data-price-review-fold="up"]')).toHaveCount(0)
  await overlay.snap(`${label} prices tab, review drops only`)
  await page.locator('[data-price-review-mode="off"]').click()
  await expect(page.locator('[data-price-review]')).toContainText('moves by itself')
}

test('PoE 1 Prices tab: moves waiting, ticked, applied, undone, snoozed', async ({ overlay, fakeApp }) => {
  seed(fakeApp.opts.userData, 'loot-filter', 'Testleague', 'orbs', ['Divine Orb', 'Exalted Orb', 'Orb of Annulment', 'Chaos Orb', 'Orb of Fusing', 'Vaal Orb', 'Orb of Scouring', "Gemcutter's Prism", 'Orb of Regret', 'Regal Orb'])
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ widgets: [{ ...lootFilter(folder), sourceName: '', ownBase: true, reloadWhenSafe: false, presets: { currency: { on: true, review: true } } }] })
  await openEditor(overlay, fakeApp)
  await reviewMoves(overlay, 'poe1')
})

test('PoE 2 Prices tab: moves waiting, ticked, applied, undone, snoozed', async ({ overlay, fakeApp }) => {
  seed(fakeApp.opts.userData, 'loot-filter-poe2', POE2_LEAGUE, 'orbs2', ['Divine Orb', 'Orb of Annulment', 'Chaos Orb', 'Regal Orb', 'Orb of Alchemy', 'Mirror of Kalandra', 'Perfect Chaos Orb', 'Greater Exalted Orb', "Gemcutter's Prism", 'Perfect Exalted Orb'])
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F', presets: { currency: { on: true, review: true } } }] })
  await openEditor(overlay, fakeApp)
  await expect(overlay.page.locator('[data-loot-class="currency"]')).toHaveAttribute('aria-pressed', 'true', { timeout: 20_000 })
  await reviewMoves(overlay, 'poe2')
})
