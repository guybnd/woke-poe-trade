// The listing funnel and price band on the price check's one verdict row
// (WOKEPOET-902, 906, 933), in PoE 1 and PoE 2, and the one thin-market "!" the
// price check and the Market share.
import { readFileSync } from 'fs'
import { test, expect } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

const SLOW = { timeout: 20_000 }

test('PoE 1: the verdict says how many listings it used, why the rest were left out, and their range', async ({ overlay }) => {
  // The recorded listings, with one 2c bait under the rest and two sellers
  // gone offline on listings weeks old.
  const fetched = JSON.parse(readFileSync(new URL('../fixtures/http/www.pathofexile.com/api/trade/fetch/_any.json', import.meta.url), 'utf-8'))
  fetched.result[2].listing.price = { type: '~price', amount: 2, currency: 'chaos' }
  for (const r of fetched.result.slice(8)) r.listing.account = { ...r.listing.account, online: null }
  await overlay.page.route('**/api/trade/fetch/**', route => route.fulfill({
    contentType: 'application/json',
    headers: { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' },
    body: JSON.stringify(fetched)
  }))
  await overlay.boot()
  await overlay.copyItem('items/unique-kaoms-heart.txt')
  const panel = overlay.widget('price-check')
  const text = panel.getByTestId('price-funnel-text')
  await expect(text).toHaveText('7 of 10 used', SLOW)
  // The hover says what was left out, then names each reason and the asks it left out.
  await expect(text).toHaveAttribute('title', /^Used 7 of 10 · 2 stale, 1 price-fixer left out\n2 × seller offline and listing older than 3 days\n {4}.+\n1 × far under the rest, likely bait from a price fixer\n {4}2 c/)
  // On the price's row: the band (low, bar, high), and the thin flag under 20 used listings.
  await expect(panel.getByTestId('price-band')).toBeVisible()
  await expect(panel.getByTestId('price-band-low')).not.toBeEmpty()
  await expect(panel.getByTestId('price-band-high')).not.toBeEmpty()
  await expect(panel.getByTestId('price-band-mark')).toBeVisible()
  await expect(panel.getByTestId('price-few')).toHaveText('!7')
  // One row: the listings sit beside the row's chevron, not under the price.
  const chip = (await panel.getByTitle('Show more detail and what drives the price').boundingBox())!
  const listings = (await panel.getByTestId('price-listings').boundingBox())!
  expect(Math.abs((chip.y + chip.height / 2) - (listings.y + listings.height / 2))).toBeLessThan(6)
  await overlay.snap('poe1 listing funnel')
})

test('PoE 1: every listing asking the same draws no band, but keeps the few-listings "!"', async ({ overlay }) => {
  const fetched = JSON.parse(readFileSync(new URL('../fixtures/http/www.pathofexile.com/api/trade/fetch/_any.json', import.meta.url), 'utf-8'))
  for (const r of fetched.result) r.listing.price = { type: '~price', amount: 200, currency: 'chaos' }
  await overlay.page.route('**/api/trade/fetch/**', route => route.fulfill({
    contentType: 'application/json',
    headers: { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' },
    body: JSON.stringify(fetched)
  }))
  await overlay.boot()
  await overlay.copyItem('items/unique-kaoms-heart.txt')
  const panel = overlay.widget('price-check')
  await expect(panel.getByTestId('price-funnel-text')).toHaveText('10 used', SLOW)
  await expect(panel.getByTestId('price-few')).toHaveText('!10')
  await expect(panel.getByTestId('price-band')).toHaveCount(0)
})

test('PoE 1: "Not worth listing" keeps the funnel line only: no band, no few-listings "!"', async ({ overlay }) => {
  const fetched = JSON.parse(readFileSync(new URL('../fixtures/http/www.pathofexile.com/api/trade/fetch/_any.json', import.meta.url), 'utf-8'))
  for (const r of fetched.result) r.listing.price = { type: '~price', amount: 1, currency: 'chaos' }
  await overlay.page.route('**/api/trade/fetch/**', route => route.fulfill({
    contentType: 'application/json',
    headers: { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' },
    body: JSON.stringify(fetched)
  }))
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-es.txt')
  const panel = overlay.widget('price-check')
  await panel.getByRole('button', { name: 'Search', exact: true }).click()
  await expect(panel.getByTestId('price-funnel-text')).toHaveText('10 used', SLOW)
  await expect(panel).toContainText('Not worth listing')
  await expect(panel.getByTestId('price-few')).toHaveCount(0)
  await expect(panel.getByTestId('price-band')).toHaveCount(0)
  await overlay.snap('poe1 not worth listing funnel')
})

test('PoE 2: two listings draw no band, but keep the few-listings "!"', async ({ overlay }) => {
  await routePoe2(overlay, { listings: [{ amount: 300, currency: 'exalted' }, { amount: 320, currency: 'exalted' }] })
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('RareRingResLife'))
  const panel = overlay.widget('price-check')
  const button = panel.getByRole('button', { name: 'Search', exact: true })
  await expect(panel).toContainText('total maximum Life', SLOW)
  if (await button.isVisible()) await button.click()
  await expect(panel.getByTestId('price-funnel-text')).toHaveText('2 used', SLOW)
  await expect(panel.getByTestId('price-few')).toHaveText('!2')
  await expect(panel.getByTestId('price-band')).toHaveCount(0)
})

test('PoE 2: the funnel and range read trade2 listings in exalts', async ({ overlay }) => {
  await routePoe2(overlay, {
    listings: [
      { amount: 2, currency: 'exalted' },
      { amount: 300, currency: 'exalted' }, { amount: 320, currency: 'exalted' }, { amount: 340, currency: 'exalted' },
      { amount: 360, currency: 'exalted' }, { amount: 400, currency: 'exalted' }
    ]
  })
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('RareRingResLife'))
  const panel = overlay.widget('price-check')
  const button = panel.getByRole('button', { name: 'Search', exact: true })
  await expect(panel).toContainText('total maximum Life', SLOW)
  if (await button.isVisible()) await button.click()
  const text = panel.getByTestId('price-funnel-text')
  await expect(text).toHaveText('5 of 6 used', SLOW)
  await expect(text).toHaveAttribute('title', /^Used 5 of 6 · 1 price-fixer left out/)
  const band = panel.getByTestId('price-band')
  await expect(band).toBeVisible()
  await expect(panel.getByTestId('price-band-low')).not.toBeEmpty()
  await expect(panel.getByTestId('price-few')).toHaveText('!5')
  await expect(panel.locator('[data-testid="price-band-coin"][alt="ex"]')).toBeVisible()
  await overlay.snap('poe2 listing funnel')
})

test('PoE 2: the Market marks thin poe.ninja prices with the same "!" as the price check', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot({
    game: 'poe2',
    patch: poe2League,
    overlayActive: true,
    widgets: [{ wmType: 'woke-market-tracker', wmWants: 'show', wmFlags: ['uninitialized'], anchor: { pos: 'tl', x: 20, y: 12 } }]
  })
  const panel = overlay.widget('woke-market-tracker')
  const side = panel.getByRole('navigation', { name: 'Categories' })
  await expect(side.getByRole('button', { name: /^Currency\s*\d+$/ })).toBeVisible(SLOW)
  await side.getByRole('button', { name: /^Currency/ }).click()
  // Vaal Siphoner traded 0.012 div on poe.ninja: thin. Exalted Orb traded 307 div: not.
  const thin = panel.locator('.w-row', { hasText: 'Vaal Siphoner' }).first()
  await expect(thin.locator('[data-thin]')).toHaveAttribute('title', 'Thin market: only 0.012 div traded on poe.ninja, so one listing can set it.', SLOW)
  await expect(panel.locator('.w-row', { hasText: 'Exalted Orb' }).first().locator('[data-thin]')).toHaveCount(0)
  await panel.locator('.w-row', { hasText: 'Vaal Siphoner' }).first().scrollIntoViewIfNeeded()
  await overlay.snap('poe2 market thin mark')
})
