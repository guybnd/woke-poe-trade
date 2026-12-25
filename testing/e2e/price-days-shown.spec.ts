// PoE 2's price line is the app's own daily record: it shows only the days it
// has prices of and says how many, never a flat line called 7 days. PoE 1's is
// poe.ninja's week, as it was.
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { ANNUL, POE2_LEAGUE, poe2League, routePoe2 } from './poe2-world'

const MARKET = { wmType: 'woke-market-tracker', wmWants: 'show', wmFlags: ['uninitialized'], anchor: { pos: 'tl', x: 20, y: 12 } }
const ORBS = ['Divine Orb', 'Orb of Annulment']

// The app's record: the day before yesterday and yesterday (today's comes with the prices).
async function twoDays (overlay: Overlay) {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await routePoe2(overlay)
  await overlay.page.addInitScript(([league, orbs]) => {
    const days = [2, 1].map(n => new Date(Date.now() - n * 86400_000).toISOString().slice(0, 10))
    const prices = Object.fromEntries((orbs as string[]).map(o => [`Currency|${o}|`, [13, 14]]))
    try { localStorage.setItem('woke.poe2.priceDays.' + league, JSON.stringify({ days, prices })) } catch {}
  }, [POE2_LEAGUE, ORBS] as const)
}

test('PoE 2: two saved days read as 2 days in Market and its tip', async ({ overlay }) => {
  await twoDays(overlay)
  await overlay.boot({ game: 'poe2', overlayActive: true, patch: poe2League, widgets: [MARKET] })
  const panel = overlay.widget('woke-market-tracker')
  const row = panel.locator('.w-row', { hasText: 'Divine Orb' }).first()
  await expect(row.locator('[data-price-short]')).toHaveText('2d', { timeout: 20_000 })
  // A third of a week's width.
  expect((await row.locator('svg').boundingBox())!.width).toBeLessThan(30)
  await row.hover()
  const tip = overlay.page.getByRole('tooltip')
  await expect(tip).toContainText('Saved prices of 3 of the last 7 days')
  await expect(tip).toContainText('· 2 days: ')
  await expect(tip).not.toContainText('Priced every day')
  await expect(tip).not.toContainText('7 days:')
  await overlay.snap('poe2 market three saved days')
  await overlay.page.mouse.move(1800, 1000)
  // A row with today's price only.
  await expect(panel.getByText('Not enough data').first()).toHaveAttribute('title', /for today only/)
  expect(overlay.errors).toEqual([])
})

test('PoE 2: and on the instant card', async ({ overlay }) => {
  await twoDays(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(ANNUL)
  const card = overlay.page.getByTestId('instant-ninja-card')
  await card.getByTestId('instant-ninja-range-7d').click()
  await expect(card.getByTestId('instant-ninja-change')).toContainText('% in 2 days')
  await overlay.snap('poe2 instant card three saved days')
  expect(overlay.errors).toEqual([])
})

test('PoE 1: a full week is still 7 days, with nothing added', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ overlayActive: true, widgets: [MARKET] })
  const row = overlay.widget('woke-market-tracker').locator('.w-row', { hasText: 'Divine Orb' }).first()
  await expect(row.locator('svg')).toHaveCount(1, { timeout: 20_000 })
  await expect(row.locator('[data-price-short]')).toHaveCount(0)
  expect((await row.locator('svg').boundingBox())!.width).toBeGreaterThan(60)
  await row.hover()
  await expect(overlay.page.getByRole('tooltip')).toContainText('Priced every day')
  await overlay.snap('poe1 market week')
  expect(overlay.errors).toEqual([])
})
