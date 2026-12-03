// The League price chart falls back to poe.ninja's own daily prices for this
// league when the Market module saved no day besides today (WOKEPOET-922), and its y labels
// fit inside the chart in either unit (no first digit cut off).
import fs from 'node:fs'
import path from 'node:path'
import type { Locator, Page } from '@playwright/test'
import { test, expect } from './harness'
import { POE2_LEAGUE, poe2Item, poe2League, routePoe2 } from './poe2-world'

const DAY = 24 * 3600e3
// The fake app's main process is shared by a worker's tests and keeps a
// league's daily files once read, so each test plays in a league no other
// spec uses: an empty read here must not hide another spec's saved Covens days.
const LEAGUE = 'Covens Event'
const inCovens = (c: any) => { c.leagueId = LEAGUE } // eslint-disable-line @typescript-eslint/no-explicit-any
const HC = 'Hardcore Covens'
const inHardcore = (c: any) => { c.leagueId = HC } // eslint-disable-line @typescript-eslint/no-explicit-any
const fixture = (name: string) => fs.readFileSync(new URL(`../fixtures/ninja-history/${name}.json`, import.meta.url), 'utf8')

// GGG's league list with Covens in it, or the pick falls back to another league.
async function routeLeagues (page: Page) {
  await page.route('**/proxy/www.pathofexile.com/api/leagues**', route => route.fulfill({
    contentType: 'application/json',
    body: JSON.stringify([
      { id: 'Standard', realm: 'pc', rules: [], startAt: '2013-01-23T21:00:00Z' },
      { id: LEAGUE, realm: 'pc', rules: [], startAt: '2026-11-13T19:00:00Z' },
      { id: HC, realm: 'pc', rules: [], startAt: '2026-11-13T19:00:00Z' }
    ])
  }))
}

// poe.ninja lists Headhunter with its base as the variant.
const DENSE = new URL('../fixtures/http/poe.ninja/poe1/api/economy/current/dense/overviews.json', import.meta.url)
async function routeNinja (page: Page, chaos = 21000) {
  const dense = JSON.parse(fs.readFileSync(DENSE, 'utf8'))
  dense.itemOverviews.find((o: { type: string }) => o.type === 'UniqueAccessory').lines
    .push({ name: 'Headhunter', variant: 'Leather Belt', chaos, graph: [12, 15, 10, 8, 5, 3, 0] })
  await page.route('**/proxy/poe.ninja/poe1/api/economy/current/dense/overviews**', route => route.fulfill({ contentType: 'application/json', body: JSON.stringify(dense) }))
}

// poe.ninja's real answers: Covens (this league) and Allflame (last league).
async function routeDetails (page: Page, bodies: Record<string, string>): Promise<string[]> {
  const asked: string[] = []
  await page.route('**/proxy/poe.ninja/*/api/economy/**/details**', route => {
    const url = route.request().url()
    asked.push(url)
    const league = new URL(url).searchParams.get('league') ?? ''
    return bodies[league] ? route.fulfill({ contentType: 'application/json', body: bodies[league] }) : route.fulfill({ status: 404, json: {} })
  })
  return asked
}

function seedDaily (userData: string, prices: number[]) {
  const start = Date.now() - 8.5 * DAY
  prices.forEach((chaos, i) => {
    const ts = start + i * DAY
    const date = new Date(ts).toISOString().slice(0, 10)
    const dir = path.join(userData, 'woke-market', HC, 'daily')
    fs.mkdirSync(dir, { recursive: true })
    fs.writeFileSync(path.join(dir, `${date}.json`), JSON.stringify([{ league: HC, date, type: 'UniqueAccessory', name: 'Headhunter', variant: 'Leather Belt', chaos, divine: 180, ts }]))
  })
}

async function openLeagueChart (panel: Locator) {
  await panel.getByTitle('Show more detail and what drives the price').click()
  await panel.getByText('League', { exact: true }).click()
}

// Every y label starts inside the chart: none is cut off at the left.
async function labelsFit (chart: Locator) {
  const box = (await chart.boundingBox())!
  // The y labels: right-aligned, ending in a unit (master's had no data-y-label).
  const labels = chart.locator('text[text-anchor="end"]').filter({ hasText: / (div|c|ex)$/ })
  await expect(labels.first()).toBeVisible()
  const lefts: number[] = []
  for (const l of await labels.all()) lefts.push((await l.boundingBox())!.x)
  for (const x of lefts) expect(x).toBeGreaterThanOrEqual(box.x)
  return labels.allTextContents()
}

