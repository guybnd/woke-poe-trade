// Game patches as thin marks on the price charts: the Market's Prices lines
// and the price check's Price history. A version
// Client.txt shows that the shipped list doesn't know is marked "seen <version>"
// at the game start that first ran it.
import { test, expect } from './harness'
import { POE2_LEAGUE, poe2League, routePoe2 } from './poe2-world'

// "2026/12/01 02:40:10" in local time, as the game writes it.
function logTime (ms: number): string {
  const d = new Date(ms)
  const p = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}/${p(d.getMonth() + 1)}/${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`
}

// A game start two days ago on a version no list knows, the line as the game writes it.
function gameStart (tag: string): string[] {
  const t = logTime(Date.now() - 2 * 86400_000)
  return [
    `${t} ***** LOG FILE OPENING *****`,
    `${t} 1285490468 f9543648 [INFO Client 70924] [HTTP2] User agent: PoE ${tag} Windows x64`
  ]
}

// Hovers the middle of a mark and returns the patch label of what the mouse
// is over there (its hover text comes from that element's <title>), or null
// when something else (the price line's area) is on top.
async function hoverMark (overlay: { page: import('@playwright/test').Page }, mark: import('@playwright/test').Locator): Promise<string | null> {
  // The mark's hover line (the group's box also holds its label).
  const box = (await mark.locator('line').last().boundingBox())!
  const x = box.x + box.width / 2
  // Low in the chart: under the price line, where its filled area is.
  const y = box.y + box.height * 0.85
  await overlay.page.mouse.move(x, y)
  const over = await overlay.page.evaluate(([px, py]) => {
    const el = document.elementFromPoint(px, py)
    const g = el?.closest('[data-patch]')
    return g && el?.querySelector('title') ? g.getAttribute('data-patch') : null
  }, [x, y])
  await overlay.page.mouse.move(5, 5)
  return over
}

test('PoE 1: the Prices lines carry a thin mark at a game patch, named on hover', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot({
    overlayActive: true,
    logBefore: gameStart('release/tags/3.30.9'),
    widgets: [{ wmType: 'woke-market-tracker', wmWants: 'show', wmFlags: ['uninitialized'], anchor: { pos: 'tl', x: 20, y: 12 } }]
  })
  const panel = overlay.widget('woke-market-tracker')
  const row = panel.locator('.w-row', { hasText: 'Divine Orb' }).first()
  await expect(row).toBeVisible({ timeout: 20_000 })
  const mark = row.locator('[data-patch="seen 3.30.9"]')
  await expect(mark).toHaveCount(1)
  await expect(mark.locator('title')).toHaveText(/^Patch 3\.30\.9, seen /)
  // The hover reaches the mark, also low down where the price line's area is.
  expect(await hoverMark(overlay, mark)).toBe('seen 3.30.9')
  // Inside the line: between its two ends.
  const box = await mark.boundingBox()
  const spark = await row.locator('svg').first().boundingBox()
  expect(box!.x).toBeGreaterThan(spark!.x)
  expect(box!.x + box!.width / 2).toBeLessThan(spark!.x + spark!.width)
  await row.scrollIntoViewIfNeeded()
  await overlay.snap('prices line patch mark')

  // 3 hours back: the game start two days ago is out of range.
  await panel.getByRole('button', { name: '3d', exact: true }).click()
  await expect(row.locator('[data-patch="seen 3.30.9"]')).toHaveCount(1)
  await panel.getByRole('button', { name: '24h', exact: true }).click()
  await expect(row.locator('[data-patch="seen 3.30.9"]')).toHaveCount(0)
  expect(overlay.errors).toEqual([])
})

test("PoE 1: the price check's Price history marks a game patch, the version beside the line", async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot({ logBefore: gameStart('release/tags/3.30.9') })
  await overlay.copyItem('items/unique-will-of-uul-netol.txt')
  const check = overlay.widget('price-check')
  // poe.ninja's price first: the trade search may wait for a click.
  const live = check.getByTestId('ninja-verdict-live')
  await expect(live.or(check.getByText(/^Matched:/)).first()).toBeVisible({ timeout: 20_000 })
  if (await live.isVisible()) await live.click()
  await expect(check).toContainText('Matched:')
  const more = check.getByTitle('Show more detail and what drives the price')
  if (await more.count()) await more.first().click()
  await check.getByTitle(/^Show price history/).first().click()
  const chart = check.getByRole('img', { name: /^Price history/ })
  await expect(chart).toBeVisible()
  const mark = chart.locator('[data-patch="seen 3.30.9"]')
  await expect(mark).toHaveCount(1)
  await expect(mark.locator('text')).toHaveText('seen 3.30.9')
  await expect(mark.locator('title')).toHaveText(/^Patch 3\.30\.9, seen /)
  // The hover reaches the mark, also low down where the price line's area is.
  expect(await hoverMark(overlay, mark)).toBe('seen 3.30.9')
  await chart.scrollIntoViewIfNeeded()
  await overlay.snap('price history patch mark')
  expect(overlay.errors).toEqual([])
})

test('PoE 2: the Prices lines mark a PoE 2 patch, and a PoE 1 one never shows', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await routePoe2(overlay)
  // The app's own record of PoE 2 prices (one a day): six past days, so
  // Divine Orb's row has a 7-day line (a fresh profile has today only).
  await overlay.page.addInitScript((league) => {
    const days = [6, 5, 4, 3, 2, 1].map(n => new Date(Date.now() - n * 86400_000).toISOString().slice(0, 10))
    try {
      localStorage.setItem('woke.poe2.priceDays.' + league, JSON.stringify({ days, prices: { 'Currency|Divine Orb|': [14.5, 15, 14.8, 15.3, 15.6, 15.4] } }))
      // PoE 1 once saw 3.30.8: never a mark in PoE 2.
      localStorage.setItem('woke.seenVersions', JSON.stringify({ poe1: [{ v: '3.30.8', at: Date.now() - 2 * 86400_000 }] }))
    } catch {}
  }, POE2_LEAGUE)
  await overlay.boot({
    game: 'poe2',
    overlayActive: true,
    // PoE 2 wrote 4.x for its 0.x patches: 4.5.9 is 0.5.9.
    logBefore: gameStart('poe2_production/tags/4.5.9'),
    patch: poe2League,
    widgets: [{ wmType: 'woke-market-tracker', wmWants: 'show', wmFlags: ['uninitialized'], anchor: { pos: 'tl', x: 20, y: 12 } }]
  })
  const panel = overlay.widget('woke-market-tracker')
  const row = panel.locator('.w-row', { hasText: 'Divine Orb' }).first()
  await expect(row.locator('svg')).toHaveCount(1, { timeout: 20_000 })
  const marked = row.locator('[data-patch="seen 0.5.9"]')
  await expect(marked).toBeAttached({ timeout: 20_000 })
  await expect(panel.locator('[data-patch="seen 3.30.8"]')).toHaveCount(0)
  expect(await hoverMark(overlay, marked)).toBe('seen 0.5.9')
  await marked.scrollIntoViewIfNeeded()
  await overlay.snap('poe2 prices line patch mark')
  expect(overlay.errors).toEqual([])
})

// A mark's hover is the app's card (title-tip.ts reads the SVG <title>), not the
// browser's grey box (Guy, Dec 3), in both games; its text is back once the pointer leaves.
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: a patch mark's hover shows in the app's framed card`, async ({ overlay }) => {
    await overlay.page.setViewportSize({ width: 2560, height: 1440 })
    const poe2 = game === 'poe2'
    if (poe2) {
      await routePoe2(overlay)
      await overlay.page.addInitScript((league) => {
        const days = [6, 5, 4, 3, 2, 1].map(n => new Date(Date.now() - n * 86400_000).toISOString().slice(0, 10))
        try { localStorage.setItem('woke.poe2.priceDays.' + league, JSON.stringify({ days, prices: { 'Currency|Divine Orb|': [14.5, 15, 14.8, 15.3, 15.6, 15.4] } })) } catch {}
      }, POE2_LEAGUE)
    }
    await overlay.boot({
      overlayActive: true,
      titleTips: true,
      logBefore: gameStart(poe2 ? 'poe2_production/tags/4.5.9' : 'release/tags/3.30.9'),
      ...(poe2 ? { game, patch: poe2League } : {}),
      widgets: [{ wmType: 'woke-market-tracker', wmWants: 'show', wmFlags: ['uninitialized'], anchor: { pos: 'tl', x: 20, y: 12 } }]
    })
    const label = poe2 ? 'seen 0.5.9' : 'seen 3.30.9'
    const row = overlay.widget('woke-market-tracker').locator('.w-row', { hasText: 'Divine Orb' }).first()
    const mark = row.locator(`[data-patch="${label}"]`)
    await expect(mark).toBeAttached({ timeout: 20_000 })
    await mark.scrollIntoViewIfNeeded()
    const box = (await mark.locator('line').last().boundingBox())!
    await overlay.page.mouse.move(box.x + box.width / 2, box.y + box.height / 2)
    const card = overlay.page.getByRole('tooltip')
    await expect(card).toHaveText(/^Patch \d+\.\d+\.\d+, seen /)
    await expect(card).toHaveClass(/w-tip-card/)
    expect(await card.evaluate(el => { const cs = getComputedStyle(el); return cs.borderImageSource !== 'none' || cs.borderTopColor === 'rgb(107, 86, 54)' })).toBe(true)
    // The browser's box has nothing to draw while the card is up.
    await expect(mark.locator('title')).toHaveCount(0)
    await overlay.snap(`${game} patch mark hover card`)
    await overlay.page.mouse.move(5, 5)
    await expect(card).toHaveCount(0)
    await expect(mark.locator('title')).toHaveText(/^Patch \d+\.\d+\.\d+, seen /)
    expect(overlay.errors).toEqual([])
  })
}
// The patch list file the live data has in use (data/league/patches.json, or
// its download under /live-data/ in the app): a patch only that file has
// shows on the charts, in its own game only, even one listed under the wrong
// game by mistake. The download itself is covered by testing/main/live-data
// and renderer live-data-games tests: the fake host's page isn't Electron.
async function routeLivePatches (overlay: { page: import('@playwright/test').Page }) {
  const at = new Date(Date.now() - 2 * 86400_000).toISOString()
  const asked: string[] = []
  await overlay.page.route('**/data/league/patches.json', async (route) => {
    asked.push(route.request().url())
    await route.fulfill({
      contentType: 'application/json',
      body: JSON.stringify({
        poe1: [{ v: '3.30.8', at, title: '3.30.8 Patch Notes' }, { v: '0.5.8', at, title: 'misfiled' }],
        poe2: [{ v: '0.5.8', at, title: '0.5.8 Patch Notes' }, { v: '3.30.8', at, title: 'misfiled' }]
      })
    })
  })
  return asked
}

