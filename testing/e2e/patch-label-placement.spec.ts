// Patch labels on the price check's Price history stay off the price line
// (WOKEPOET-925): a price that peaks at a patch (like The Doctor around
// 3.30.0c) used to have the version written right over its line. The label
// now moves to the bottom edge, or the other side of its mark, where no line runs.
import fs from 'node:fs'
import path from 'node:path'
import type { Locator, Page } from '@playwright/test'
import { test, expect } from './harness'
import { POE2_LEAGUE, poe2Item, poe2League, routePoe2 } from './poe2-world'

const DAY = 24 * 3600e3
// A league no other spec uses: the fake main process keeps daily files once read.
const LEAGUE = 'Patch Peak'
const inLeague = (c: any) => { c.leagueId = LEAGUE } // eslint-disable-line @typescript-eslint/no-explicit-any
const STARTED = Date.now() - 8.5 * DAY

// The real patch list draws its own marks on this chart, and a mark too close to the
// test's one hides its label. So the test's patch goes on the peak (2.5 to 5.5 days ago)
// where it is farthest from any real patch, whatever today's date.
const PATCHES = new URL('../../renderer/public/data/league/patches.json', import.meta.url)
function clearOfRealPatches (): number {
  const list = JSON.parse(fs.readFileSync(PATCHES, 'utf8'))
  const real: number[] = (Array.isArray(list) ? list : Object.values(list).flat())
    .map((p: { at?: string }) => Date.parse(p.at ?? '')).filter(Number.isFinite)
  let best = 4
  let bestGap = -1
  for (let d = 2.75; d <= 5.25; d += 0.25) {
    const at = Date.now() - d * DAY
    const gap = Math.min(Infinity, ...real.map(t => Math.abs(t - at)))
    if (gap > bestGap) { bestGap = gap; best = d }
  }
  return best
}

