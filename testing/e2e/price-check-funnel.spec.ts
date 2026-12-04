// The listings on the price check's one verdict row (WOKEPOET-902, 906, 933): the
// cheapest and priciest listing used with a mini histogram between them (Guy's picks
// B + G, Dec 4), in PoE 1 and PoE 2, and the Market's thin-market "!".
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
  const hist = panel.getByTestId('price-band')
  await expect(hist).toHaveAttribute('data-used', '7', SLOW)
  await expect(hist).toHaveAttribute('data-seen', '10')
  // The ends' hover says what was left out, then names each reason and the asks it left out.
  await expect(panel.getByTestId('price-band-low')).toHaveAttribute('title', /\nUsed 7 of 10 · 2 stale, 1 price-fixer left out\n2 × seller offline and listing older than 3 days\n {4}.+\n1 × far under the rest, likely bait from a price fixer\n {4}2 c/)
  await expect(panel.getByTestId('price-band-low')).not.toBeEmpty()
  await expect(panel.getByTestId('price-band-high')).not.toBeEmpty()
  // One column per listing used (7, under 8), the price's column bright.
  const cols = hist.locator('[data-col]')
  await expect(cols).toHaveCount(7)
  const counts = await cols.evaluateAll(els => els.map(e => Number(e.getAttribute('data-count'))))
  expect(counts.reduce((a, b) => a + b, 0)).toBe(7)
  await expect(hist.locator('[data-me]')).toHaveCount(1)
  await expect(hist.locator('[data-me]')).toHaveAttribute('title', /^\d+ listings? at .+ to .+\nThe price is in this column$/)
  // The histogram stands in for the badge and the "!": neither is on the row.
  await expect(panel.getByTestId('price-few')).toHaveCount(0)
  await expect(hist).toHaveAttribute('title', /^(Thin|OK|Solid): /)
  // One row: the listings sit beside the row's chevron, not under the price.
  const chip = (await panel.getByTitle('Show more detail and what drives the price').boundingBox())!
  const listings = (await panel.getByTestId('price-listings').boundingBox())!
  expect(Math.abs((chip.y + chip.height / 2) - (listings.y + listings.height / 2))).toBeLessThan(6)
  await overlay.snap('poe1 listing funnel')
})

test('PoE 1: every listing asking the same draws no histogram: the count and the badge show', async ({ overlay }) => {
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
  await expect(panel.getByTestId('price-band')).toHaveCount(0)
  await expect(panel.getByText(/^(Thin|OK|Solid)$/)).toBeVisible()
})

