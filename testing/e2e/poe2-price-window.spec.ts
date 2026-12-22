// PoE 2's price check window on 1.0's first day (Guy's Stone of Lazhwar
// screenshot, 12 Dec 2026): the league's short name in the title bar, every
// mod read, and a search that finds nothing says so, with one click to search
// every online seller (Merchant only found no Lazhwar on launch day).
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { routePoe2, poe2Item } from './poe2-world'
import type { Poe2Listing } from './poe2-world'

const LEAGUE = 'Conquerors of Wraeclast'
const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }

async function lazhwar (overlay: Overlay, listings?: Poe2Listing[]) {
  const trade = await routePoe2(overlay, { listings })
  await overlay.page.route('**/api/trade2/data/leagues', route => route.fulfill({
    json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }, { id: LEAGUE, realm: 'poe2', text: LEAGUE }, { id: `HC ${LEAGUE}`, realm: 'poe2', text: `HC ${LEAGUE}` }] }
  }))
  await overlay.boot({
    game: 'poe2',
    patch: (config: any) => { config.woke = { ...(config.woke ?? {}), poe2: { ...(config.woke?.poe2 ?? {}), leagueId: LEAGUE } } } // eslint-disable-line @typescript-eslint/no-explicit-any
  })
  await overlay.copyItem(poe2Item('StoneOfLazhwar'))
  return { trade, panel: overlay.widget('price-check') }
}

test('Stone of Lazhwar in Conquerors: short title, every mod read', async ({ overlay }) => {
  const { trade, panel } = await lazhwar(overlay)
  const title = panel.locator('[data-price-title-text]')
  await expect(title).toHaveText('Conquerors')
  await expect(title).toHaveAttribute('title', LEAGUE)
  await expect(panel.getByText('Stone of Lazhwar').first()).toBeVisible()
  await expect(panel.getByText('Not recognized modifier')).toHaveCount(0)
  // Mods header counts the mods on show, also when none are searched (pick C); the
  // fixed lines sit behind "+2 hidden" (Guy's compact pick A, Dec 12). The rolled
  // +(10-15) Intelligence implicit is a row of its own (Guy, Dec 22).
  await expect(panel.getByText(/^Mods \d+ of 3$/)).toBeVisible()
  await expect(panel.locator('[data-hidden-toggle]')).toHaveText('+2 hidden')
  await expect(panel.getByText('Stats ignored')).toHaveCount(0)
  await expect.poll(() => trade.searches.length).toBeGreaterThan(0)
  await overlay.snap('poe2 lazhwar conquerors')
  if (process.env.WOKE_PANEL_SHOT) await panel.screenshot({ path: process.env.WOKE_PANEL_SHOT })
})

test('no Merchant listings: the window says so, and one click searches every online seller', async ({ overlay }) => {
  const { trade, panel } = await lazhwar(overlay, [])
  const empty = panel.locator('[data-no-listings]')
  await expect(empty).toContainText('No listings from Merchant sellers')
  await expect.poll(() => trade.searches.at(-1)?.body.query.status.option).toBe('securable')
  await overlay.snap('poe2 no merchant listings')
  if (process.env.WOKE_PANEL_SHOT) await panel.screenshot({ path: process.env.WOKE_PANEL_SHOT.replace('.png', '-empty.png') })
  const before = trade.searches.length
  await empty.locator('[data-search-everyone]').click()
  await expect.poll(() => trade.searches.at(-1)?.body.query.status.option).toBe('available')
  await expect(empty).toContainText('No listings.')
  // One click, one search (the trade site's search limit is tight).
  await overlay.page.waitForTimeout(500)
  expect(trade.searches.length - before).toBe(1)
  await expect(empty.locator('[data-search-everyone]')).toHaveCount(0)
})

test('PoE 1: the same empty search line and its one click, on a unique belt', async ({ overlay }) => {
  const searches: Array<{ query: { status: { option: string } } }> = []
  await overlay.page.route('**/api/trade/search/**', (route) => {
    searches.push(route.request().postDataJSON())
    return route.fulfill({ contentType: 'application/json', headers: LIMITS, body: JSON.stringify({ id: 'q', total: 0, result: [] }) })
  })
  await overlay.boot()
  await overlay.copyItem('items/unique-belt-twice-corrupted.txt')
  const panel = overlay.widget('price-check')
  await expect(panel.locator('[data-price-title-text]')).toHaveText('Testleague')
  const empty = panel.locator('[data-no-listings]')
  await expect(empty).toContainText('No listings from Merchant sellers')
  const before = searches.length
  await empty.locator('[data-search-everyone]').click()
  await expect.poll(() => searches.at(-1)?.query.status.option).toBe('available')
  await expect(empty).toContainText('No listings.')
  await overlay.page.waitForTimeout(500)
  expect(searches.length - before).toBe(1)
})
