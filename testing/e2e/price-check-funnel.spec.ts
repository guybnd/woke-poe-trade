// The listing funnel and price band under the price check's verdict
// (WOKEPOET-902, 906), in PoE 1 and PoE 2, and the one thin-market "!" the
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
  await expect(text).toHaveText('Used 7 of 10 · 2 stale, 1 price-fixer left out', SLOW)
  // The hover names each reason and the asks it left out.
  await expect(panel.getByTestId('price-funnel-left')).toHaveAttribute('title', /2 × seller offline and listing older than 3 days\n {4}.+\n1 × far under the rest, likely bait from a price fixer\n {4}2 c/)
  // Under the price: the band bar, low · high, and the thin flag under 20 used listings.
  await expect(panel.getByTestId('price-band')).toBeVisible()
  await expect(panel.getByTestId('price-band-text')).toContainText(' · ')
  await expect(panel.getByTestId('price-band-mark')).toBeVisible()
  await expect(panel.getByTestId('price-few')).toHaveText('! 7 listings')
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
  await expect(panel.getByTestId('price-funnel-text')).toHaveText('Used all 10', SLOW)
  await expect(panel.getByTestId('price-few')).toHaveText('! 10 listings')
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
  await expect(panel.getByTestId('price-funnel-text')).toHaveText('Used all 10', SLOW)
  await expect(panel).toContainText('Not worth listing')
  await expect(panel.getByTestId('price-few')).toHaveCount(0)
  await expect(panel.getByTestId('price-band')).toHaveCount(0)
  // One line's room, not the band's.
  // (Held at full height until the listings table's short wait ends.)
  await expect.poll(async () => (await panel.locator('.w-pc-funnel-room').boundingBox())!.height, SLOW).toBeLessThan(25)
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
  await expect(panel.getByTestId('price-funnel-text')).toHaveText('Used all 2', SLOW)
  await expect(panel.getByTestId('price-few')).toHaveText('! 2 listings')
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
  await expect(text).toHaveText('Used 5 of 6 · 1 price-fixer left out', SLOW)
  const band = panel.getByTestId('price-band')
  await expect(band).toBeVisible()
  await expect(panel.getByTestId('price-band-text')).toContainText(' · ')
  await expect(panel.getByTestId('price-few')).toHaveText('! 5 listings')
  await expect(panel.locator('[data-testid="price-band-text"] + img[alt="ex"]')).toBeVisible()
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

// Instant buyouts against whisper listings on the band bar (Guy, Dec 3): one tick per
// listing used, blue for instant buyouts, short grey for whispers, and a count of each.
test('PoE 1: the band bar ticks instant buyouts apart from whisper listings, with a count of each', async ({ overlay }) => {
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
  await expect(panel.getByTestId('price-funnel-text')).toHaveText('Used all 10', SLOW)
  const band = panel.getByTestId('price-band')
  await expect(band.locator('[data-tick="instant"]')).toHaveCount(4)
  await expect(band.locator('[data-tick="whisper"]')).toHaveCount(6)
  await expect(panel.getByTestId('price-band-key')).toHaveText(/4 instant\s*6 whisper/)
  await expect(panel.getByTestId('price-band-key')).toHaveAttribute('title', '4 instant buyouts, 6 whisper listings')
  await expect(band).toHaveAttribute('title', /Each tick is one listing used: blue an instant buyout/)
  // Blue and grey from the theme (--w-info, --w-dim), not new colours.
  const colours = await band.evaluate(el => {
    // Resolve the tokens where the bar is, since a theme can set them on the panel.
    const resolve = (v: string) => {
      const probe = document.createElement('i')
      probe.style.color = `var(${v})`
      el.append(probe)
      const c = getComputedStyle(probe).color
      probe.remove()
      return c
    }
    const of = (sel: string) => getComputedStyle(el.querySelector(sel)!).backgroundColor
    return { instant: of('[data-tick="instant"]'), whisper: of('[data-tick="whisper"]'), info: resolve('--w-info'), dim: resolve('--w-dim') }
  })
  expect(colours.instant).toBe(colours.info)
  expect(colours.whisper).toBe(colours.dim)
  // The key sits on the band's one line.
  const line = await panel.getByTestId('price-band-text').boundingBox()
  const key = await panel.getByTestId('price-band-key').boundingBox()
  expect(Math.abs(line!.y - key!.y)).toBeLessThan(4)
  await overlay.snap('poe1 band instant and whisper')
})

