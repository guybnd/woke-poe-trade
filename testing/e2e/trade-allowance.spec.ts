// The trade allowance (Guy's picks D2 / A2 / L2 and his item type chart
// with Exclude): the price check's thin bar past half, its hover card by
// tool and item type, the lockout error that says why, and in PoE 2 the
// stash sync's Exclude and Pause sync, and the Net worth meter. The fixture
// proxy stands in for main's own, so the spec feeds the store the trade
// site's real headers (as of 8 Dec) itself.
import type { Page } from '@playwright/test'
import { test, expect, type FakeApp, pressSearch, signInStash } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

const FETCH = (hits: number) => ({ 'x-rate-limit-policy': 'trade-fetch-request-limit', 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '12:4:60,100:300:300', 'x-rate-limit-ip-state': `2:4:0,${hits}:300:0` })
const SEARCH = (hits: number, minute = 3, penalty = 0) => ({ 'x-rate-limit-policy': 'trade-search-request-limit', 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '15:60:120,60:300:1800', 'x-rate-limit-ip-state': `${minute}:60:${penalty},${hits}:300:0` })

type Tool = 'price-check' | 'other' | 'stash-sync'
function feed (app: FakeApp, kind: 'search' | 'fetch', n: number, tool: Tool, category: string | null, headers: Record<string, string>) {
  for (let i = 0; i < n; i++) {
    app.tradeAllowance.record(kind, 200, headers, tool === 'stash-sync' ? { source: 'stash-sync', category } : { source: 'overlay', tool, category })
  }
}

// A 429 to the price check's next search, as the site sends it.
async function lockSearch (page: Page, game: 'trade' | 'trade2') {
  await page.route(`**/api/${game}/search/**`, route => route.fulfill({
    status: 429,
    contentType: 'application/json',
    headers: { ...SEARCH(16, 16, 58), 'retry-after': '58' },
    body: JSON.stringify({ error: { code: 3, message: 'Rate limit exceeded' } })
  }))
}

