// The trade site's wait: a search the site refuses for now (429) leaves the
// listings on screen, at full strength and usable, under a "Trade site wait"
// strip that counts down and searches again by itself at 0. The toolbar says
// the count once. PoE 1 and PoE 2.
import type { Locator, Page, Route } from '@playwright/test'
import { test, expect, pressSearch, pressButton } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

const SLOW = { timeout: 20_000 }
const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
// A 3 second wait, as the site sends it.
const WAIT = { 'x-rate-limit-policy': 'trade-search-request-limit', 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:3', 'x-rate-limit-ip-state': '101:1:3', 'retry-after': '3' }

async function refuseSearches (page: Page, api: 'trade' | 'trade2') {
  let refused = 0
  const handler = (route: Route) => {
    refused += 1
    return route.fulfill({ status: 429, contentType: 'application/json', headers: WAIT, body: JSON.stringify({ error: { code: 3, message: 'Rate limit exceeded' } }) })
  }
  await page.route(`**/api/${api}/search/**`, handler)
  return { count: () => refused, stop: () => page.unroute(`**/api/${api}/search/**`, handler) }
}

// PoE 1: 12 listings of an ES body armour.
async function fakeTrade (page: Page) {
  const seen = { searches: 0 }
  await page.route('**/api/trade/search/**', (route) => {
    seen.searches += 1
    return route.fulfill({
      contentType: 'application/json',
      headers: LIMITS,
      body: JSON.stringify({ id: 'q', total: 12, result: Array.from({ length: 12 }, (_, i) => `r${i}`) })
    })
  })
  await page.route('**/api/trade/fetch/**', (route) => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({
      result: route.request().url().split('/fetch/')[1].split('?')[0].split(',').map(id => ({
        id,
        item: { ilvl: 86, frameType: 2, name: 'Listed', typeLine: 'Twilight Regalia', extended: { es: 1200 + Number(id.slice(1)) }, explicitMods: [{ description: '+120 to maximum Life', domain: 'explicit' }] },
        listing: { indexed: new Date().toISOString(), fee: 1, price: { amount: 30 + Number(id.slice(1)), currency: 'chaos' }, account: { name: `seller${id}`, lastCharacterName: `char${id}` } }
      }))
    })
  }))
  return seen
}

async function waitThenSearchAgain (panel: Locator, rows: Locator, shown: number, searches: () => number, refuse: { count: () => number, stop: () => Promise<void> }, snap: () => Promise<void>) {
  const before = searches()
  await panel.getByTitle(/^Search again/).click()
  const strip = panel.locator('[data-trade-wait]')
  await expect(strip).toBeVisible(SLOW)
  await expect(strip).toContainText('Trade site wait')
  await expect(strip).toContainText(/0:0[0-3]/)
  expect(refuse.count()).toBeGreaterThan(0)
  // The listings stay, at full strength: no error box, no dimming.
  await expect(rows).toHaveCount(shown)
  await expect(panel.getByRole('button', { name: /^Retry/ })).toHaveCount(0)
  expect(await panel.locator('.w-pc-table').evaluate(el => {
    for (let e: Element | null = el; e; e = e.parentElement) if (Number(getComputedStyle(e).opacity) < 1) return false
    return true
  })).toBe(true)
  await snap()
  await refuse.stop()
  // At 0 it searches once by itself, and the strip goes.
  await expect(strip).toHaveCount(0, SLOW)
  await expect.poll(searches, SLOW).toBeGreaterThan(before)
  await expect(rows).toHaveCount(shown, SLOW)
}

test('PoE 1: a refused search keeps the listings under a wait strip that searches again at 0; the count is said once', async ({ overlay }) => {
  const seen = await fakeTrade(overlay.page)
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-es.txt')
  const panel = overlay.widget('price-check')
  await pressSearch(panel)
  const rows = panel.locator('.w-pc-table tbody tr:not(.w-pc-yours)')
  await expect(rows).toHaveCount(12, SLOW)
  const count = panel.locator('[data-listing-count]')
  await expect(count).toHaveAttribute('data-found', '12')
  await expect(count).toHaveText('12')
  // The foot no longer repeats the count.
  await expect(panel.locator('.w-pc-foot')).not.toContainText('12')
  await overlay.snap('poe1 count once')

  const refuse = await refuseSearches(overlay.page, 'trade')
  await waitThenSearchAgain(panel, rows, 12, () => seen.searches, refuse, () => overlay.snap('poe1 trade wait strip'))

  // Another item refused: its strip shows, never the last item's listings.
  const again = await refuseSearches(overlay.page, 'trade')
  await overlay.copyItem('items/rare-belt-catalysed.txt')
  const search = panel.getByRole('button', { name: 'Search', exact: true })
  if (await search.isVisible()) await pressButton(search)
  await expect(panel.locator('[data-trade-wait]')).toBeVisible(SLOW)
  await expect(panel.locator('.w-pc-table tbody .w-pc-amount')).toHaveCount(0)
  await again.stop()
})

