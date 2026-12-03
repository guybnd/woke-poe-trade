// Same day, last league (WOKEPOET-912): the price check's League chart draws
// last league's poe.ninja price as a faint dashed line, lined up by league
// day, with "day N" at the end of this league's line. PoE 1 only: PoE 2 asks
// for nothing and draws no line.
import fs from 'node:fs'
import path from 'node:path'
import type { Locator, Page } from '@playwright/test'
import { test, expect } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

const DAY = 24 * 3600e3
// The check searches Covens, which GGG's league list says opened 8½ days ago
// (a moved date, so today is always its day 9). Covens is in the league table
// (shared/poe1-leagues.ts) with Allflame before it, so last league is Allflame:
// poe.ninja's real Allflame answer for Headhunter.
const LEAGUE = 'Covens'
const STARTED = Date.now() - 8.5 * DAY
const FIXTURE = new URL('../fixtures/ninja-history/allflame-headhunter-leather-belt.json', import.meta.url)
const inCovens = (c: any) => { c.leagueId = LEAGUE } // eslint-disable-line @typescript-eslint/no-explicit-any

async function routeLeagues (page: Page) {
  await page.route('**/proxy/www.pathofexile.com/api/leagues**', route => route.fulfill({
    contentType: 'application/json',
    body: JSON.stringify([
      { id: 'Standard', realm: 'pc', rules: [], startAt: '2013-01-23T21:00:00Z' },
      { id: LEAGUE, realm: 'pc', rules: [], startAt: new Date(STARTED).toISOString() }
    ])
  }))
}

// poe.ninja lists Headhunter with its base as the variant (the fake download
// has it bare, so the price check wouldn't find it).
const DENSE = new URL('../fixtures/http/poe.ninja/poe1/api/economy/current/dense/overviews.json', import.meta.url)
async function routeNinja (page: Page) {
  const dense = JSON.parse(fs.readFileSync(DENSE, 'utf8'))
  dense.itemOverviews.find((o: { type: string }) => o.type === 'UniqueAccessory').lines
    .push({ name: 'Headhunter', variant: 'Leather Belt', chaos: 9000, graph: [12, 15, 10, 8, 5, 3, 0] })
  await page.route('**/proxy/poe.ninja/poe1/api/economy/current/dense/overviews**', route => route.fulfill({ contentType: 'application/json', body: JSON.stringify(dense) }))
}

async function routeDetails (page: Page): Promise<string[]> {
  const asked: string[] = []
  const body = JSON.parse(fs.readFileSync(FIXTURE, 'utf8'))
  await page.route('**/proxy/poe.ninja/*/api/economy/**/details**', route => {
    asked.push(route.request().url())
    return route.fulfill({ contentType: 'application/json', body: JSON.stringify(body) })
  })
  return asked
}

// This league's saved daily prices (the Market module's files), days 1 to 8.
function seedDaily (userData: string) {
  const prices = [6000, 8000, 10500, 11800, 12500, 12000, 11000, 10000]
  prices.forEach((chaos, i) => {
    const ts = STARTED + i * DAY + 3 * 3600e3
    const date = new Date(ts).toISOString().slice(0, 10)
    const dir = path.join(userData, 'woke-market', LEAGUE, 'daily')
    fs.mkdirSync(dir, { recursive: true })
    fs.writeFileSync(path.join(dir, `${date}.json`), JSON.stringify([
      { league: LEAGUE, date, type: 'UniqueAccessory', name: 'Headhunter', variant: 'Leather Belt', chaos, divine: 180, ts }
    ]))
  })
}

async function openLeagueChart (panel: Locator) {
  await panel.getByTitle('Show more detail and what drives the price').click()
  await panel.getByTitle(/Show price history/).click()
  await panel.getByText('League', { exact: true }).click()
}

