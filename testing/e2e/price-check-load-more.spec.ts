// Load more (Guy, 22 Dec: "if i scroll all the way down to a list why not offer to load more").
// A row under the last listing loads the next 20 of the same search on a click only; once the
// cheapest 100 the trade site hands back are in, it says so and offers Pricier. A trade wait
// shows on the button. PoE 1 and PoE 2.
import { readFileSync } from 'fs'
import type { Locator, Page } from '@playwright/test'
import { test, expect } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

const SLOW = { timeout: 20_000 }
const ITEMS: unknown[] = JSON.parse(readFileSync(new URL('../fixtures/trade/listing-tiers.json', import.meta.url), 'utf-8'))
// The trade site found 215 and hands back the cheapest 100, as in Guy's screenshot.
const TOTAL = 215
const HANDED = 100
const OK = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
// Every fetch of the window used: the next one would have to wait.
const FULL = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '4:20:60', 'x-rate-limit-ip-state': '4:20:0' }

function listing (i: number) {
  return {
    id: `r${i}`,
    item: ITEMS[0],
    listing: {
      indexed: new Date().toISOString(),
      fee: 1,
      price: { amount: 30 + i, currency: 'chaos' },
      account: { name: `seller${i}`, lastCharacterName: `char${i}` }
    }
  }
}

async function fakeTrade (page: Page) {
  const fetches: string[][] = []
  // fail: the first fetch of these ids fails (a 500), as a page that didn't load.
  const state = { busy: false, fail: null as string | null }
  await page.route('**/api/trade/search/**', route => route.fulfill({
    contentType: 'application/json',
    headers: OK,
    body: JSON.stringify({ id: 'q', total: TOTAL, result: Array.from({ length: HANDED }, (_, i) => `r${i}`) })
  }))
  await page.route('**/api/trade/fetch/**', (route) => {
    const ids = decodeURIComponent(new URL(route.request().url()).pathname.split('/').pop()!).split(',')
    fetches.push(ids)
    if (state.fail && ids[0] === state.fail) {
      state.fail = null
      return route.fulfill({ status: 500, contentType: 'application/json', headers: OK, body: '{"error":{"code":0,"message":"Internal error"}}' })
    }
    return route.fulfill({
      contentType: 'application/json',
      headers: state.busy ? FULL : OK,
      body: JSON.stringify({ result: ids.map(id => listing(Number(id.slice(1)))) })
    })
  })
  return Object.assign(fetches, { state })
}

const moreRow = (panel: Locator) => panel.locator('[data-load-more-row]')
async function showEnd (page: Page, row: Locator) {
  await page.mouse.move(2, 2)
  await row.scrollIntoViewIfNeeded()
  await page.mouse.move(2, 2)
}

test('PoE 1: Load more under the last listing adds 20 per click, then names the 100 cap and offers Pricier', async ({ overlay }) => {
  const fetches = await fakeTrade(overlay.page)
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-es.txt')
  const panel = overlay.widget('price-check')
  await panel.getByRole('button', { name: 'Search', exact: true }).click()
  const count = panel.locator('[data-listing-count]')
  await expect(count).toHaveAttribute('data-shown', '20', SLOW)
  await expect(count).toHaveAttribute('data-found', String(TOTAL))
  expect(fetches).toHaveLength(2)

  // The row sits in the table's foot, after the last listing, and loads nothing until clicked.
  const row = moreRow(panel)
  const button = row.locator('[data-load-more]')
  await expect(button).toHaveText('Load 20 more', SLOW)
  await expect(row).toContainText('80 more of the cheapest 100 the trade site hands back')
  await expect(panel.locator('.w-pc-table tfoot [data-load-more-row]')).toHaveCount(1)
  expect(fetches).toHaveLength(2)
  // Scrolled to the end, as Guy was, with no listing tooltip open: the row and the solid Yours row show.
  await showEnd(overlay.page, row)
  await overlay.snap('price check load more')

  await button.click()
  await expect(count).toHaveAttribute('data-shown', '40', SLOW)
  expect(fetches).toHaveLength(4)
  // The new pages are the next ids, in order: nothing skipped or loaded twice.
  expect(fetches.flat()).toEqual(Array.from({ length: 40 }, (_, i) => `r${i}`))
  await expect(row).toContainText('60 more of the cheapest 100')

  for (const shown of [60, 80, 100]) {
    await button.click()
    await expect(count).toHaveAttribute('data-shown', String(shown), SLOW)
  }
  expect(fetches).toHaveLength(10)
  // All 100 in: the row says why there are no more here and offers Pricier for the rest.
  await expect(button).toHaveCount(0)
  await expect(row.locator('[data-load-more-end]')).toHaveText('The trade site hands back the cheapest 100 of the 215 it found, and they\'re all loaded.')
  await expect(row.locator('[data-load-more-pricier]')).toBeVisible()
  await showEnd(overlay.page, row)
  await overlay.snap('price check load more end')
  expect(overlay.errors).toEqual([])
})