test('PoE 1: no saved prices, the League chart draws poe.ninja\'s Covens days', async ({ overlay }) => {
  await routeLeagues(overlay.page)
  await routeNinja(overlay.page)
  const asked = await routeDetails(overlay.page, { [LEAGUE]: fixture('covens-headhunter-leather-belt') })
  await overlay.boot({ patch: inCovens })
  await overlay.copyItem('items/unique-headhunter.txt')
  const panel = overlay.widget('price-check')
  await expect(panel.locator('.w-pc-foot')).toContainText('listings', { timeout: 20_000 })
  await openLeagueChart(panel)
  const chart = panel.locator('svg[aria-label="Price history, League"]')
  await expect(chart).toBeVisible({ timeout: 15_000 })
  await expect(panel).not.toContainText('No league history on this PC yet')
  const covens = asked.filter(u => u.includes(`league=${encodeURIComponent(LEAGUE)}`))
  expect(covens).toHaveLength(1)
  expect(covens[0]).toContain(`/stash/current/item/details?league=${encodeURIComponent(LEAGUE)}&type=UniqueAccessory&id=headhunter-leather-belt`)
  // 20 days from poe.ninja: one line, its last dot today.
  await expect(chart.locator('path').nth(0)).toBeAttached()
  // Prices of 100+ div: the labels are the widest the chart draws.
  const labels = await labelsFit(chart)
  expect(labels.some(l => /\d{3} div/.test(l))).toBe(true)
  await overlay.snap('league range ninja fallback')
  // Back to the League range: the day's copy, not a new request.
  await panel.getByText('7 days', { exact: true }).click()
  await labelsFit(panel.locator('svg[aria-label="Price history, 7 days"]'))
  await panel.getByText('League', { exact: true }).click()
  await expect(chart).toBeVisible()
  expect(asked.filter(u => u.includes(`league=${encodeURIComponent(LEAGUE)}`))).toHaveLength(1)
  expect(overlay.errors).toEqual([])
})

// Guy (Dec 3): "why have the same graph twice in small and big". The poe.ninja chip's
// small line is the chart's 7 days; it shows while the chart is shut and hides while it is open.
// poe.ninja's chip on the verdict row opens and shuts the chart (WOKEPOET-933).
async function sparkOnlyWhenShut (panel: Locator) {
  const chip = panel.getByTestId('price-ninja-chip')
  const spark = panel.locator('[data-verdict-spark]')
  await expect(spark).toHaveCount(1)
  // One row: the listings and the chip share it, no wrap.
  const mid = async (l: Locator) => { const b = (await l.boundingBox())!; return b.y + b.height / 2 }
  await expect(panel.getByTestId('price-listings')).toBeVisible()
  expect(Math.abs(await mid(chip) - await mid(panel.getByTestId('price-listings')))).toBeLessThan(6)
  await chip.click()
  await expect(panel.locator('svg[aria-label^="Price history"]')).toBeVisible({ timeout: 15_000 })
  await expect(spark).toHaveCount(0)
  // The chip keeps its mark and price, and its hover names the source.
  await expect(chip.locator('[aria-label="poe.ninja"]')).toBeVisible()
  await expect(chip).toHaveAttribute('title', /^poe\.ninja/)
  await chip.click()
  await expect(panel.locator('svg[aria-label^="Price history"]')).toHaveCount(0)
  await expect(spark).toHaveCount(1)
  await chip.click()
  await expect(panel.locator('svg[aria-label^="Price history"]')).toBeVisible()
}

test("PoE 1: the chip's small line hides while the big chart is open", async ({ overlay }) => {
  await routeLeagues(overlay.page)
  await routeNinja(overlay.page)
  await routeDetails(overlay.page, { [LEAGUE]: fixture('covens-headhunter-leather-belt') })
  await overlay.boot({ patch: inCovens })
  await overlay.copyItem('items/unique-headhunter.txt')
  const panel = overlay.widget('price-check')
  await expect(panel.locator('.w-pc-foot')).toContainText('listings', { timeout: 20_000 })
  await sparkOnlyWhenShut(panel)
  await overlay.snap('price check chart open no small line poe1')
  expect(overlay.errors).toEqual([])
})

test("PoE 1: saved Market prices win, poe.ninja isn't asked; chaos labels fit", async ({ overlay, fakeApp }) => {
  // A cheap Headhunter (made up): the chart's labels are in chaos.
  seedDaily(fakeApp.opts.userData, [60, 80, 105, 118])
  await routeLeagues(overlay.page)
  await routeNinja(overlay.page, 110)
  const asked = await routeDetails(overlay.page, { [HC]: fixture('covens-headhunter-leather-belt') })
  await overlay.boot({ patch: inHardcore })
  await overlay.copyItem('items/unique-headhunter.txt')
  const panel = overlay.widget('price-check')
  await expect(panel.locator('.w-pc-foot')).toContainText('listings', { timeout: 20_000 })
  await openLeagueChart(panel)
  const chart = panel.locator('svg[aria-label="Price history, League"]')
  await expect(chart).toBeVisible({ timeout: 15_000 })
  await overlay.page.waitForTimeout(1000)
  expect(asked.filter(u => u.includes(`league=${encodeURIComponent(HC)}`))).toEqual([])
  const labels = await labelsFit(chart)
  expect(labels.every(l => / c$/.test(l))).toBe(true)
  await overlay.snap('league range saved prices chaos labels')
})

