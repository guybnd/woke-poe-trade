// Same day, last league: the price check's League chart draws last league's
// poe.ninja price as a faint dashed line, lined up by league day, with "day
// N" at the end of this league's line. PoE 2: exchange items only; a unique
// asks for nothing and draws no line.
import fs from 'node:fs'
import path from 'node:path'
import type { Locator, Page } from '@playwright/test'
import { test, expect } from './harness'
import { POE2_LEAGUE, poe2Item, poe2League, routePoe2 } from './poe2-world'
import { siteDir } from './site-snap'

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
  await panel.getByTestId('price-ninja-chip').click()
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
  await expect(panel.locator('[data-listing-count][data-settled]')).toBeVisible({ timeout: 20_000 })
  await openLeagueChart(panel)

  const line = panel.locator('[data-last-league]')
  await expect(line).toHaveCount(1, { timeout: 15_000 })
  await expect(panel.locator('[data-league-day]')).toHaveText(/^day 9$/)
  expect(asked).toHaveLength(1)
  expect(asked[0]).toContain('/stash/current/item/details?league=Allflame&type=UniqueAccessory&id=headhunter-leather-belt')
  // No legend: the hover names each line.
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
  // No two-league card here: the hover reads the point under the mouse, its
  // date and its price in divines and chaos.
  const week = (await panel.locator('svg[aria-label="Price history, 7 days"]').boundingBox())!
  await overlay.page.mouse.move(week.x + week.width / 2, week.y + week.height / 2)
  await expect(panel.locator('[data-chart-guide]')).toHaveCount(1)
  await expect(panel.locator('[data-hover-dot]')).toHaveCount(1)
  const pointCard = overlay.page.locator('[role="tooltip"][data-w-popup]')
  await expect(pointCard).toContainText(/\d div/)
  await expect(pointCard).toContainText(/\d c\b/)
  await expect(overlay.page.locator('[role="tooltip"]', { hasText: /Covens|last league/ })).toHaveCount(0)
  await overlay.snap('price history point hover')
  await overlay.page.mouse.move(0, 0)
  await expect(panel.locator('[data-chart-guide]')).toHaveCount(0)
  // Asked once: the same item again is answered from the day's copy.
  await panel.getByText('League', { exact: true }).click()
  await expect(line).toHaveCount(1)
  expect(asked).toHaveLength(1)
  expect(overlay.errors).toEqual([])
})

// PoE 2 (pick "lastleague"): an exchange item that is searched as listings
// (no trade2 bulk tag: 1.0 took lineage supports off it, 1.0.1 put The
// Triskelion Reforged on it), here Ahn's Citadel, gets Forbidden Rites'
// line on the Conquerors of Wraeclast chart. Conquerors opens on its own date
// (Leagues.ts: 11 Dec 2026, 19:00 UTC); the page's clock is set to its day 6.
const CONQUERORS = 'Conquerors of Wraeclast'
const CONQ_NOW = Date.parse('2026-12-17T07:00:00Z')
const TRISK_RITES = new URL('../fixtures/ninja-history/poe2-forbidden-rites-the-triskelion-reforged.json', import.meta.url)

async function routeConquerors (overlay: Parameters<typeof routePoe2>[0]): Promise<string[]> {
  const page = overlay.page
  const core = { items: [], rates: { exalted: 400, chaos: 14 }, primary: 'divine', secondary: 'chaos' }
  await page.route('**/api/trade2/data/leagues', route => route.fulfill({
    json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }, { id: CONQUERORS, realm: 'poe2', text: CONQUERORS }] }
  }))
  await page.route('**/poe.ninja/poe2/api/economy/exchange/current/overview*', (route) => {
    if (new URL(route.request().url()).searchParams.get('type') !== 'LineageSupportGems') return route.fallback()
    return route.fulfill({ json: { core, items: [{ id: 'ahns-citadel', name: "Ahn's Citadel", category: 'LineageSupportGems', detailsId: 'ahns-citadel' }], lines: [{ id: 'ahns-citadel', primaryValue: siteDir ? 1.42 : 3.6, volumePrimaryValue: 20 }] } })
  })
  // Details: Forbidden Rites' real answer (The Triskelion Reforged's, standing in for the gem's); Conquerors' own first days (a stand-in, priced in divines; near Forbidden Rites' for the website's picture).
  const asked: string[] = []
  const rites = JSON.parse(fs.readFileSync(TRISK_RITES, 'utf8'))
  const opened = Date.parse('2026-12-12T00:00:00Z')
  const days = Math.floor((CONQ_NOW - opened) / DAY) + 1
  const conq = {
    core,
    pairs: [{ id: 'divine', history: Array.from({ length: days }, (_, i) => ({ timestamp: new Date(opened + i * DAY).toISOString().slice(0, 19) + 'Z', rate: siteDir ? [2.1, 1.75, 1.6, 1.72, 1.5, 1.42][Math.min(i, 5)] : Number((6 - 2.4 * Math.min(1, i / 6)).toFixed(2)), volumePrimaryValue: 30 })) }]
  }
  await page.route('**/poe.ninja/poe2/api/economy/exchange/current/details*', (route) => {
    const q = new URL(route.request().url()).searchParams
    if (q.get('id') !== 'ahns-citadel' || q.get('type') !== 'LineageSupportGems') return route.fulfill({ status: 404, json: {} })
    asked.push(`${q.get('league')}|${q.get('type')}|${q.get('id')}`)
    return route.fulfill({ json: q.get('league') === 'Forbidden Rites' ? rites : conq })
  })
  return asked
}
const inConquerors = (c: any) => { c.woke = { ...(c.woke ?? {}), poe2: { ...(c.woke?.poe2 ?? {}), leagueId: CONQUERORS } } } // eslint-disable-line @typescript-eslint/no-explicit-any