test('PoE 1: a trade wait stops Load more and counts down on the button', async ({ overlay }) => {
  const fetches = await fakeTrade(overlay.page)
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-es.txt')
  const panel = overlay.widget('price-check')
  await panel.getByRole('button', { name: 'Search', exact: true }).click()
  const count = panel.locator('[data-listing-count]')
  await expect(count).toHaveAttribute('data-shown', '20', SLOW)
  // From the next fetch on, the trade site says its window is full.
  fetches.state.busy = true
  const button = moreRow(panel).locator('[data-load-more]')
  await button.click()
  // The first page came in; the second would have queued, so it stopped and says how long.
  await expect(count).toHaveAttribute('data-shown', '30', SLOW)
  expect(fetches).toHaveLength(3)
  await expect(button).toBeDisabled()
  await expect(button.locator('[data-load-more-wait]')).toHaveText(/^0:\d\d$/)
  await expect(button).toHaveAttribute('title', /slow down/)
  expect(fetches).toHaveLength(3)
  expect(overlay.errors).toEqual([])
})

// Review: a page that failed while the check opened used to end the list as if the 100 were in.
test('PoE 1: a page that failed to load is asked for again by Load more, with no hole in the list', async ({ overlay }) => {
  const fetches = await fakeTrade(overlay.page)
  fetches.state.fail = 'r10'
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-es.txt')
  const panel = overlay.widget('price-check')
  await panel.getByRole('button', { name: 'Search', exact: true }).click()
  const count = panel.locator('[data-listing-count]')
  await expect(count).toHaveAttribute('data-shown', '10', SLOW)
  const row = moreRow(panel)
  await expect(row).toContainText('90 more of the cheapest 100', SLOW)
  await expect(row.locator('[data-load-more-end]')).toHaveCount(0)
  await row.locator('[data-load-more]').click()
  await expect(count).toHaveAttribute('data-shown', '30', SLOW)
  // The failed page's ids first, then the next: listings 0-29 in all, none twice.
  const ok = fetches.filter((_, i) => i !== 1).flat()
  expect(ok).toEqual(Array.from({ length: 30 }, (_, i) => `r${i}`))
})

test('the sticky Yours row is solid: listings never show through it', async ({ overlay }) => {
  await fakeTrade(overlay.page)
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-es.txt')
  const panel = overlay.widget('price-check')
  await panel.getByRole('button', { name: 'Search', exact: true }).click()
  await expect(panel.locator('[data-listing-count]')).toHaveAttribute('data-shown', '20', SLOW)
  // The row's class is shared with the your-unit span; only the span is see-through.
  const opacity = await panel.locator('.w-pc-table tbody').evaluate((body) => {
    const tr = document.createElement('tr')
    tr.className = 'w-pc-yours'
    tr.appendChild(document.createElement('td'))
    body.prepend(tr)
    const out = [getComputedStyle(tr).opacity, getComputedStyle(tr.firstElementChild!).opacity]
    tr.remove()
    return out
  })
  expect(opacity).toEqual(['1', '1'])
})

test('PoE 2: Load more adds the next listings of a trade2 search and goes once all are in', async ({ overlay }) => {
  const listings = Array.from({ length: 45 }, (_, i) => ({ amount: 3 + i, currency: 'exalted' }))
  const trade = await routePoe2(overlay, { listings })
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('RareRingResLife'))
  const panel = overlay.widget('price-check')
  const search = panel.getByRole('button', { name: 'Search', exact: true })
  await expect(panel).toContainText('total maximum Life', SLOW)
  if (await search.isVisible()) await search.click()
  const count = panel.locator('[data-listing-count]')
  await expect(count).toHaveAttribute('data-shown', '20', SLOW)
  await expect(count).toHaveAttribute('data-found', '45')
  const row = moreRow(panel)
  const button = row.locator('[data-load-more]')
  // Not capped: no word about the 100.
  await expect(row).toContainText('25 more to load', SLOW)
  await expect(row).not.toContainText('hands back')
  await button.click()
  await expect(count).toHaveAttribute('data-shown', '40', SLOW)
  expect(trade.fetches.every(ids => ids.every(id => id.startsWith('p2r')))).toBe(true)
  await expect(button).toHaveText('Load 5 more')
  await showEnd(overlay.page, row)
  await overlay.snap('poe2 price check load more')
  await button.click()
  await expect(count).toHaveAttribute('data-shown', '45', SLOW)
  // Every listing the search found is here: the row goes.
  await expect(row).toHaveCount(0)
  expect(trade.fetches.flat()).toHaveLength(45)
  expect(overlay.errors).toEqual([])
})