test('PoE 1: a patch only the downloaded list has gets its mark, and a PoE 2 one never shows', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  const asked = await routeLivePatches(overlay)
  await overlay.boot({
    overlayActive: true,
    widgets: [{ wmType: 'woke-market-tracker', wmWants: 'show', wmFlags: ['uninitialized'], anchor: { pos: 'tl', x: 20, y: 12 } }]
  })
  const panel = overlay.widget('woke-market-tracker')
  const row = panel.locator('.w-row', { hasText: 'Divine Orb' }).first()
  await expect(row).toBeVisible({ timeout: 20_000 })
  const mark = row.locator('[data-patch="3.30.8"]')
  await expect(mark).toHaveCount(1, { timeout: 20_000 })
  expect(asked.length).toBeGreaterThan(0)
  await expect(panel.locator('[data-patch="0.5.8"]')).toHaveCount(0)
  await row.scrollIntoViewIfNeeded()
  await overlay.snap('prices line downloaded patch mark')
  expect(overlay.errors).toEqual([])
})

test('PoE 2: a patch only the downloaded list has gets its mark, and a PoE 1 one never shows', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await routePoe2(overlay)
  const asked = await routeLivePatches(overlay)
  await overlay.page.addInitScript((league) => {
    const days = [6, 5, 4, 3, 2, 1].map(n => new Date(Date.now() - n * 86400_000).toISOString().slice(0, 10))
    try {
      localStorage.setItem('woke.poe2.priceDays.' + league, JSON.stringify({ days, prices: { 'Currency|Divine Orb|': [14.5, 15, 14.8, 15.3, 15.6, 15.4] } }))
    } catch {}
  }, POE2_LEAGUE)
  await overlay.boot({
    game: 'poe2',
    overlayActive: true,
    patch: poe2League,
    widgets: [{ wmType: 'woke-market-tracker', wmWants: 'show', wmFlags: ['uninitialized'], anchor: { pos: 'tl', x: 20, y: 12 } }]
  })
  const panel = overlay.widget('woke-market-tracker')
  const row = panel.locator('.w-row', { hasText: 'Divine Orb' }).first()
  await expect(row.locator('svg')).toHaveCount(1, { timeout: 20_000 })
  await expect(row.locator('[data-patch="0.5.8"]')).toBeAttached({ timeout: 20_000 })
  expect(asked.length).toBeGreaterThan(0)
  await expect(panel.locator('[data-patch="3.30.8"]')).toHaveCount(0)
  await row.scrollIntoViewIfNeeded()
  await overlay.snap('poe2 prices line downloaded patch mark')
  expect(overlay.errors).toEqual([])
})
