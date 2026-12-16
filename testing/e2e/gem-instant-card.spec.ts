// A gem gets the instant poe.ninja card by the item, as currency does
// (WOKEPOET-916): its price, and in PoE 1 a clean gem's corruption targets
// ("21/20 90c · 20/23 60c"). Nothing is searched until Space opens the window.
import fs from 'fs'
import path from 'path'
import type { Page } from '@playwright/test'
import { test, expect, fixtureText, FIXTURES } from './harness'
import { POE2_LEAGUE, poe2Item, poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }

// A real PoE 1 copy (gem-versions.spec.ts), clean: 20/20.
const GEM = `Item Class: Skill Gems
Rarity: Gem
Eye of Winter of Transience
--------
Projectile, Spell, Cold, Duration
Level: 20 (Max)
Cost: 20 Mana
Cast Time: 0.70 sec
Quality: +20% (augmented)
--------
Requirements:
Level: 72
Int: 155
--------
Fires a projectile.
--------
Experience: 1/1
--------
Place into an item socket of the right colour to gain this skill. Right click to remove from a socket.`

// Its real poe.ninja prices on 2026-11-16, and a 20/23c for the quality target.
const VERSIONS: Array<[string, number]> = [
  ['21/23c', 155], ['21/20c', 90], ['21c', 30], ['20/20', 25], ['20/20c', 20], ['20/23c', 60], ['1/20', 10], ['1', 3]
]

async function fakeMarket (page: Page, extra: Array<[string, string, number]> = []) {
  const searches: string[] = []
  await page.route('**/dense/overviews**', (route) => {
    const data = JSON.parse(fixtureText('http/poe.ninja/poe1/api/economy/current/dense/overviews.json'))
    const gems = data.itemOverviews.find((o: { type: string }) => o.type === 'SkillGem')
    const rows: Array<[string, string, number]> = [...VERSIONS.map(([variant, chaos]) => ['Eye of Winter of Transience', variant, chaos] as [string, string, number]), ...extra]
    gems.lines = gems.lines.filter((l: { name: string }) => !extra.some(([name]) => name === l.name))
    gems.lines.push(...rows.map(([name, variant, chaos]) =>
      ({ name, variant, chaos, graph: [chaos, chaos, chaos, chaos, chaos, chaos, chaos] })))
    return route.fulfill({ contentType: 'application/json', body: JSON.stringify(data) })
  })
  await page.route('**/api/trade/search/**', (route) => {
    searches.push(route.request().postData() ?? '')
    return route.fulfill({ contentType: 'application/json', headers: LIMITS, body: JSON.stringify({ id: 'q', total: 3, result: ['r0', 'r1', 'r2'] }) })
  })
  await page.route('**/api/trade/fetch/**', (route) => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({
      result: route.request().url().split('/fetch/')[1].split('?')[0].split(',').map((id, i) => ({
        id,
        item: { frameType: 4, name: '', typeLine: 'Eye of Winter of Transience', corrupted: false },
        listing: { indexed: new Date().toISOString(), fee: 1, price: { amount: 24 + i, currency: 'chaos' }, account: { name: `seller${id}`, lastCharacterName: `char${id}` } }
      }))
    })
  }))
  return searches
}

test('PoE 1: a clean gem shows its price and corruption targets on the instant card, Space searches', async ({ overlay }) => {
  const searches = await fakeMarket(overlay.page)
  await overlay.boot()
  await overlay.copyItem(GEM)
  const card = overlay.page.getByTestId('instant-ninja-card')
  await expect(card).toBeVisible()
  await expect(card).toContainText('Eye of Winter of Transience')
  await expect(card.getByTestId('instant-ninja-price')).toContainText('25')
  const chips = card.getByTestId('instant-ninja-gem-target')
  await expect(chips).toHaveCount(2)
  // The price with the game's chaos icon, not a letter c, in the app's gold (Guy, Dec 3).
  await expect(chips.nth(0)).toHaveText(/^21\/20\s+90$/)
  await expect(chips.nth(1)).toHaveText(/^20\/23\s+60$/)
  await expect(chips.nth(0).locator('img[alt="c"]')).toHaveCount(1)
  expect(await chips.nth(0).locator('b').evaluate(el => {
    const probe = document.createElement('span')
    probe.style.color = 'var(--w-gold)'
    document.body.append(probe)
    const gold = getComputedStyle(probe).color
    probe.remove()
    return getComputedStyle(el).color === gold
  })).toBe(true)
  await expect(chips.nth(0)).toHaveAttribute('title', /Vaal Orb that adds a level/)
  await overlay.page.waitForTimeout(300)
  expect(searches).toHaveLength(0)
  await overlay.snap('gem instant card targets')

  // Space: the full price check, searched, as currency's card does.
  await overlay.page.keyboard.press('Space')
  await expect(card).toHaveCount(0)
  await expect(overlay.page.locator('#price-window')).toBeVisible()
  await expect.poll(() => searches.length, { timeout: 20_000 }).toBeGreaterThan(0)
  await overlay.snap('gem window after space')
})

