// PoE 2's price check chips (PoE 2 gaps picks): the rarity chip searches
// trade2 by rarity, Roll presets / High roll / Base price stay PoE 1 only,
// and an unidentified unique that can only be one shows poe.ninja's price before any trade
// search.
import type { Page } from '@playwright/test'
import { test, expect, pressSearch } from './harness'
import type { Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }

// trade2 answered here, in the page: its searches are recorded off the page,
// not by the fake host. Also PoE 2's league list, or the price check has none.
async function fakeTrade2 (page: Page): Promise<() => any[]> {
  const searches: any[] = []
  page.on('request', (req) => {
    if (req.url().includes('/api/trade2/search/')) searches.push(req.postDataJSON())
  })
  await page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  await page.route('**/api/trade2/search/**', (route) => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({ id: 'q', total: 0, result: [] })
  }))
  return () => searches
}

// 1 div = 400 ex = 50 c. Killjoy (Linen Wraps) at 2 div.
const CORE = { items: [], rates: { exalted: 400, chaos: 50 }, primary: 'divine', secondary: 'chaos' }
async function routeNinja (overlay: Overlay) {
  await overlay.page.route('**/poe.ninja/poe2/api/economy/exchange/current/overview*', route => route.fulfill({ json: { core: CORE, items: [], lines: [] } }))
  await overlay.page.route('**/poe.ninja/poe2/api/economy/stash/current/item/overview*', route => {
    const type = new URL(route.request().url()).searchParams.get('type')
    return route.fulfill({
      json: type === 'UniqueArmours'
        ? { core: CORE, lines: [{ name: 'Killjoy', baseType: 'Linen Wraps', primaryValue: 2, listingCount: 40 }] }
        : { core: CORE, lines: [] }
    })
  })
}

test('rare ring: the rarity chip searches trade2 by rarity; no Roll presets or Base price', async ({ overlay }) => {
  const searches = await fakeTrade2(overlay.page)
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem('poe2/RareRingResLife.txt')
  const panel = overlay.widget('price-check')
  const chip = panel.locator('[data-rarity-chip]')
  await expect(chip.locator('span.shown')).toHaveText('Any')
  // No Recombinator in PoE 2.
  await expect(chip).toHaveAttribute('title', /Magic \(bases to craft\)/)
  await chip.click()
  await expect(chip.locator('span.shown')).toHaveText('Normal')
  await chip.click()
  await expect(chip.locator('span.shown')).toHaveText('Magic')
  await expect(panel.locator('[data-roll-presets]')).toHaveCount(0)
  await expect(panel.locator('[data-base-ninja]')).toHaveCount(0)
  await overlay.snap('poe2 rarity chip magic')
  await pressSearch(panel)
  await expect.poll(() => searches().at(-1)?.query.filters.type_filters?.filters.rarity?.option).toBe('magic')
})

test('unique: no High roll chip in PoE 2', async ({ overlay }) => {
  await fakeTrade2(overlay.page)
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem('poe2/UniqueItem.txt')
  const panel = overlay.widget('price-check')
  await expect(panel.getByText('The Eternal Spark').first()).toBeVisible()
  await expect(panel.locator('[data-stat-row]').first()).toBeVisible()
  await expect(panel.locator('[data-high-roll]')).toHaveCount(0)
  await expect(panel.locator('[data-roll-presets]')).toHaveCount(0)
})

test('unidentified Linen Wraps: Killjoy at poe.ninja\'s price, live offers on a click', async ({ overlay }) => {
  await routeNinja(overlay)
  const searches = await fakeTrade2(overlay.page)
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem(['Item Class: Gloves', 'Rarity: Unique', 'Linen Wraps', '--------', 'Item Level: 80', '--------', 'Unidentified'].join('\n'))
  const panel = overlay.widget('price-check')
  await expect(panel.getByTestId('unid-guess')).toContainText('Killjoy', { timeout: 15_000 })
  const verdict = panel.getByTestId('ninja-verdict')
  await expect(verdict.getByTestId('ninja-verdict-price')).toContainText('2 div')
  await expect(verdict.getByTestId('ninja-verdict-live')).toBeVisible()
  expect(searches()).toEqual([])
  await overlay.snap('poe2 unid guess ninja verdict')
  await verdict.getByTestId('ninja-verdict-live').click()
  await expect.poll(() => JSON.stringify(searches().at(-1) ?? '')).toContain('Killjoy')
})