test('PoE 1: whisper listings only draw no ticks and no key', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/unique-kaoms-heart.txt')
  const panel = overlay.widget('price-check')
  await expect(panel.getByTestId('price-funnel-text')).toHaveText(/^Used/, SLOW)
  await expect(panel.getByTestId('price-band')).toBeVisible()
  await expect(panel.locator('[data-tick]')).toHaveCount(0)
  await expect(panel.getByTestId('price-band-key')).toHaveCount(0)
})

test('PoE 2: trade2 instant buyouts (gold fee, seller offline) tick blue, whispers grey', async ({ overlay }) => {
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
  await expect(panel.getByTestId('price-funnel-text')).toHaveText('Used all 5', SLOW)
  const band = panel.getByTestId('price-band')
  await expect(band.locator('[data-tick="instant"]')).toHaveCount(2)
  await expect(band.locator('[data-tick="whisper"]')).toHaveCount(3)
  await expect(panel.getByTestId('price-band-key')).toHaveText(/2 instant\s*3 whisper/)
  await overlay.snap('poe2 band instant and whisper')
})

// Review fixes: the key fits the band's one line at 130% text, hides when the
// listings used are all of one kind, and takes focus for its hover.
const fits = (panel: import('@playwright/test').Locator) => panel.getByTestId('price-band-text').locator('..').evaluate(el => {
  const key = el.querySelector('[data-testid="price-band-key"]')
  const box = el.getBoundingClientRect()
  return { over: el.scrollWidth - el.clientWidth, keyRight: key ? key.getBoundingClientRect().right - box.right : null, fit: key?.getAttribute('data-fit') ?? 'none' }
})

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game === 'poe1' ? 'PoE 1' : 'PoE 2'}: at 130% text, a thin market's "!" and the key stay on one line, never cut`, async ({ overlay }) => {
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
    await expect(panel.getByTestId('price-few')).toBeVisible(SLOW)
    await expect(panel.locator('[data-tick="instant"]').first()).toBeAttached()
    await expect.poll(async () => (await fits(panel)).over).toBeLessThanOrEqual(0)
    const f = await fits(panel)
    if (f.keyRight != null) expect(f.keyRight).toBeLessThanOrEqual(0.5)
    // The band's text stays one line: same height as at 100% times the scale, no second row.
    const h = (await panel.getByTestId('price-band-text').locator('..').boundingBox())!.height
    expect(h).toBeLessThan(14 * 1.3 + 2)
    await overlay.snap(`${game} band key at 130 percent`)
    // A narrower panel: the key drops its words, then itself, rather than being cut.
    const box = panel.getByTestId('price-band-text').locator('../..')
    await box.evaluate(el => { el.style.width = '190px' })
    // (The range and "!" are the band's own text; only the key steps aside for them.)
    const keyWhole = async () => { const r = await fits(panel); return r.keyRight == null || r.keyRight <= 0.5 }
    await expect.poll(async () => (await fits(panel)).fit).not.toBe('full')
    await expect.poll(keyWhole).toBe(true)
    await box.evaluate(el => { el.style.width = '120px' })
    await expect.poll(async () => (await fits(panel)).fit).toBe('none')
    await box.evaluate(el => { el.style.width = '' })
    await expect.poll(async () => (await fits(panel)).fit).toBe(f.fit)
  })
}

test('PoE 2: every listing used an instant buyout draws no ticks and no key', async ({ overlay }) => {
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
  await expect(panel.getByTestId('price-funnel-text')).toHaveText('Used all 4', SLOW)
  await expect(panel.getByTestId('price-band')).toBeVisible()
  await expect(panel.locator('[data-tick]')).toHaveCount(0)
  await expect(panel.getByTestId('price-band-key')).toHaveCount(0)
})

test('PoE 1: the key takes keyboard focus for its hover', async ({ overlay }) => {
  const fetched = JSON.parse(readFileSync(new URL('../fixtures/http/www.pathofexile.com/api/trade/fetch/_any.json', import.meta.url), 'utf-8'))
  for (const i of [0, 3]) Object.assign(fetched.result[i].listing, { fee: 120, method: 'psapi', hideout_token: `token${i}` })
  await overlay.page.route('**/api/trade/fetch/**', route => route.fulfill({
    contentType: 'application/json',
    headers: { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' },
    body: JSON.stringify(fetched)
  }))
  await overlay.boot()
  await overlay.copyItem('items/unique-kaoms-heart.txt')
  const key = overlay.widget('price-check').getByTestId('price-band-key')
  await expect(key).toHaveAttribute('tabindex', '0', SLOW)
  await key.focus()
  await expect(key).toBeFocused()
})