// poe.ninja prices a gem under 20 as its level 1 row ("1/20"): a 15/20 is no
// card at that price, but the window and its search, as before.
const MULTISTRIKE_15 = `Item Class: Support Gems
Rarity: Gem
Multistrike Support
--------
Attack, Melee, Support
Level: 15
Cost & Reservation Multiplier: 140%
Quality: +20% (augmented)
--------
Requirements:
Level: 59
Str: 99
--------
Supports melee attack skills, making them repeat two additional times when used.
--------
Experience: 1/1
--------
This is a Support Gem. It does not grant a bonus to your character, but to skills in sockets connected to it. Place into an item socket connected to a socket containing the Skill Gem you wish to augment. Right click to remove from a socket.`

test('PoE 1: a 15/20 gem gets the window and its search, not the level 1 row on a card', async ({ overlay }) => {
  const searches = await fakeMarket(overlay.page, [
    ['Multistrike Support', '1/20', 5], ['Multistrike Support', '1/23c', 8], ['Multistrike Support', '20/20', 20]
  ])
  await overlay.boot()
  await overlay.copyItem(MULTISTRIKE_15)
  await expect(overlay.page.locator('#price-window')).toBeVisible()
  await expect.poll(() => searches.length, { timeout: 20_000 }).toBeGreaterThan(0)
  await expect(overlay.page.getByTestId('instant-ninja-card')).toHaveCount(0)
  await overlay.snap('gem 15-20 window')
})

test('PoE 1: a corrupted gem shows its own price and no targets', async ({ overlay }) => {
  await fakeMarket(overlay.page)
  await overlay.boot()
  await overlay.copyItem(`${GEM}\n--------\nCorrupted`)
  const card = overlay.page.getByTestId('instant-ninja-card')
  await expect(card).toBeVisible()
  await expect(card.getByTestId('instant-ninja-price')).toContainText('20')
  await expect(card.getByTestId('instant-ninja-gem-targets')).toHaveCount(0)
})

test('PoE 2: a lineage support gets the instant card with no targets, Space searches trade2 for it', async ({ overlay }) => {
  const trade = await routePoe2(overlay)
  // poe.ninja's PoE 2 lineage supports, by name (as poe2-price-check-fixes.test.ts).
  const core = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'poe2-ninja', 'Currency.json'), 'utf8')).core
  await overlay.page.route('**/poe.ninja/poe2/api/economy/exchange/current/overview*', (route) => {
    const type = new URL(route.request().url()).searchParams.get('type')
    if (type !== 'LineageSupportGems') return route.fallback()
    return route.fulfill({
      json: { core, items: [{ id: 'ahns-citadel', name: "Ahn's Citadel" }], lines: [{ id: 'ahns-citadel', primaryValue: 2.93 }] }
    })
  })
  await overlay.boot({ game: 'poe2', patch: poe2League })
  const card = overlay.page.getByTestId('instant-ninja-card')
  // Pressed before the prices are in, the check opens the window: again until the card shows.
  await expect(async () => {
    await overlay.copyItem(poe2Item('LineageSupportGem'))
    await expect(card).toBeVisible({ timeout: 1500 })
  }).toPass({ timeout: 30_000 })
  await expect(card).toContainText("Ahn's Citadel")
  await expect(card.getByTestId('instant-ninja-price')).toBeVisible()
  await expect(card.getByTestId('instant-ninja-gem-targets')).toHaveCount(0)
  // 1.0 took lineage supports off trade2's bulk exchange (it refuses their
  // tags): Space searches the gem's listings.
  // (A copy pressed before the prices were in may have searched already, and
  // the window reuses that search, so this waits for one, not a new one.)
  await overlay.snap('poe2 lineage gem instant card')
  await overlay.page.keyboard.press('Space')
  await expect(card).toHaveCount(0)
  const gemSearch = () => trade.searches.find(s => s.body?.query?.type === "Ahn's Citadel")
  await expect.poll(() => gemSearch() != null, { timeout: 20_000 }).toBe(true)
  expect(gemSearch()!.url).toContain(`/api/trade2/search/poe2/${encodeURIComponent(POE2_LEAGUE)}`)
  expect(trade.exchanges.filter(e => JSON.stringify(e.body).includes('ahns-citadel'))).toEqual([])
})

test("PoE 2: a 1.0 lineage support with no level line (Silas' Hunger) gets the instant card", async ({ overlay }) => {
  await routePoe2(overlay)
  const core = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'poe2-ninja', 'Currency.json'), 'utf8')).core
  await overlay.page.route('**/poe.ninja/poe2/api/economy/exchange/current/overview*', (route) => {
    const type = new URL(route.request().url()).searchParams.get('type')
    if (type !== 'LineageSupportGems') return route.fallback()
    return route.fulfill({
      json: { core, items: [{ id: 'silas-hunger', name: "Silas' Hunger" }], lines: [{ id: 'silas-hunger', primaryValue: 30.4 }] }
    })
  })
  await overlay.boot({ game: 'poe2', patch: poe2League })
  const card = overlay.page.getByTestId('instant-ninja-card')
  await expect(async () => {
    await overlay.copyItem(poe2Item('LineageSupportGem-1.0'))
    await expect(card).toBeVisible({ timeout: 1500 })
  }).toPass({ timeout: 30_000 })
  await expect(card).toContainText("Silas' Hunger")
  await expect(card.getByTestId('instant-ninja-price')).toBeVisible()
  await overlay.snap('poe2 1.0 lineage gem instant card')
})