test('PoE 2: a refused search keeps the listings under a wait strip that searches again at 0', async ({ overlay }) => {
  const trade = await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('RareRingResLife'))
  const panel = overlay.widget('price-check')
  const button = panel.getByRole('button', { name: 'Search', exact: true })
  await expect(panel).toContainText('total maximum Life', SLOW)
  if (await button.isVisible()) await pressButton(button)
  const rows = panel.locator('.w-pc-table tbody tr:not(.w-pc-yours)')
  await expect(rows).toHaveCount(5, SLOW)
  await expect(panel.locator('[data-listing-count]')).toHaveAttribute('data-found', '5')

  const refuse = await refuseSearches(overlay.page, 'trade2')
  await waitThenSearchAgain(panel, rows, 5, () => trade.searches.length, refuse, () => overlay.snap('poe2 trade wait strip'))
  await overlay.snap('poe2 after the trade wait')
})

// A search the site takes its time over: the window says so, with a clock, until the listings come.
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: a slow trade site is named while the listings are awaited`, async ({ overlay }) => {
    const { page } = overlay
    if (game === 'poe2') await routePoe2(overlay)
    else await fakeTrade(page)
    let answer!: () => void
    const answered = new Promise<void>(resolve => { answer = resolve })
    let searches = 0
    await page.route(`**/api/${game === 'poe2' ? 'trade2' : 'trade'}/search/**`, async (route) => { searches += 1; await answered; await route.fallback().catch(() => {}) })
    await overlay.boot(game === 'poe2' ? { game, patch: poe2League } : {})
    await overlay.copyItem(game === 'poe2' ? poe2Item('RareRingResLife') : 'items/rare-body-armour-es.txt')
    const panel = overlay.widget('price-check')
    await expect(panel).toContainText(game === 'poe2' ? 'total maximum Life' : 'Energy Shield', SLOW)
    const button = panel.getByRole('button', { name: 'Search', exact: true })
    if (await button.isVisible()) await pressButton(button)

    const slow = panel.locator('[data-slow-answer]')
    await expect(slow).toContainText(/Trade site slow to answer\s*0:0[4-9]/, SLOW)
    // From 5 seconds on it can be asked once more; the first request stays under way.
    const again = slow.getByRole('button', { name: 'Try again' })
    await expect(again).toBeVisible(SLOW)
    await overlay.snap(`${game} trade site slow to answer`)
    expect(searches).toBe(1)
    await again.click()
    await expect(slow).toContainText('asked again')
    await expect(again).toHaveCount(0)
    expect(searches).toBe(2)
    answer()
    await expect(panel.locator('.w-pc-table tbody tr:not(.w-pc-yours)')).toHaveCount(game === 'poe2' ? 5 : 12, SLOW)
    await expect(slow).toHaveCount(0)
  })
}

// Listings the site never sends: loading stops, and Try again brings them without a second search.
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: a trade site that never answers is given up on, and Try again loads the listings`, async ({ overlay }) => {
    const { page } = overlay
    const api = game === 'poe2' ? 'trade2' : 'trade'
    if (game === 'poe2') await routePoe2(overlay)
    else await fakeTrade(page)
    let isSilent = true
    let searches = 0
    await page.route(`**/api/${api}/search/**`, (route) => { searches += 1; return route.fallback() })
    await page.route(`**/api/${api}/fetch/**`, (route) => isSilent ? undefined : route.fallback())
    await overlay.boot(game === 'poe2' ? { game, patch: poe2League } : {})
    await overlay.copyItem(game === 'poe2' ? poe2Item('RareRingResLife') : 'items/rare-body-armour-es.txt')
    const panel = overlay.widget('price-check')
    await expect(panel).toContainText(game === 'poe2' ? 'total maximum Life' : 'Energy Shield', SLOW)
    const button = panel.getByRole('button', { name: 'Search', exact: true })
    if (await button.isVisible()) await pressButton(button)

    const gone = panel.locator('[data-no-answer]')
    await expect(gone).toContainText("Trade site didn't answer", { timeout: 40_000 })
    await expect(panel.locator('.w-pc-skel')).toHaveCount(0)
    await overlay.snap(`${game} trade site did not answer`)
    isSilent = false
    await gone.getByRole('button', { name: 'Try again' }).click()
    await expect(panel.locator('.w-pc-table tbody tr:not(.w-pc-yours)')).toHaveCount(game === 'poe2' ? 5 : 12, SLOW)
    await expect(gone).toHaveCount(0)
    expect(searches).toBe(1)
  })
}

test('a slow bulk exchange is named too', async ({ overlay }) => {
  await overlay.page.route('**/api/trade/exchange/**', () => {})
  await overlay.boot()
  await overlay.copyItem('items/currency-divine.txt')
  await expect(overlay.page.getByTestId('instant-ninja-badge')).toBeVisible(SLOW)
  await overlay.page.keyboard.press('Space')
  await expect(overlay.widget('price-check').locator('[data-slow-answer]')).toContainText('Trade site slow to answer', SLOW)
})