test('PoE 1: the price check bar past half, its card by tool and item type, and a lockout that says why', async ({ overlay, fakeApp }) => {
  test.skip(!!process.env.WOKE_NATIVE_HOST, 'the app counts its own trade calls (crates/background), not the fake app\'s')
  fakeApp.tradeAllowance.clear()
  await overlay.boot()
  // 46 price check reads (30 on rare gloves) and 8 from other tools: 64 of 100 in 5 minutes.
  feed(fakeApp, 'search', 6, 'price-check', 'Rare gloves', SEARCH(13))
  feed(fakeApp, 'search', 3, 'price-check', 'Divination cards', SEARCH(13))
  feed(fakeApp, 'search', 2, 'price-check', '=Auxium', SEARCH(13))
  feed(fakeApp, 'search', 2, 'other', null, SEARCH(13))
  feed(fakeApp, 'fetch', 30, 'price-check', 'Rare gloves', FETCH(64))
  feed(fakeApp, 'fetch', 8, 'price-check', 'Divination cards', FETCH(64))
  feed(fakeApp, 'fetch', 8, 'price-check', '=Auxium', FETCH(64))
  feed(fakeApp, 'fetch', 8, 'other', null, FETCH(64))

  await overlay.copyItem('items/rare-belt-catalysed.txt')
  const panel = overlay.widget('price-check')
  const bar = panel.locator('[data-allowance="bar"]')
  await expect(bar).toContainText('Item reads 64/100 · 5 min')
  await expect(bar.locator('.w-warn')).toHaveCount(1)
  await bar.locator('[data-allowance-kind]').hover()
  const card = overlay.page.locator('[data-allowance-card]')
  await expect(card).toContainText('Price check')
  await expect(card).toContainText('Other tools')
  // No stash sync in PoE 1: no sync row, no Exclude, no Pause.
  await expect(card.locator('[data-allowance-tool="stash-sync"]')).toHaveCount(0)
  await expect(card.locator('[data-allowance-type]')).toHaveText([/Rare gloves\s*30/, /Divination cards\s*8/, /Auxium\s*8/])
  await expect(card.locator('[data-allowance-exclude], [data-allowance-pause]')).toHaveCount(0)
  // A unique keeps its item tooltip.
  await expect(card.locator('[data-allowance-type="=Auxium"] [data-item-tip]')).toHaveCount(1)
  // Round-2 polish (ta-card): the advice is an amber chip with its sentence in the hover,
  // the used share a ring in the head and the time to clear a clock beside it.
  const advice = card.locator('[data-allowance-advice]')
  await expect(advice).toHaveCount(1)
  await expect(advice).toContainText('Rare gloves 30')
  await expect(advice).toHaveAttribute('title', 'Rare gloves: 30 reads from 6 price checks.')
  await expect(card.locator('[data-allowance-ring]')).toHaveAttribute('aria-label', '64 of 100 used in 5 min')
  await expect(card.locator('[data-allowance-clears]')).toHaveAttribute('title', /^The 5 min window clears within /)
  await expect(card.locator('[data-allowance-advice-exclude]')).toHaveCount(0)
  await overlay.snap('poe1 allowance card')

  // Locked out: the error says which limit and who filled it.
  await overlay.page.mouse.move(5, 5)
  await lockSearch(overlay.page, 'trade')
  fakeApp.tradeAllowance.record('search', 429, { ...SEARCH(16, 16, 58), 'retry-after': '58' }, { source: 'overlay', tool: 'price-check', category: 'Rare belts' })
  await pressSearch(panel)
  const why = panel.locator('[data-allowance-why]')
  await expect(why).toContainText('16 searches in 1 min (limit 15): 12 price checks, 2 other.')
  await expect(why.locator('[data-allowance-pause]')).toHaveCount(0)
  await expect(bar).toContainText('Locked')
  await overlay.snap('poe1 lockout says why')
})