// PoE 2: poe.ninja has daily details only for exchange items, and those are
// checked on the bulk view (no League chart); its unique pages have none (404,
// 2026-12-03). So a PoE 2 unique asks nothing and its League range is as before.
// Its 7 days chart comes from the app's own daily record of PoE 2 prices.
const MAGEBLOOD_OVERVIEW = fs.readFileSync(new URL('../fixtures/poe2-ninja/UniqueAccessories.json', import.meta.url), 'utf8')
async function routeMageblood (page: Page, divines: number) {
  const ov = JSON.parse(MAGEBLOOD_OVERVIEW)
  ov.lines.find((l: { name: string }) => l.name === 'Mageblood').primaryValue = divines
  await page.route('**/poe.ninja/poe2/api/economy/stash/current/item/overview*', route =>
    new URL(route.request().url()).searchParams.get('type') === 'UniqueAccessories'
      ? route.fulfill({ contentType: 'application/json', body: JSON.stringify(ov) })
      : route.fallback())
  const chaos = divines * ov.core.rates.chaos
  await page.addInitScript(([league, week]) => {
    const days = [6, 5, 4, 3, 2, 1].map(n => new Date(Date.now() - n * 86400_000).toISOString().slice(0, 10))
    try { localStorage.setItem('woke.poe2.priceDays.' + league, JSON.stringify({ days, prices: { 'UniqueAccessory|Mageblood|Utility Belt': week } })) } catch {}
  }, [POE2_LEAGUE, [0.8, 0.9, 1, 1.1, 0.95, 1.05].map(f => Number((chaos * f).toPrecision(4)))] as const)
}

async function poe2Mageblood (overlay: any) { // eslint-disable-line @typescript-eslint/no-explicit-any
  const asked = await routeDetails(overlay.page, {})
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('UniqueMageblood'))
  const panel = overlay.widget('price-check')
  await expect(panel.locator('.w-pc-foot')).toContainText('listings', { timeout: 20_000 })
  await panel.getByTitle('Show more detail and what drives the price').click()
  // The chart opens on the view for the league's age: pick 7 days.
  const days7 = panel.getByText('7 days', { exact: true })
  if (await days7.isVisible({ timeout: 5_000 }).catch(() => false)) await days7.click()
  const week = panel.locator('svg[aria-label="Price history, 7 days"]')
  await expect(week).toBeVisible({ timeout: 15_000 })
  return { panel, week, asked }
}

test('PoE 2: Mageblood asks poe.ninja nothing (no unique details), div labels fit', async ({ overlay }) => {
  await routePoe2(overlay)
  await routeMageblood(overlay.page, 244.5)
  const { panel, week, asked } = await poe2Mageblood(overlay)
  const labels = await labelsFit(week)
  expect(labels.some(l => / div$/.test(l))).toBe(true)
  await overlay.snap('league range ninja fallback poe2 div labels')
  await panel.getByText('League', { exact: true }).click()
  await expect(panel).toContainText('No league history on this PC yet', { timeout: 10_000 })
  await overlay.page.waitForTimeout(1000)
  expect(asked).toEqual([])
  expect(overlay.errors).toEqual([])
})

test("PoE 2: a cheap Mageblood's chart reads in ex, and those labels fit too", async ({ overlay }) => {
  await routePoe2(overlay)
  // Made up: Mageblood at 0.08 div, a few dozen exalts.
  await routeMageblood(overlay.page, 0.08)
  const { week } = await poe2Mageblood(overlay)
  const labels = await labelsFit(week)
  expect(labels.every(l => / ex$/.test(l))).toBe(true)
  await overlay.snap('league range ninja fallback poe2 ex labels')
  expect(overlay.errors).toEqual([])
})

test("PoE 2: the chip's small line hides while the big chart is open", async ({ overlay }) => {
  await routePoe2(overlay)
  await routeMageblood(overlay.page, 244.5)
  await routeDetails(overlay.page, {})
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('UniqueMageblood'))
  const panel = overlay.widget('price-check')
  await expect(panel.locator('.w-pc-foot')).toContainText('listings', { timeout: 20_000 })
  await sparkOnlyWhenShut(panel)
  await overlay.snap('price check chart open no small line poe2')
  expect(overlay.errors).toEqual([])
})