test('PoE 1: last league as a dashed line on the League chart, "day 9" at today', async ({ overlay, fakeApp }) => {
  seedDaily(fakeApp.opts.userData)
  await routeLeagues(overlay.page)
  await routeNinja(overlay.page)
  const asked = await routeDetails(overlay.page)
  await overlay.boot({ patch: inCovens })
  await overlay.copyItem('items/unique-headhunter.txt')
  const panel = overlay.widget('price-check')
  await expect(panel.locator('.w-pc-foot')).toContainText('listings', { timeout: 20_000 })
  await openLeagueChart(panel)

  const line = panel.locator('[data-last-league]')
  await expect(line).toHaveCount(1, { timeout: 15_000 })
  await expect(panel.locator('[data-league-day]')).toHaveText(/^day 9$/)
  expect(asked).toHaveLength(1)
  expect(asked[0]).toContain('/stash/current/item/details?league=Allflame&type=UniqueAccessory&id=headhunter-leather-belt')
  // No legend: the hover names each line (Guy, Dec 3).
  await expect(panel.locator('[data-chart-legend]')).toHaveCount(0)
  // Last league runs on past today: this league's line ends mid-chart.
  const chart = (await panel.locator('svg[aria-label="Price history, League"]').boundingBox())!
  const day = (await panel.locator('[data-league-day]').boundingBox())!
  expect(day.x).toBeLessThan(chart.x + chart.width * 0.75)
  // The right edge is named by its league day (twice today), apart from today's date.
  const svg = panel.locator('svg[aria-label="Price history, League"]')
  await expect(svg.locator('text', { hasText: /^day 18$/ })).toHaveCount(1)
  await overlay.snap('price history last league')

  // Hover: the app's card beside the chart names this league's price that
  // day and last league's on the same league day; the guide and dots sit on
  // the named day, not under the pointer.
  const box = (await svg.boundingBox())!
  const card = overlay.page.locator('[role="tooltip"][data-w-popup]')
  await overlay.page.mouse.move(box.x + 3, box.y + box.height / 2)
  await expect(card).toBeVisible()
  await expect(card).toContainText(/^League day 1(?![0-9])/)
  await expect(card).toContainText(/Covens\s*[A-Z][a-z]{2} \d{1,2}, \d{4}:\s*[\d.,]+ ?(c|div)/)
  await expect(card).toContainText(/Allflame \(last league\)\s*[A-Z][a-z]{2} \d{1,2}, \d{4}:\s*[\d.,]+ ?(c|div)/)
  const guide = svg.locator('[data-chart-guide]')
  await expect(guide).toHaveCount(1)
  const firstX = await svg.evaluate(el => Number((el.querySelector('[data-hover-dot]') as SVGCircleElement).getAttribute('cx')))
  expect(Number(await guide.getAttribute('x1'))).toBeCloseTo(firstX, 1)
  const plotLeft = await svg.evaluate(el => (el.querySelector('[data-y-label]') as SVGTextElement).getBBox().x)
  expect(firstX).toBeGreaterThan(plotLeft)
  await expect(svg.locator('[data-hover-last-dot]')).toHaveCount(1)
  // One unit for both prices.
  const units = (await card.innerText()).match(/\d ?(c|div)\b/g)!.map(u => u.replace(/^\d ?/, ''))
  expect(units).toHaveLength(2)
  expect(units[0]).toBe(units[1])
  // Beside the chart, not over its lines.
  const cb = (await card.boundingBox())!
  expect(cb.x >= box.x + box.width - 1 || cb.x + cb.width <= box.x + 1).toBe(true)
  await overlay.snap('price history last league hover')

  // On today's dot the card stays (the dot's own title doesn't take over).
  const today = svg.locator('circle[r="3.2"]')
  const tb = (await today.boundingBox())!
  await overlay.page.mouse.move(tb.x + tb.width / 2, tb.y + tb.height / 2)
  await expect(card).toContainText(/^League day 9(?![0-9])/)
  await expect(card).toContainText('Covens')
  // Past today only last league is drawn: the card names it alone.
  await overlay.page.mouse.move(box.x + box.width - 3, box.y + box.height / 2)
  await expect(card).toContainText(/^League day 1[5-9](?![0-9])/)
  await expect(card).not.toContainText('Covens')
  await expect(card).toContainText('Allflame (last league)')
  await overlay.page.mouse.move(box.x - 40, box.y - 40)
  await expect(card).toHaveCount(0)
  await expect(guide).toHaveCount(0)

  // Other ranges keep their chart as it was.
  await panel.getByText('7 days', { exact: true }).click()
  await expect(line).toHaveCount(0)
  await expect(panel.locator('[data-league-day]')).toHaveCount(0)
  await expect(panel.locator('[data-chart-legend]')).toHaveCount(0)
  // No two-line card here: this range keeps its own dot titles.
  const week = (await panel.locator('svg[aria-label="Price history, 7 days"]').boundingBox())!
  await overlay.page.mouse.move(week.x + week.width / 2, week.y + week.height / 2)
  await overlay.page.waitForTimeout(700)
  await expect(overlay.page.locator('[role="tooltip"]', { hasText: /Covens|last league/ })).toHaveCount(0)
  await expect(panel.locator('[data-chart-guide]')).toHaveCount(0)
  await overlay.page.mouse.move(0, 0)
  // Asked once: the same item again is answered from the day's copy.
  await panel.getByText('League', { exact: true }).click()
  await expect(line).toHaveCount(1)
  expect(asked).toHaveLength(1)
  expect(overlay.errors).toEqual([])
})