test('PoE 2: Exclude a stash sync type and Pause sync from the card; the Net worth meter', async ({ overlay, fakeApp }) => {
  test.skip(!!process.env.WOKE_NATIVE_HOST, 'the app counts its own trade calls (crates/background), not the fake app\'s')
  test.setTimeout(60_000)
  fakeApp.tradeAllowance.clear()
  fakeApp.site.reply = (url) => new URL(url).pathname === '/my-account'
    ? { status: 200, body: '<html><title>View Profile - Path of Exile - Tester#1234</title></html>' }
    : null
  try {
    await routePoe2(overlay)
    await overlay.page.setViewportSize({ width: 2560, height: 1440 })
    await overlay.boot({ game: 'poe2', overlayActive: true, patch: poe2League })

    // The stash sync on, as its own spec turns it on.
    await overlay.widget('menu').locator('.fa-cog').click()
    const settings = overlay.widget('settings')
    await settings.getByText('All modules', { exact: true }).first().click()
    await signInStash(settings)
    // The rows above can still be settling: a press that slid off the switch is tried again.
    const confirmOn = settings.locator('[data-poe2-stash-confirm-on]')
    await expect(async () => {
      if (!await confirmOn.isVisible()) await settings.getByRole('switch', { name: 'PoE 2 stash sync' }).click({ timeout: 2000 })
      await expect(confirmOn).toBeVisible({ timeout: 1000 })
    }).toPass({ timeout: 15_000 })
    await confirmOn.click()
    await settings.getByTitle('Close').first().click()

    // The sync read 30 (18 gems, 8 currency, 4 waystones), price checks 26.
    feed(fakeApp, 'search', 4, 'stash-sync', 'all', SEARCH(20))
    feed(fakeApp, 'fetch', 18, 'stash-sync', 'gem', FETCH(64))
    feed(fakeApp, 'fetch', 8, 'stash-sync', 'currency', FETCH(64))
    feed(fakeApp, 'fetch', 4, 'stash-sync', 'map', FETCH(64))
    feed(fakeApp, 'search', 4, 'price-check', 'Rare flails', SEARCH(20))
    feed(fakeApp, 'fetch', 16, 'price-check', 'Rare flails', FETCH(64))
    feed(fakeApp, 'fetch', 10, 'price-check', '=The Eternal Spark', FETCH(64))
    feed(fakeApp, 'fetch', 4, 'other', null, FETCH(64))

    // Net worth's meter, both kinds.
    await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
    await overlay.page.locator('[data-w-popup]').getByRole('button', { name: /Net worth/ }).first().click()
    const meter = overlay.page.locator('[data-allowance="meter"]')
    await expect(meter.locator('[data-allowance-kind="search"]')).toContainText('20/60 · 5 min')
    await expect(meter.locator('[data-allowance-kind="fetch"]')).toContainText('64/100 · 5 min')
    await meter.locator('[data-allowance-kind="fetch"]').hover()
    await expect(overlay.page.locator('[data-allowance-card]')).toContainText('Item reads')
    await overlay.snap('poe2 net worth meter')
    await overlay.page.mouse.move(5, 5)

    fakeApp.focusGame(true)
    await overlay.copyItem('poe2/RareFlail.txt')
    const panel = overlay.widget('price-check')
    const bar = panel.locator('[data-allowance="bar"]')
    await expect(bar).toContainText('Item reads 64/100 · 5 min')
    await bar.locator('[data-allowance-kind]').hover()
    const card = overlay.page.locator('[data-allowance-card]')
    await expect(card.locator('[data-allowance-tool="stash-sync"]')).toContainText('30')
    await expect(card.locator('[data-allowance-type]').first()).toContainText('Gems')
    // Exclude on the sync's types only; price check types say so.
    await expect(card.locator('[data-allowance-type="gem"] [data-allowance-exclude]')).toHaveCount(1)
    await expect(card.locator('[data-allowance-type="Rare flails"] [data-allowance-exclude]')).toHaveCount(0)
    await expect(card.locator('[data-allowance-type="Rare flails"]')).toContainText('price check')
    // The sync's advice is one amber chip (sentence in the hover) with Exclude gems and Pause beside it.
    const advice = card.locator('[data-allowance-advice]').first()
    await expect(advice).toContainText('sync 30 · gems 18')
    await expect(advice).toHaveAttribute('title', /^Stash sync used 30 of these 64, most on gems \(18\)/)
    await expect(card.locator('[data-allowance-advice-exclude]')).toHaveText('Exclude gems')
    await expect(card.locator('[data-allowance-pause]')).toHaveText('Pause 1 h')
    await expect(card.locator('[data-allowance-ring]')).toHaveAttribute('aria-label', '64 of 100 used in 5 min')
    await overlay.snap('poe2 allowance card')

    await card.locator('[data-allowance-type="gem"] [data-allowance-exclude]').click()
    await expect(overlay.page.getByText('Left out of the stash sync')).toBeVisible()
    // Gems are left out in Settings too, and the card drops its Exclude.
    await expect(card.locator('[data-allowance-type="gem"] [data-allowance-exclude]')).toHaveCount(0)
    // The chip's Exclude goes with it; the next sync type is not offered there.
    await expect(card.locator('[data-allowance-advice-exclude]')).toHaveCount(0)
    await card.locator('[data-allowance-pause]').click()
    await expect(card).toContainText('Stash sync paused for')
    await expect(card.locator('[data-allowance-resume]')).toBeVisible()
    await overlay.snap('poe2 allowance after exclude and pause')

    // Resume puts the sync back.
    await card.locator('[data-allowance-resume]').click()
    await expect(card.locator('[data-allowance-pause]')).toBeVisible()
  } finally { fakeApp.site.reply = null }
})
