// Trade listings keep the price the seller asked, with the player's unit
// dimmed beside it when the seller asked in another (Guy's pick listings A,
// 2026-12-19). PoE 1 with Divines picked, PoE 2 with Chaos picked.
import { test, expect } from './harness'
import type { Page } from '@playwright/test'
import { poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }

// PoE 1 trade: three swords at 1 chaos, 2 chaos and 1 divine.
async function fakePoe1Trade (page: Page) {
  const prices = [[1, 'chaos'], [2, 'chaos'], [1, 'divine']] as const
  await page.route('**/api/trade/search/**', route => route.fulfill({
    contentType: 'application/json', headers: LIMITS,
    body: JSON.stringify({ id: 'q', total: prices.length, result: prices.map((_, i) => `r${i}`) })
  }))
  await page.route('**/api/trade/fetch/**', route => route.fulfill({
    contentType: 'application/json', headers: LIMITS,
    body: JSON.stringify({
      result: route.request().url().split('/fetch/')[1].split('?')[0].split(',').map(id => {
        const [amount, currency] = prices[Number(id.slice(1))]
        return {
          id,
          item: { ilvl: 84, frameType: 2, name: 'Listed', typeLine: 'Reaver Sword', explicitMods: [] },
          listing: { indexed: new Date().toISOString(), fee: 1, price: { amount, currency }, account: { name: `seller${id}`, lastCharacterName: `char${id}` } }
        }
      })
    })
  }))
}

// The price check in the game-look window (as price-check-compact.spec.ts), with the unit picked.
function pickUnit (config: any, unit: Record<string, string>) {
  const pc = config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check')
  pc.wokeWindowStyle = 'poe'
  config.woke = { ...(config.woke ?? {}), priceUnit: unit }
}

const CASES = [
  { game: 'poe1' as const, item: 'items/rare-sword-local-phys.txt', unit: { poe1: 'div' }, yours: /^≈ [\d.]+ div$/, asked: ['c'] },
  { game: 'poe2' as const, item: 'poe2/RareFlail.txt', unit: { poe2: 'chaos' }, yours: /^≈ [\d.,]+ c$/, asked: ['ex'] }
]

for (const c of CASES) {
  test(`${c.game}: a listing in another unit shows yours dimmed beside it`, async ({ overlay }) => {
    await overlay.page.setViewportSize({ width: 2560, height: 1440 })
    // PoE 2 (1 div = 404.3 ex = 14.05 c): 40 and 60 ex are over 1c, so they read
    // in chaos beside; 5 ex is under it, in exalts, so nothing (mixed by size).
    if (c.game === 'poe2') await routePoe2(overlay, { listings: [{ amount: 5, currency: 'exalted' }, { amount: 40, currency: 'exalted' }, { amount: 60, currency: 'exalted' }, { amount: 1, currency: 'divine' }] })
    else await fakePoe1Trade(overlay.page)
    await overlay.boot(c.game === 'poe2'
      ? { game: 'poe2', patch: (config: any) => { poe2League(config); pickUnit(config, c.unit) } }
      : { patch: (config: any) => pickUnit(config, c.unit) })
    await overlay.copyItem(c.item)
    const win = overlay.page.locator('#price-window')
    await expect(win.locator('[data-stat-header]')).toBeVisible({ timeout: 15_000 })
    const search = win.getByRole('button', { name: 'Search', exact: true })
    if (await search.count()) {
      await overlay.page.mouse.move(2, 2)
      await search.first().click()
    }
    const yours = win.locator('[data-your-unit]')
    await expect(yours.first()).toBeVisible({ timeout: 15_000 })
    for (const t of await yours.allInnerTexts()) expect(t.trim()).toMatch(c.yours)
    // Only beside a price asked in another unit: the listed coin word next to it says which.
    const prices = win.locator('.w-pc-price:has([data-your-unit])')
    for (const w of await prices.locator('[data-coin-word]').allInnerTexts()) expect(c.asked).toContain(w.trim())
    // A divine listing already reads in divines or is a divine or more: nothing beside it.
    await expect(win.locator('.w-pc-price:has([data-coin-word]:text-is("div")) [data-your-unit]')).toHaveCount(0)
    if (c.game === 'poe2') expect(await yours.count()).toBe(2)
    await overlay.snap(`${c.game} listing in your unit`)
    expect(overlay.errors).toEqual([])
  })
}