// "2026/12/01 02:40:10" in local time, as the game writes it.
function logTime (ms: number): string {
  const d = new Date(ms)
  const p = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}/${p(d.getMonth() + 1)}/${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`
}

// A game start `daysAgo` days back on a version no list knows.
function gameStart (tag: string, daysAgo: number): string[] {
  const t = logTime(Date.now() - daysAgo * DAY)
  return [
    `${t} ***** LOG FILE OPENING *****`,
    `${t} 1285490468 f9543648 [INFO Client 70924] [HTTP2] User agent: PoE ${tag} Windows x64`
  ]
}

async function routeLeagues (page: Page) {
  await page.route('**/proxy/www.pathofexile.com/api/leagues**', route => route.fulfill({
    contentType: 'application/json',
    body: JSON.stringify([
      { id: 'Standard', realm: 'pc', rules: [], startAt: '2013-01-23T21:00:00Z' },
      { id: LEAGUE, realm: 'pc', rules: [], startAt: new Date(STARTED).toISOString() }
    ])
  }))
}

// poe.ninja lists Headhunter with its base as the variant.
const DENSE = new URL('../fixtures/http/poe.ninja/poe1/api/economy/current/dense/overviews.json', import.meta.url)
async function routeNinja (page: Page, chaos: number) {
  const dense = JSON.parse(fs.readFileSync(DENSE, 'utf8'))
  dense.itemOverviews.find((o: { type: string }) => o.type === 'UniqueAccessory').lines
    .push({ name: 'Headhunter', variant: 'Leather Belt', chaos, graph: [12, 15, 10, 8, 5, 3, 0] })
  await page.route('**/proxy/poe.ninja/poe1/api/economy/current/dense/overviews**', route => route.fulfill({ contentType: 'application/json', body: JSON.stringify(dense) }))
  await page.route('**/proxy/poe.ninja/*/api/economy/**/details**', route => route.fulfill({ status: 404, json: {} }))
}

// Saved daily prices, made up: flat, then high for four days around the patch, then down.
function seedDaily (userData: string, prices: number[]) {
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

/**
 * Every patch label drawn on the chart, with how close the chart's lines
 * (the price line and last league's line; not the filled area) come to it,
 * in chart units: from the label's box to the line's edge (its middle less
 * half its stroke width). Read from the page: the label's box and points along each line.
 */
async function labelGaps (chart: Locator): Promise<Array<{ label: string, gap: number }>> {
  return await chart.evaluate((svg) => {
    const lines = Array.from(svg.querySelectorAll<SVGPathElement>(':scope > path'))
      .filter(p => !/Z\s*$/.test(p.getAttribute('d') ?? ''))
    return Array.from(svg.querySelectorAll<SVGTextElement>('[data-patch-mark] text')).map(t => {
      const b = t.getBBox()
      let gap = Infinity
      for (const p of lines) {
        const half = parseFloat(getComputedStyle(p).strokeWidth) / 2 || 0
        const len = p.getTotalLength()
        for (let s = 0; s <= len; s += 0.5) {
          const pt = p.getPointAtLength(s)
          const dx = Math.max(b.x - pt.x, 0, pt.x - (b.x + b.width))
          const dy = Math.max(b.y - pt.y, 0, pt.y - (b.y + b.height))
          gap = Math.min(gap, Math.hypot(dx, dy) - half)
        }
      }
      return { label: t.textContent ?? '', gap }
    })
  })
}

for (const scale of [100, 130]) {
  test(`PoE 1: a price peak at a patch, the label sits clear of the price line (Text size ${scale}%)`, async ({ overlay, fakeApp }) => {
    await overlay.page.setViewportSize({ width: 2560, height: 1440 })
    // Text size grows the label inside the chart (the chart itself doesn't grow).
    if (scale !== 100) await overlay.page.addInitScript(v => { try { localStorage.setItem('woke.textScale', v) } catch {} }, String(scale))
    seedDaily(fakeApp.opts.userData, [40, 45, 50, 120, 125, 122, 124, 60, 55])
    await routeLeagues(overlay.page)
    await routeNinja(overlay.page, 50)
    await overlay.boot({ patch: inLeague, logBefore: gameStart('release/tags/3.30.9', clearOfRealPatches()) })
    await overlay.copyItem('items/unique-headhunter.txt')
    const panel = overlay.widget('price-check')
    await expect(panel.locator('.w-pc-foot')).toContainText('listings', { timeout: 20_000 })
    await panel.getByTitle('Show more detail and what drives the price').click()
    await panel.getByText('League', { exact: true }).click()
    const chart = panel.locator('svg[aria-label="Price history, League"]')
    await expect(chart).toBeVisible({ timeout: 15_000 })
    const mark = chart.locator('[data-patch="seen 3.30.9"]')
    await expect(mark).toHaveCount(1)
    // The label still shows (not just left to the hover)...
    await expect(mark.locator('text')).toHaveText('seen 3.30.9')
    // ...and no label touches a line, nor runs out of the chart.
    const gaps = await labelGaps(chart)
    expect(gaps.map(g => g.label)).toContain('seen 3.30.9')
    for (const g of gaps) expect(g.gap, `${g.label} is ${g.gap.toFixed(1)} from a line`).toBeGreaterThan(1)
    const inside = await chart.evaluate(svg => Array.from(svg.querySelectorAll<SVGTextElement>('[data-patch-mark] text')).every(t => {
      const b = t.getBBox()
      const vb = (svg as SVGSVGElement).viewBox.baseVal
      return b.x >= 0 && b.y >= 0 && b.x + b.width <= vb.width && b.y + b.height <= vb.height
    }))
    expect(inside).toBe(true)
    await chart.scrollIntoViewIfNeeded()
    await overlay.snap(`patch label clear of a price peak ${scale}`)
    expect(overlay.errors).toEqual([])
  })
}

test('PoE 2: a price peak at a patch on the 7 days chart, the label sits clear of the line', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await routePoe2(overlay)
  // Mageblood (PoE 2's own daily price record, made up): high for the four days around the patch.
  const ov = JSON.parse(fs.readFileSync(new URL('../fixtures/poe2-ninja/UniqueAccessories.json', import.meta.url), 'utf8'))
  ov.lines.find((l: { name: string }) => l.name === 'Mageblood').primaryValue = 100
  await overlay.page.route('**/poe.ninja/poe2/api/economy/stash/current/item/overview*', route =>
    new URL(route.request().url()).searchParams.get('type') === 'UniqueAccessories'
      ? route.fulfill({ contentType: 'application/json', body: JSON.stringify(ov) })
      : route.fallback())
  const chaos = 100 * ov.core.rates.chaos
  await overlay.page.addInitScript(([league, week]) => {
    const days = [6, 5, 4, 3, 2, 1].map(n => new Date(Date.now() - n * 86400_000).toISOString().slice(0, 10))
    try { localStorage.setItem('woke.poe2.priceDays.' + league, JSON.stringify({ days, prices: { 'UniqueAccessory|Mageblood|Utility Belt': week } })) } catch {}
  }, [POE2_LEAGUE, [0.9, 1, 2.4, 2.5, 2.45, 2.5].map(f => Number((chaos * f).toPrecision(4)))] as const)
  // PoE 2 wrote 4.x for its 0.x patches: 4.5.9 is 0.5.9.
  await overlay.boot({ game: 'poe2', patch: poe2League, logBefore: gameStart('poe2_production/tags/4.5.9', 2.5) })
  await overlay.copyItem(poe2Item('UniqueMageblood'))
  const panel = overlay.widget('price-check')
  await expect(panel.locator('.w-pc-foot')).toContainText('listings', { timeout: 20_000 })
  await panel.getByTitle('Show more detail and what drives the price').click()
  const chart = panel.locator('svg[aria-label="Price history, 7 days"]')
  await expect(chart).toBeVisible({ timeout: 15_000 })
  const mark = chart.locator('[data-patch="seen 0.5.9"]')
  await expect(mark).toHaveCount(1)
  await expect(mark.locator('text')).toHaveText('seen 0.5.9')
  const gaps = await labelGaps(chart)
  expect(gaps.map(g => g.label)).toContain('seen 0.5.9')
  for (const g of gaps) expect(g.gap, `${g.label} is ${g.gap.toFixed(1)} from a line`).toBeGreaterThan(1)
  await chart.scrollIntoViewIfNeeded()
  await overlay.snap('poe2 patch label clear of a price peak')
  expect(overlay.errors).toEqual([])
})