test('PoE 1: "Not worth listing" keeps the funnel line only: no histogram', async ({ overlay }) => {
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

test('PoE 2: two listings draw no histogram: the count and the badge show', async ({ overlay }) => {
  await routePoe2(overlay, { listings: [{ amount: 300, currency: 'exalted' }, { amount: 320, currency: 'exalted' }] })
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('RareRingResLife'))
  const panel = overlay.widget('price-check')
  const button = panel.getByRole('button', { name: 'Search', exact: true })
  await expect(panel).toContainText('total maximum Life', SLOW)
  if (await button.isVisible()) await button.click()
  await expect(panel.getByTestId('price-funnel-text')).toHaveText('2 used', SLOW)
  await expect(panel.getByTestId('price-band')).toHaveCount(0)
  await expect(panel.getByText(/^(Thin|OK|Solid)$/)).toBeVisible()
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
  const band = panel.getByTestId('price-band')
  await expect(band).toHaveAttribute('data-used', '5', SLOW)
  await expect(panel.getByTestId('price-band-low')).toHaveAttribute('title', /\nUsed 5 of 6 · 1 price-fixer left out/)
  await expect(panel.getByTestId('price-band-low')).toHaveText('300')
  await expect(panel.getByTestId('price-band-high')).toHaveText('400')
  // Each column's hover reads in exalts. The slices cover the band (p10 to p90), so the
  // cheapest listing joins the first column, whose words still reach down to it.
  await expect(band.locator('[data-col]').first()).toHaveAttribute('title', /^2 listings at 300 ex to 32\d ex/)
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

// Instant buyouts against whisper listings (Guy, Dec 3): each column's hover counts them.
const instantIn = (band: import('@playwright/test').Locator) => band.locator('[data-col]').evaluateAll(els => els.reduce((n, e) => {
  const t = e.getAttribute('title') ?? ''
  const m = t.match(/, (\d+) instant buyouts?/) ?? (t.match(/^(\d+) listings? .*all instant buyouts/) ?? (/an instant buyout/.test(t) ? [0, '1'] : null))
  return n + (m ? Number(m[1]) : 0)
}, 0))

test('PoE 1: the histogram columns count instant buyouts apart from whisper listings in their hover', async ({ overlay }) => {
  const fetched = JSON.parse(readFileSync(new URL('../fixtures/http/www.pathofexile.com/api/trade/fetch/_any.json', import.meta.url), 'utf-8'))
  // Four of the ten as the trade site sends instant buyouts: a fee and a hideout token.
  for (const i of [0, 3, 5, 7]) Object.assign(fetched.result[i].listing, { fee: 120, method: 'psapi', hideout_token: `token${i}` })
  await overlay.page.route('**/api/trade/fetch/**', route => route.fulfill({
    contentType: 'application/json',
    headers: { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' },
    body: JSON.stringify(fetched)
  }))
  await overlay.boot()
  await overlay.copyItem('items/unique-kaoms-heart.txt')
  const panel = overlay.widget('price-check')
  const band = panel.getByTestId('price-band')
  await expect(band).toHaveAttribute('data-used', '10', SLOW)
  await expect(band.locator('[data-col]')).toHaveCount(8)
  expect(await instantIn(band)).toBe(4)
  // One row even with the instant-buyout lead: the listings sit level with the chevron.
  const chev = (await panel.getByTitle('Show more detail and what drives the price').boundingBox())!
  const lst = (await panel.getByTestId('price-listings').boundingBox())!
  expect(Math.abs((chev.y + chev.height / 2) - (lst.y + lst.height / 2))).toBeLessThan(6)
  // A thin market draws the histogram faded (the price's column still bright), in place of the Thin badge.
  if (await band.getAttribute('data-confidence') === 'low') {
    expect(Number(await band.locator('[data-col]:not([data-me])').first().evaluate(el => getComputedStyle(el).opacity))).toBeLessThan(1)
    expect(Number(await band.locator('[data-me]').evaluate(el => getComputedStyle(el).opacity))).toBe(1)
  }
  await overlay.snap('poe1 band instant and whisper')
})

test('PoE 2: trade2 instant buyouts (gold fee, seller offline) count as instant in the columns', async ({ overlay }) => {
  await routePoe2(overlay, {
    listings: [
      { amount: 300, currency: 'exalted', fee: 2000, ageDays: 20 }, { amount: 320, currency: 'exalted' },
      { amount: 340, currency: 'exalted', fee: 2000 }, { amount: 360, currency: 'exalted' }, { amount: 400, currency: 'exalted' }
    ]
  })
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('RareRingResLife'))
  const panel = overlay.widget('price-check')
  const button = panel.getByRole('button', { name: 'Search', exact: true })
  await expect(panel).toContainText('total maximum Life', SLOW)
  if (await button.isVisible()) await button.click()
  // The 20-day-old instant buyout from an offline seller is still used.
  const band = panel.getByTestId('price-band')
  await expect(band).toHaveAttribute('data-used', '5', SLOW)
  expect(await instantIn(band)).toBe(2)
  await overlay.snap('poe2 band instant and whisper')
})

// At 130% text nothing on the one row reaches past the panel, and the listings stay one line.
const fits = (panel: import('@playwright/test').Locator) => panel.getByTestId('price-listings').evaluate(el => {
  const row = el.closest('[class*="row"]') ?? el.parentElement!
  const box = row.getBoundingClientRect()
  const right = Math.max(...[...row.querySelectorAll('*')].map(c => c.getBoundingClientRect().right))
  return { over: right - box.right }
})

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game === 'poe1' ? 'PoE 1' : 'PoE 2'}: at 130% text, the histogram row is never cut`, async ({ overlay }) => {
    await overlay.page.addInitScript(() => { try { localStorage.setItem('woke.textScale', '130') } catch {} })
    if (game === 'poe1') {
      const fetched = JSON.parse(readFileSync(new URL('../fixtures/http/www.pathofexile.com/api/trade/fetch/_any.json', import.meta.url), 'utf-8'))
      fetched.result[2].listing.price = { type: '~price', amount: 2, currency: 'chaos' }
      for (const i of [0, 3, 5]) Object.assign(fetched.result[i].listing, { fee: 120, method: 'psapi', hideout_token: `token${i}` })
      await overlay.page.route('**/api/trade/fetch/**', route => route.fulfill({
        contentType: 'application/json',
        headers: { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' },
        body: JSON.stringify(fetched)
      }))
      await overlay.boot()
      await overlay.copyItem('items/unique-kaoms-heart.txt')
    } else {
      await routePoe2(overlay, {
        listings: [
          { amount: 300, currency: 'exalted', fee: 2000 }, { amount: 320, currency: 'exalted' },
          { amount: 340, currency: 'exalted', fee: 2000 }, { amount: 360, currency: 'exalted' }, { amount: 400, currency: 'exalted' }
        ]
      })
      await overlay.boot({ game: 'poe2', patch: poe2League })
      await overlay.copyItem(poe2Item('RareRingResLife'))
      const button = overlay.widget('price-check').getByRole('button', { name: 'Search', exact: true })
      await expect(overlay.widget('price-check')).toContainText('total maximum Life', SLOW)
      if (await button.isVisible()) await button.click()
    }
    const panel = overlay.widget('price-check')
    await expect(panel.getByTestId('price-band')).toBeVisible(SLOW)
    await expect.poll(async () => (await fits(panel)).over).toBeLessThanOrEqual(0)
    const h = (await panel.getByTestId('price-listings').boundingBox())!.height
    expect(h).toBeLessThan(30) // one line at 130% is about 26px, two would be over 40
    await overlay.snap(`${game} band key at 130 percent`)
  })
}

test('PoE 2: every listing used an instant buyout says so in each column', async ({ overlay }) => {
  await routePoe2(overlay, {
    listings: [
      { amount: 300, currency: 'exalted', fee: 2000 }, { amount: 320, currency: 'exalted', fee: 2000 },
      { amount: 340, currency: 'exalted', fee: 2000 }, { amount: 360, currency: 'exalted', fee: 2000 }
    ]
  })
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('RareRingResLife'))
  const panel = overlay.widget('price-check')
  const button = panel.getByRole('button', { name: 'Search', exact: true })
  await expect(panel).toContainText('total maximum Life', SLOW)
  if (await button.isVisible()) await button.click()
  const band = panel.getByTestId('price-band')
  await expect(band).toHaveAttribute('data-used', '4', SLOW)
  await expect(band.locator('[data-col][data-count="1"]').first()).toHaveAttribute('title', /an instant buyout/)
  expect(await instantIn(band)).toBe(4)
})