test('PoE 2: an exchange item searched as listings gets Forbidden Rites as last league', async ({ overlay }) => {
  await routePoe2(overlay)
  const asked = await routeConquerors(overlay)
  await overlay.page.clock.install({ time: CONQ_NOW })
  await overlay.boot({ game: 'poe2', patch: inConquerors })
  // A gem's card comes first; Space searches its listings. Pressed before the
  // prices are in, the check opens the window: again until the card shows.
  const gemCard = overlay.page.getByTestId('instant-ninja-card')
  await expect(async () => {
    await overlay.copyItem(poe2Item('LineageSupportGem'))
    await expect(gemCard).toBeVisible({ timeout: 1500 })
  }).toPass({ timeout: 30_000 })
  await overlay.page.keyboard.press('Space')
  const panel = overlay.widget('price-check')
  await expect(panel.locator('[data-listing-count][data-settled]')).toBeVisible({ timeout: 20_000 })
  await openLeagueChart(panel)
  const line = panel.locator('[data-last-league]')
  await expect(line).toHaveCount(1, { timeout: 15_000 })
  await expect(panel.locator('[data-league-day]')).toHaveText(/^day 6$/)
  expect(asked).toContain('Forbidden Rites|LineageSupportGems|ahns-citadel')
  await overlay.snap('poe2 price history last league')

  // The hover names both leagues, Forbidden Rites as last league.
  const svg = panel.locator('svg[aria-label="Price history, League"]')
  const box = (await svg.boundingBox())!
  const card = overlay.page.locator('[role="tooltip"][data-w-popup]')
  await overlay.page.mouse.move(box.x + 3, box.y + box.height / 2)
  await expect(card).toContainText(/^League day 1(?![0-9])/)
  await expect(card).toContainText(CONQUERORS)
  await expect(card).toContainText('Forbidden Rites (last league)')
  await overlay.snap('poe2 price history last league hover')
  await overlay.page.mouse.move(0, 0)
  expect(overlay.errors).toEqual([])
})

test('PoE 2 unique: no last-league line and nothing asked of poe.ninja for it', async ({ overlay }) => {
  await routePoe2(overlay)
  const asked = await routeDetails(overlay.page)
  // The app's own record has yesterday's price: a line to draw.
  await overlay.page.addInitScript((league) => {
    const days = [new Date(Date.now() - 86400_000).toISOString().slice(0, 10)]
    try { localStorage.setItem('woke.poe2.priceDays.' + league, JSON.stringify({ days, prices: { 'UniqueAccessory|Mageblood|Utility Belt': [3000] } })) } catch {}
  }, POE2_LEAGUE)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('UniqueMageblood'))
  const panel = overlay.widget('price-check')
  await expect(panel).toContainText('Mageblood', { timeout: 20_000 })
  // Its chart is drawn (the app's saved days for a PoE 2 unique): hovering it shows
  // no last-league card, only the point's own card, its price in exalts too.
  await panel.getByTestId('price-ninja-chip').click({ timeout: 10_000 })
  const chart = panel.locator('svg[aria-label^="Price history"]')
  await expect(chart).toBeVisible()
  const hoverChart = async () => {
    const b = (await chart.boundingBox())!
    await overlay.page.mouse.move(b.x + 3, b.y + b.height / 2)
    await overlay.page.mouse.move(b.x + b.width / 2, b.y + b.height / 2)
    await overlay.page.waitForTimeout(700)
    await expect(overlay.page.locator('[role="tooltip"]', { hasText: /last league/i })).toHaveCount(0)
    await expect(panel.locator('[data-chart-guide]')).toHaveCount(1)
    await expect(overlay.page.locator('[role="tooltip"][data-w-popup]')).toContainText(/\d ex/)
    await overlay.page.mouse.move(0, 0)
    await expect(panel.locator('[data-chart-guide]')).toHaveCount(0)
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
  await expect(panel.locator('[data-listing-count][data-settled]')).toBeVisible({ timeout: 20_000 })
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
