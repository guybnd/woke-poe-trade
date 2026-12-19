// Ctrl+Space's keyword search (search/lookups/keyword-search.ts) in both
// games: "onslaught" gives the keyword's card, and its detail lists the
// uniques that mention it with their item tooltips, so the tooltip gate sees
// the rows.
import { test, expect } from './harness'
import type { Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })

async function keywordCard (overlay: Overlay, game: 'poe1' | 'poe2', query: string) {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game, widgets: [] })
  const panel = overlay.widget('woke-search')
  const box = panel.getByRole('textbox', { name: 'Search', exact: true })
  await expect(async () => {
    if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
    await expect(box).toBeFocused({ timeout: 1000 })
  }).toPass({ timeout: 15_000 })
  // The keyword's result, once its sources are in.
  await expect(async () => {
    await box.fill(query)
    const result = panel.getByText(/^Keyword · \d+ mentions?$/).first()
    await expect(result).toBeVisible({ timeout: 2000 })
    await result.click()
    await expect(panel.getByText(/^Uniques · /).first()).toBeVisible({ timeout: 2000 })
  }).toPass({ timeout: 30_000 })
  await overlay.snap(`${game} keyword ${query}`)
  return panel
}

test('PoE 1: "onslaught" shows the keyword and the uniques that mention it', async ({ overlay }) => {
  const panel = await keywordCard(overlay, 'poe1', 'onslaught')
  await expect(panel.getByText('Onslaught grants 20% increased Attack, Cast, and Movement Speed')).toBeVisible()
  // Priciest first, so which uniques show follows the prices: a row that
  // grants it, with its item tooltip.
  await expect(panel.locator('[data-item-tip]').filter({ hasText: /Onslaught/ }).first()).toBeVisible()
})

test('PoE 2: "freeze" shows the keyword with uniques, gems and mods', async ({ overlay }) => {
  const panel = await keywordCard(overlay, 'poe2', 'freeze')
  await expect(panel.getByText(/^Gems · /).first()).toBeVisible()
  await expect(panel.getByText(/^Mods · /).first()).toBeVisible()
  await expect(panel.locator('[data-item-tip]').filter({ hasText: 'Frostbreath' }).first()).toBeVisible()
})
