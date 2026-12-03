// The Market window's Map tab (WOKEPOET-913): the market as tiles, sized by
// traded value and coloured by the 24h move; a tile opens its price history,
// a category tile its page in Prices. A second map, Uniques, sizes uniques by
// what is listed of them. PoE 1 reads both from poe.ninja's exchange and
// unique pages; PoE 2's come with its prices.
import fs from 'node:fs'
import type { Page, Route } from '@playwright/test'
import { test, expect, FIXTURES } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

const MARKET = { wmType: 'woke-market-tracker', wmWants: 'show', wmFlags: ['uninitialized'], anchor: { pos: 'tl', x: 20, y: 12 } }

// The recorded download, with 24h moves on a few real items: poe.ninja's line
// is % against a week ago, today last.
const MOVES: Record<string, Array<number>> = {
  'Divine Orb': [0, 0, 0, 0, 0, 2, 5],
  'Exalted Orb': [0, 0, 0, 0, 0, 10, 0],
  Mageblood: [0, 0, 0, 0, 0, 0, 14],
  'The Doctor': [0, 0, 0, 0, 0, 0, -25]
}

// A poe.ninja exchange overview: [name, chaos, chaos traded a day].
const exchange = (rows: Array<[string, number, number]>) => ({
  core: { items: [], rates: { divine: 1 / 180 }, primary: 'chaos', secondary: 'divine' },
  items: rows.map(([name]) => ({ id: name.toLowerCase().replace(/\W+/g, '-'), name })),
  lines: rows.map(([name, chaos, traded]) => ({ id: name.toLowerCase().replace(/\W+/g, '-'), primaryValue: chaos, volumePrimaryValue: traded }))
})

const EXCHANGE: Record<string, unknown> = {
  Currency: exchange([['Divine Orb', 180, 900_000], ['Exalted Orb', 12, 240_000], ['Orb of Annulment', 6, 60_000], ['Orb of Alchemy', 0.4, 400]]),
  DivinationCard: exchange([['The Doctor', 900, 180_000], ['The Apothecary', 1800, 90_000], ['Rain of Chaos', 0.5, 300]]),
  Essence: exchange([['Deafening Essence of Misery', 6, 3600], ['Deafening Essence of Envy', 4, 2400], ['Deafening Essence of Dread', 3.5, 2000]])
}
// Realistic listings: hundreds of Headhunters at 40k+ would dwarf every traded
// item, so uniques have their own map. (The recorded download files Headhunter
// under UniqueArmour.)
const UNIQUES: Record<string, unknown> = {
  UniqueAccessory: {
    lines: [
      { name: 'Mageblood', detailsId: 'mageblood-heavy-belt', listingCount: 168, chaosValue: 36_000 },
      { name: 'The Will of Xoph', detailsId: 'the-will-of-xoph-enthalpic-ring', listingCount: 60, chaosValue: 40 }
    ]
  },
  UniqueArmour: {
    lines: [
      { name: 'Headhunter', detailsId: 'headhunter-leather-belt', listingCount: 412, chaosValue: 45_000 },
      { name: "Kaom's Heart", detailsId: 'kaoms-heart-glorious-plate', listingCount: 320, chaosValue: 15 }
    ]
  }
}

async function routePoe1 (page: Page) {
  const dense = JSON.parse(fs.readFileSync(`${FIXTURES}/http/poe.ninja/poe1/api/economy/current/dense/overviews.json`, 'utf8'))
  for (const o of [...dense.currencyOverviews, ...dense.itemOverviews]) {
    for (const l of o.lines) if (MOVES[l.name]) l.graph = MOVES[l.name]
  }
  await page.route('**/dense/overviews*', route => route.fulfill({ contentType: 'application/json', body: JSON.stringify(dense) }))
  const scarabs = fs.readFileSync(`${FIXTURES}/http/poe.ninja/poe1/api/economy/exchange/current/overview.json`, 'utf8')
  await page.route('**/poe.ninja/poe1/api/economy/exchange/current/overview*', (route: Route) => {
    const type = new URL(route.request().url()).searchParams.get('type') ?? ''
    // Scarabs: poe.ninja's real reply.
    if (type === 'Scarab') return route.fulfill({ contentType: 'application/json', body: scarabs })
    return route.fulfill({ json: EXCHANGE[type] ?? exchange([]) })
  })
  await page.route('**/poe.ninja/poe1/api/economy/stash/current/item/overview*', (route: Route) => {
    const type = new URL(route.request().url()).searchParams.get('type') ?? ''
    return route.fulfill({ json: UNIQUES[type] ?? { lines: [] } })
  })
}

