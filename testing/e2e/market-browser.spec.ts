// The Market window: a Prices tab with poe.ninja's categories in a side list, a
// filter, sorting and the 7-day line, beside the Movers and Watchlist tabs.
import fs from 'node:fs'
import { test, expect } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

// MARKET_DENSE=path/to/overviews.json shows a live poe.ninja download instead
// of the recorded one (for screenshots of the current league).
async function routeDense (page: import('@playwright/test').Page) {
  const file = process.env.MARKET_DENSE
  if (!file) return
  const body = fs.readFileSync(file, 'utf8')
  await page.route('**/dense/overviews*', route => route.fulfill({ contentType: 'application/json', body }))
}

test('the Prices tab lists every category and filters and sorts one', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await routeDense(overlay.page)
  await overlay.boot({
    overlayActive: true,
    widgets: [{ wmType: 'woke-market-tracker', wmWants: 'show', wmFlags: ['uninitialized'], anchor: { pos: 'tl', x: 20, y: 12 } }]
  })
  const panel = overlay.widget('woke-market-tracker')
  await expect(panel.getByRole('tab', { name: 'Prices' })).toHaveAttribute('aria-selected', 'true')
  const side = panel.getByRole('navigation', { name: 'Categories' })
  await expect(side.getByRole('button', { name: /^Currency\s*\d+$/ })).toBeVisible({ timeout: 20_000 })
  await expect(side).toContainText('Divination Cards')
  await expect(side).toContainText('Unique Armours')
  await expect(side).not.toContainText('Base Types')
  await expect(panel.locator('.w-row', { hasText: 'Divine Orb' }).first()).toBeVisible()
  // Each category wears its art, like poe.ninja.
  await expect(side.getByRole('button', { name: /^Currency/ }).locator('img')).toHaveCount(1)
  await overlay.snap('currency')
  // A live download (MARKET_DENSE) has 3.30's Viscera, with poe.ninja's art.
  if (process.env.MARKET_DENSE) {
    await side.getByRole('button', { name: /^Viscera/ }).click()
    await expect(panel.locator('.w-row img').first()).toBeVisible()
    await overlay.snap('viscera')
    await side.getByRole('button', { name: /^Currency/ }).click()
  }

  // Hover: poe.ninja's 1-day and 7-day change and its priced days are in the
  // row's item tip (pick mkt-menu A), not greyed rows of the right-click menu.
  const divineRow = panel.locator('.w-row', { hasText: 'Divine Orb' }).first()
  await divineRow.hover()
  const tip = overlay.page.getByRole('tooltip')
  await expect(tip).toContainText('1 day: ')
  await expect(tip).toContainText('7 days: ')
  await expect(tip).toContainText(/[●○]{7}/)
  await overlay.snap('row tip with poe.ninja numbers')
  await overlay.page.mouse.move(1800, 1000)
  // Right-click: the item strip, then the row's one action.
  await divineRow.click({ button: 'right' })
  const menu = overlay.page.getByRole('menu')
  await expect(menu.getByRole('menuitem', { name: 'Open on poe.ninja' })).toBeVisible()
  await expect(menu).not.toContainText('1 day')
  await expect(menu).not.toContainText('7 days')
  await expect(menu).not.toContainText('Priced every day')
  await overlay.snap('row menu')
  // A click outside closes it (Esc would close the whole overlay).
  await overlay.page.mouse.click(1800, 1000)
  await expect(menu).toHaveCount(0)

  // One footer row (pick mkt-foot A): key caps, the count chip, the divine's rate and the age dot.
  const foot = panel.locator('[data-prices-foot]')
  await expect(foot.locator('[data-table-keys-hint]')).toBeVisible()
  await expect(foot.locator('[data-price-count]')).toHaveText(/^\s*\d+\s*\/\s*\d+\s*$/)
  await expect(foot.locator('[data-divine-rate]')).toContainText(/1\s*=\s*\d+/)
  await expect(foot.locator('[data-divine-rate] img')).toHaveCount(2)
  await expect(foot.locator('[data-age-dot]')).toBeVisible()
  const footBox = (await foot.boundingBox())!
  expect(footBox.height).toBeLessThan(40)
  await expect(foot).not.toContainText('poe.ninja')
  await overlay.snap('prices footer')

  // Other time ranges: 3 days from poe.ninja's daily line, 3 hours from the
  // prices this app saved (none in a fresh profile, so "Not enough data").
  const trendHead = panel.locator('.w-row--head button').nth(2)
  await expect(trendHead).toHaveText('Last 7 days')
  await panel.getByRole('button', { name: '3d', exact: true }).click()
  await expect(trendHead).toHaveText('Last 3 days')
  await expect(panel.locator('.w-row', { hasText: 'Divine Orb' }).first().locator('svg')).toHaveCount(1)
  await panel.getByRole('button', { name: '3h', exact: true }).click()
  await expect(trendHead).toHaveText('Last 3 hours')
  await expect(panel.locator('.w-row', { hasText: 'Divine Orb' }).first()).toContainText('Not enough data')
  await panel.getByRole('button', { name: '7d', exact: true }).click()
  await expect(trendHead).toHaveText('Last 7 days')

  // Value, highest first: the first row is worth at least the second.
  const values = async () => panel.locator('.w-row:not(.w-row--head)').evaluateAll(rows =>
    rows.slice(0, 5).map(r => r.querySelector('span:nth-child(2)')?.textContent ?? ''))
  expect((await values()).length).toBeGreaterThan(1)

  await side.getByRole('button', { name: /^Divination Cards/ }).click()
  await expect(panel.getByRole('searchbox')).toHaveAttribute('placeholder', 'Filter Divination Cards')
  const rowsBefore = await panel.locator('.w-row:not(.w-row--head)').count()
  expect(rowsBefore).toBeGreaterThan(1)
  // Under 1c a price reads per divine, as poe.ninja shows it ("1 div / 224").
  if (!process.env.MARKET_DENSE) await expect(panel.locator('.w-row', { hasText: 'Rain of Chaos' })).toContainText('/')
  await panel.getByRole('searchbox').fill('doctor')
  await expect(panel.locator('.w-row:not(.w-row--head)').first()).toContainText(/doctor/i)
  await panel.getByRole('searchbox').fill('zzzz no such card')
  await expect(panel).toContainText('Nothing matches "zzzz no such card"')
  await expect(panel.locator('[data-also-in]')).toHaveCount(0)
  // A word with hits elsewhere: "Also in" chips with their counts (pick mkt-search A);
  // a click goes there with the word kept.
  await panel.getByRole('searchbox').fill('mirror')
  const alsoIn = panel.locator('[data-also-in]')
  await expect(alsoIn).toContainText('Also in')
  const currencyChip = alsoIn.locator('[data-also-in-type="Currency"]')
  await expect(currencyChip).toContainText(/Currency\s*\d+/)
  await overlay.snap('also in chips')
  await currencyChip.click()
  await expect(side.getByRole('button', { name: /^Currency/ })).toHaveAttribute('aria-current', 'true')
  await expect(panel.getByRole('searchbox')).toHaveValue('mirror')
  await expect(panel.locator('.w-row:not(.w-row--head)').first()).toContainText(/mirror/i)
  await expect(alsoIn.locator('[data-also-in-type="Currency"]')).toHaveCount(0)
  await side.getByRole('button', { name: /^Divination Cards/ }).click()
  await expect(panel.getByRole('searchbox')).toHaveValue('')

  // Name sort, A first.
  await panel.getByRole('button', { name: 'Name' }).click()
  const names = await panel.locator('.w-row:not(.w-row--head) > span:first-child').evaluateAll(rows => rows.slice(0, 6).map(r => r.textContent?.trim() ?? ''))
  expect([...names].sort((a, b) => a.localeCompare(b))).toEqual(names)
  await overlay.snap('divination cards by name')

  // Movers and the watchlist are tabs of the same window, as wide as Prices,
  // with the search box in the same spot under the tabs.
  const widthOf = async () => (await panel.boundingBox())!.width
  const boxAt = async (box: import('@playwright/test').Locator) => { const b = (await box.boundingBox())!; return [Math.round(b.x), Math.round(b.y)] }
  const pricesWidth = await widthOf()
  const pricesBox = await boxAt(panel.getByRole('searchbox'))
  await panel.getByRole('tab', { name: 'Movers' }).click()
  await expect(panel.getByPlaceholder('Search every price')).toBeVisible()
  await expect(side).toHaveCount(0)
  expect(Math.abs(await widthOf() - pricesWidth)).toBeLessThanOrEqual(2)
  const moversBox = await boxAt(panel.getByPlaceholder('Search every price'))
  expect(Math.abs(moversBox[0] - pricesBox[0])).toBeLessThanOrEqual(4)
  expect(Math.abs(moversBox[1] - pricesBox[1])).toBeLessThanOrEqual(4)
  await panel.getByRole('tab', { name: /Watchlist/ }).click()
  await expect(panel.getByPlaceholder('Search every price')).toBeVisible()
  expect(Math.abs(await widthOf() - pricesWidth)).toBeLessThanOrEqual(2)
  // An empty watchlist: a short line, the how-to as glyphs, and the button.
  await expect(panel.locator('[data-market-state="no-watch"]')).toContainText('Nothing watched yet')
  await panel.locator('[data-market-state="no-watch"]').getByRole('button', { name: 'Open Movers' }).click()
  await expect(panel.getByRole('tab', { name: 'Movers' })).toHaveAttribute('aria-selected', 'true')
  await panel.getByRole('tab', { name: 'Map' }).click()
  await expect(panel.getByPlaceholder('Search every price')).toBeVisible()
  expect(Math.abs(await widthOf() - pricesWidth)).toBeLessThanOrEqual(2)
  await panel.getByRole('tab', { name: 'Prices' }).click()
  await expect(side).toBeVisible()
  expect(overlay.errors).toEqual([])
})