test('PoE 2: no last-league line and nothing asked of poe.ninja for it', async ({ overlay }) => {
  await routePoe2(overlay)
  const asked = await routeDetails(overlay.page)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('UniqueMageblood'))
  const panel = overlay.widget('price-check')
  await expect(panel).toContainText('Mageblood', { timeout: 20_000 })
  // Its chart is drawn (poe.ninja's week for a PoE 2 unique): hovering it shows
  // no last-league card, no guide, and breaks nothing.
  await panel.getByTitle('Show more detail and what drives the price').click({ timeout: 10_000 })
  await panel.getByTitle(/Show price history/).click()
  const chart = panel.locator('svg[aria-label^="Price history"]')
  await expect(chart).toBeVisible()
  const hoverChart = async () => {
    const b = (await chart.boundingBox())!
    await overlay.page.mouse.move(b.x + 3, b.y + b.height / 2)
    await overlay.page.mouse.move(b.x + b.width / 2, b.y + b.height / 2)
    await overlay.page.waitForTimeout(700)
    await expect(overlay.page.locator('[role="tooltip"]', { hasText: /last league/i })).toHaveCount(0)
    await expect(panel.locator('[data-chart-guide]')).toHaveCount(0)
    await overlay.page.mouse.move(0, 0)
  }
  await hoverChart()
  // The League range too, when PoE 2 offers it: still no last league.
  const league = panel.getByText('League', { exact: true })
  if (await league.isVisible()) {
    await league.click()
    if (await chart.isVisible()) await hoverChart()
  }
  expect(overlay.errors).toEqual([])
  await expect(panel.locator('[data-last-league]')).toHaveCount(0)
  await expect(panel.locator('[data-league-day]')).toHaveCount(0)
  await expect(panel.locator('[data-legend-last]')).toHaveCount(0)
  expect(asked).toEqual([])
  await overlay.snap('price history last league poe2')
})

test('PoE 1 at 130% text: the hover card fits beside the chart and names both leagues', async ({ overlay, fakeApp }) => {
  await overlay.page.addInitScript(() => { try { localStorage.setItem('woke.textScale', '130') } catch {} })
  seedDaily(fakeApp.opts.userData)
  await routeLeagues(overlay.page)
  await routeNinja(overlay.page)
  await routeDetails(overlay.page)
  await overlay.boot({ patch: inCovens })
  await overlay.copyItem('items/unique-headhunter.txt')
  const panel = overlay.widget('price-check')
  await expect(panel.locator('.w-pc-foot')).toContainText('listings', { timeout: 20_000 })
  await openLeagueChart(panel)
  await expect(panel.locator('[data-last-league]')).toHaveCount(1, { timeout: 15_000 })
  const svg = panel.locator('svg[aria-label="Price history, League"]')
  const sb = (await svg.boundingBox())!
  await overlay.page.mouse.move(sb.x + 3, sb.y + sb.height / 2)
  const card = overlay.page.locator('[role="tooltip"][data-w-popup]')
  await expect(card).toContainText('Covens')
  await expect(card).toContainText('Allflame (last league)')
  const cb = (await card.boundingBox())!
  expect(cb.x >= sb.x + sb.width - 1 || cb.x + cb.width <= sb.x + 1).toBe(true)
  const vp = overlay.page.viewportSize()!
  expect(cb.x + cb.width).toBeLessThanOrEqual(vp.width)
  await overlay.snap('price history last league 130')
  expect(overlay.errors).toEqual([])
})