test('PoE 1: the Map tab sizes tiles by traded value and opens price history', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await routePoe1(overlay.page)
  await overlay.boot({ overlayActive: true, widgets: [MARKET] })
  const panel = overlay.widget('woke-market-tracker')
  await panel.getByRole('tab', { name: 'Map' }).click()
  const map = panel.getByRole('group', { name: 'Market map' })
  const divine = map.getByRole('button', { name: /^Divine Orb,/ })
  await expect(divine).toBeVisible({ timeout: 20_000 })
  await expect(panel).toContainText('Size: traded value · colour: 24h change, −20% to +20%')

  // The most traded item is the biggest tile. Uniques aren't on this map, however much is listed.
  const sizeOf = async (name: RegExp) => map.getByRole('button', { name }).evaluate(el => el.getBoundingClientRect().width * el.getBoundingClientRect().height)
  expect(await sizeOf(/^Divine Orb,/)).toBeGreaterThan(await sizeOf(/^Exalted Orb,/))
  await expect(map.getByRole('button', { name: /^Exalted Orb, −9/ })).toBeVisible()
  await expect(map.getByRole('button', { name: /^(Headhunter|Mageblood),/ })).toHaveCount(0)
  // Colour: up is green, down red, from the theme's own colours.
  const bg = (name: RegExp) => map.getByRole('button', { name }).evaluate(el => el.getAttribute('style') ?? '')
  expect(await bg(/^Divine Orb,/)).toContain('--w-up')
  expect(await bg(/^The Doctor,/)).toContain('--w-down')
  // The smallest categories share one Other tile.
  await expect(map.getByRole('img', { name: /^Other,/ })).toBeVisible()
  await overlay.snap('market map')

  // Hover: the item's tooltip.
  await divine.hover()
  await expect(overlay.page.getByRole('tooltip')).toContainText('Divine Orb')

  // Click: its price history under the map.
  await divine.click()
  await expect(divine).toHaveAttribute('aria-pressed', 'true')
  await expect(panel.getByRole('button', { name: 'Close price history' })).toBeVisible()
  await expect(panel.getByRole('button', { name: '7 days', exact: true })).toBeVisible()
  await expect(panel.getByRole('img', { name: /Price history, 7 days/ })).toBeVisible()
  await overlay.snap('market map history')
  await panel.getByRole('button', { name: 'Close price history' }).click()
  await expect(panel.getByRole('button', { name: 'Close price history' })).toHaveCount(0)

  // Uniques: their own map, sized by what is listed.
  await panel.getByRole('button', { name: 'Uniques', exact: true }).click()
  const hh = map.getByRole('button', { name: /^Headhunter,/ })
  await expect(hh).toBeVisible({ timeout: 20_000 })
  await expect(panel).toContainText('Size: listed value (listings × price) · colour: 24h change, −20% to +20%')
  await expect(map.getByRole('button', { name: /^Divine Orb,/ })).toHaveCount(0)
  expect(await sizeOf(/^Headhunter,/)).toBeGreaterThan(await sizeOf(/^Mageblood,/))
  await expect(map.getByRole('button', { name: /^Mageblood, \+14%/ })).toBeVisible()
  expect(await bg(/^Mageblood,/)).toContain('--w-up')
  await hh.hover()
  await expect(overlay.page.getByRole('tooltip')).toContainText('Headhunter')
  await hh.click()
  await expect(panel.getByRole('button', { name: 'Close price history' })).toBeVisible()
  await expect(panel).toContainText('Listed')
  await overlay.snap('market map uniques')
  await panel.getByRole('button', { name: 'Traded', exact: true }).click()
  await expect(divine).toBeVisible()

  // The small essences share one tile; it opens them in Prices.
  await map.getByRole('button', { name: /^Essences,/ }).click()
  await expect(panel.getByRole('tab', { name: 'Prices' })).toHaveAttribute('aria-selected', 'true')
  await expect(panel.getByRole('searchbox')).toHaveAttribute('placeholder', 'Filter Essences')
  expect(overlay.errors).toEqual([])
})