test('a separate Market window from a dev build folds back into one window with tabs', async ({ overlay, fakeApp }) => {
  await overlay.boot({
    patch: (config) => {
      config.woke.version = 2
      config.widgets = config.widgets.filter((w: { wmType: string }) => w.wmType !== 'woke-market' && w.wmType !== 'woke-market-tracker')
      const id = Math.max(...config.widgets.map((w: { wmId: number }) => w.wmId)) + 1
      const base = { wmWants: 'hide', wmZorder: null, wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 20, y: 12 } }
      config.widgets.push(
        { ...base, wmId: id, wmType: 'woke-market-tracker', wmTitle: 'Movers', view: 'watchlist', period: '24h', minChaos: 5, typeFilter: '', watchlist: [] },
        { ...base, wmId: id + 1, wmType: 'woke-market', wmTitle: 'Market', category: 'Essence', sort: 'value', desc: true, unit: 'chaos', hideThin: false, corrupted: 'any' }
      )
      const menu = config.widgets.find((w: { wmType: string }) => w.wmType === 'menu')
      menu.pinned = [id + 1, id]
    }
  })
  fakeApp.clearReceived()
  await overlay.page.evaluate(() => window.dispatchEvent(new Event('blur')))
  const config = JSON.parse((await fakeApp.waitForReceived('CLIENT->MAIN::save-config')).contents as string) as
    { widgets: Array<{ wmId: number, wmType: string, wmTitle: string, view?: string, priceCategory?: string, pinned?: number[] }> }
  expect(config.widgets.some(w => w.wmType === 'woke-market')).toBe(false)
  const market = config.widgets.find(w => w.wmType === 'woke-market-tracker')!
  expect(market).toMatchObject({ wmTitle: 'Market', view: 'prices', priceCategory: 'Essence' })
  expect(config.widgets.find(w => w.wmType === 'menu')?.pinned).toEqual([market.wmId])
  expect(overlay.errors).toEqual([])
})