test('a hidden Market window on the Map tab asks poe.ninja nothing', async ({ overlay }) => {
  const asked: string[] = []
  await overlay.page.route('**/poe.ninja/poe1/api/economy/exchange/**', route => { asked.push(route.request().url()); return route.fulfill({ json: exchange([]) }) })
  await overlay.page.route('**/poe.ninja/poe1/api/economy/stash/**', route => { asked.push(route.request().url()); return route.fulfill({ json: { lines: [] } }) })
  await overlay.boot({
    widgets: [{
      wmType: 'woke-market-tracker', wmWants: 'hide', wmFlags: ['invisible-on-blur'], wmTitle: 'Market', anchor: { pos: 'tl', x: 20, y: 12 },
      view: 'map', period: '24h', minChaos: 5, typeFilter: '', watchlist: []
    }]
  })
  await overlay.page.waitForTimeout(3000)
  expect(asked).toEqual([])
  expect(overlay.errors).toEqual([])
})

test('a minimized Market window on the Map tab asks poe.ninja nothing', async ({ overlay }) => {
  const asked: string[] = []
  await overlay.page.route('**/poe.ninja/poe1/api/economy/exchange/**', route => { asked.push(route.request().url()); return route.fulfill({ json: exchange([]) }) })
  await overlay.page.route('**/poe.ninja/poe1/api/economy/stash/**', route => { asked.push(route.request().url()); return route.fulfill({ json: { lines: [] } }) })
  await overlay.boot({
    overlayActive: true,
    widgets: [{
      wmType: 'woke-market-tracker', wmWants: 'show', wokeMinimized: true, wmTitle: 'Market', anchor: { pos: 'tl', x: 20, y: 12 },
      view: 'map', period: '24h', minChaos: 5, typeFilter: '', watchlist: []
    }]
  })
  await overlay.page.waitForTimeout(3000)
  expect(asked).toEqual([])
  expect(overlay.errors).toEqual([])
})

test('PoE 1: a category that does not load is named, the rest still show', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await routePoe1(overlay.page)
  await overlay.page.route('**/poe.ninja/poe1/api/economy/exchange/current/overview*type=Essence*', route => route.fulfill({ status: 503, body: 'down' }))
  await overlay.boot({ overlayActive: true, widgets: [MARKET] })
  const panel = overlay.widget('woke-market-tracker')
  await panel.getByRole('tab', { name: 'Map' }).click()
  const map = panel.getByRole('group', { name: 'Market map' })
  await expect(map.getByRole('button', { name: /^Divine Orb,/ })).toBeVisible({ timeout: 20_000 })
  await expect(panel).toContainText("Some categories didn't load (Essences)")
  await expect(map.getByRole('button', { name: /^Essences,/ })).toHaveCount(0)
  expect(overlay.errors).toEqual([])
})

test('PoE 2: the Map tab reads the volumes that come with its prices', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await routePoe2(overlay)
  // PoE 2 never asks PoE 1's pages.
  const poe1Asks: string[] = []
  await overlay.page.route('**/poe.ninja/poe1/api/economy/exchange/**', route => { poe1Asks.push(route.request().url()); return route.fulfill({ status: 404, json: {} }) })
  await overlay.boot({ game: 'poe2', overlayActive: true, widgets: [MARKET], patch: poe2League })
  const panel = overlay.widget('woke-market-tracker')
  await panel.getByRole('tab', { name: 'Map' }).click()
  const map = panel.getByRole('group', { name: 'Market map' })
  await expect(map.getByRole('button').first()).toBeVisible({ timeout: 20_000 })
  expect(await map.getByRole('button').count()).toBeGreaterThan(5)
  await expect(panel).toContainText('Size: traded value · colour: 24h change, −20% to +20%')
  await overlay.snap('poe2 market map')
  const first = map.getByRole('button').first()
  await first.click()
  await expect(panel.getByRole('button', { name: 'Close price history' })).toBeVisible()
  await overlay.snap('poe2 market map history')

  // Uniques: poe.ninja's PoE 2 unique pages give listing counts, so the map shows there too.
  await panel.getByRole('button', { name: 'Uniques', exact: true }).click()
  await expect(panel).toContainText('Size: listed value (listings × price)')
  await expect(map.getByRole('button', { name: /^Mageblood,/ })).toBeVisible({ timeout: 20_000 })
  expect(await map.getByRole('button').count()).toBeGreaterThan(1)
  await map.getByRole('button', { name: /^Mageblood,/ }).click()
  await expect(panel.getByRole('button', { name: 'Close price history' })).toBeVisible()
  await overlay.snap('poe2 market map uniques')
  expect(poe1Asks).toEqual([])
  expect(overlay.errors).toEqual([])
})