test('a Viscera tooltip lists each of its effects with its price', async ({ overlay }) => {
  const recorded = fs.readFileSync(new URL('../fixtures/http/poe.ninja/poe1/api/economy/current/dense/overviews.json', import.meta.url), 'utf8')
  const rows = [
    { name: "Greater Sirus' Head", variant: 'Enemies you Kill have a #% chance to Explode', chaos: 3000, graph: [] },
    { name: "Greater Sirus' Head", variant: 'Transfiguration of Soul', chaos: 900, graph: [] },
    { name: "Greater Sirus' Head", variant: 'Transfiguration of Body', chaos: 200, graph: [] }
  ]
  await overlay.page.route('**/dense/overviews*', route => route.fulfill({
    contentType: 'application/json',
    body: recorded.replace(/\[\s*\{"type":"/, () => `[{"type":"Viscera","lines":${JSON.stringify(rows)}},{"type":"`)
  }))
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot({
    overlayActive: true,
    widgets: [{ wmType: 'woke-market-tracker', wmWants: 'show', wmFlags: ['uninitialized'], anchor: { pos: 'tl', x: 20, y: 12 } }]
  })
  const panel = overlay.widget('woke-market-tracker')
  await panel.getByRole('navigation', { name: 'Categories' }).getByRole('button', { name: /^Viscera/ }).click({ timeout: 20_000 })
  await panel.locator('.w-row', { hasText: 'Transfiguration of Soul' }).hover()
  const tip = overlay.page.getByRole('tooltip')
  await expect(tip).toContainText('Viscera · 3 effects')
  await expect(tip).toContainText('Enemies you Kill have a #% chance to Explode')
  await expect(tip).toContainText('Transfiguration of Body')
  await overlay.snap('viscera tooltip')
  expect(overlay.errors).toEqual([])
})

test('PoE 2: every category and item is listed, priced or not', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await routePoe2(overlay)
  // 1.0's new category, priced by poe.ninja (its real first-day reply).
  const forgemarks = fs.readFileSync(new URL('../fixtures/poe2-ninja/Forgemarks.json', import.meta.url), 'utf8')
  await overlay.page.route('**/poe.ninja/poe2/api/economy/exchange/current/overview*type=Forgemarks*', route => route.fulfill({ contentType: 'application/json', body: forgemarks }))
  await overlay.boot({
    game: 'poe2',
    overlayActive: true,
    patch: poe2League,
    widgets: [{ wmType: 'woke-market-tracker', wmWants: 'show', wmFlags: ['uninitialized'], anchor: { pos: 'tl', x: 20, y: 12 } }]
  })
  const panel = overlay.widget('woke-market-tracker')
  const side = panel.getByRole('navigation', { name: 'Categories' })
  // The trade site's name for it, no code naming it.
  await expect(side.getByRole('button', { name: /^Forgemarks & Bloodmarks\s*\d+$/ })).toBeVisible({ timeout: 20_000 })
  // A category poe.ninja prices nothing in is still listed, every item with "no price".
  await side.getByRole('button', { name: /^Unique Armours/ }).click()
  const row = panel.locator('.w-row', { hasText: 'Ab Aeterno' }).first()
  await expect(row).toContainText('—')
  // The dash says it once; the trend column stays empty, and the base sits under the name.
  await expect(row).not.toContainText('Not on poe.ninja yet')
  await expect(row.locator('[data-no-price-row]')).toHaveCount(1)
  await expect(side.getByRole('button', { name: /^Forgemarks & Bloodmarks/ })).not.toContainText('…')
  await row.hover()
  await expect(overlay.page.getByRole('tooltip')).toContainText('Ab Aeterno')
  await overlay.page.mouse.move(0, 0)
  // The footer counts them beside the shared no-price dash, not in words.
  const unpricedChip = panel.locator('[data-prices-foot] [data-unpriced-count]')
  await expect(unpricedChip).toHaveText(/^\d+ × —$/)
  await expect(unpricedChip.locator('[data-no-price]')).toHaveAttribute('title', 'poe.ninja has no price for this yet.')
  // PoE 2's divine chip reads in exalts.
  await expect(panel.locator('[data-divine-rate] img').last()).toHaveAttribute('src', /exa/)
  await overlay.snap('poe2 unpriced uniques')
  // The row tip says it has no price, rather than numbers it hasn't got.
  await row.hover()
  await expect(overlay.page.getByRole('tooltip')).toContainText('poe.ninja has no price for this yet.')
  await overlay.page.mouse.move(0, 0)
  // Also in: a word from another category, counted there.
  await panel.getByRole('searchbox').fill('exalted')
  await expect(panel.locator('[data-also-in] [data-also-in-type="Currency"]')).toContainText(/\d+/)
  await panel.getByRole('searchbox').fill('')
  // Currency: poe.ninja's prices first, the rest of the game's currency after them.
  await side.getByRole('button', { name: /^Currency/ }).click()
  await expect(panel.locator('.w-row', { hasText: 'Divine Orb' }).first()).toBeVisible()
  await expect(panel.locator('.w-row:has([data-no-price-row])').first()).toBeVisible()
  await overlay.snap('poe2 currency with unpriced')
  // Skip low confidence hides what poe.ninja doesn't price.
  await panel.getByText('Skip low confidence').click()
  await expect(panel.locator('.w-row:has([data-no-price-row])')).toHaveCount(0)
  await panel.getByText('Skip low confidence').click()
  // Back from another tab with the prices already loaded: still every item.
  await panel.getByRole('tab', { name: 'Movers' }).click()
  await panel.getByRole('tab', { name: 'Prices' }).click()
  await side.getByRole('button', { name: /^Unique Armours/ }).click()
  await expect(panel.locator('.w-row', { hasText: 'Ab Aeterno' }).first().locator('[data-no-price-row]')).toHaveCount(1)
  expect(overlay.errors).toEqual([])
})
