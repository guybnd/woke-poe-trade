// Scrying: maps ranked by what a Scrying Orb adds per map, from the map's own
// divination cards and their prices. Nothing searches trade until Price orbs;
// then the orb's price and payback show. Map and card names have the item
// tooltip (tip-audit gate).
import fs from 'fs'
import { fileURLToPath } from 'url'
import { test, expect } from './harness'

const DENSE = fileURLToPath(new URL('../fixtures/http/poe.ninja/poe1/api/economy/current/dense/overviews.json', import.meta.url))
const FLAT = [0, 0, 0, 0, 0, 0, 0]
const CARDS = JSON.stringify({
  type: 'DivinationCard',
  lines: [
    { name: 'The Celestial Justicar', chaos: 320, graph: FLAT },
    { name: 'Coveted Possession', chaos: 9, graph: FLAT },
    { name: 'Cursed Words', chaos: 4, graph: FLAT },
    { name: 'The Last Supper', chaos: 22, graph: FLAT },
    { name: 'The Warden', chaos: 2, graph: FLAT }
  ]
})
const LIMIT = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
const SLOW = { timeout: 20_000 }

test('Scrying ranks maps by card value, and Price orbs shows the orb and its payback', async ({ overlay }) => {
  const recorded = fs.readFileSync(DENSE, 'utf8')
  await overlay.page.route('**/dense/overviews*', (route) => route.fulfill({
    contentType: 'application/json',
    // Ahead of the recorded rows: the first row of a name is the one counted.
    body: recorded.replace(/\[\s*\{"type":"/, () => `[${CARDS},{"type":"`)
  }))
  const searches: Array<{ query: { type: unknown, status: { option: string } } }> = []
  await overlay.page.route('**/api/trade/search/**', async (route) => {
    const body = route.request().postDataJSON()
    searches.push(body)
    await route.fulfill({ contentType: 'application/json', headers: LIMIT, body: JSON.stringify({ id: `q-${searches.length}`, total: 7, result: ['a', 'b', 'c'] }) })
  })
  await overlay.page.route('**/api/trade/fetch/**', (route) => route.fulfill({
    contentType: 'application/json',
    headers: LIMIT,
    body: JSON.stringify({
      result: route.request().url().split('/fetch/')[1].split('?')[0].split(',').map(id => ({
        id,
        item: { properties: [] },
        listing: { indexed: '2026-11-05T00:00:00Z', price: { amount: 150, currency: 'chaos' }, account: { name: 'seller', lastCharacterName: 'seller_char', online: { league: 'Allflame' } } }
      }))
    })
  }))

  await overlay.boot({
    overlayActive: true,
    widgets: [{ wmType: 'woke-scrying' }],
    patch: c => {
      const w = c.widgets.find((w: { wmType: string }) => w.wmType === 'woke-scrying')
      w.wmFlags = ['invisible-on-blur']
      w.wmWants = 'show'
      w.anchor = { pos: 'cc', x: 50, y: 50 }
    }
  })

  const panel = overlay.widget('woke-scrying')
  // The Celestial Justicar is 1 in 7 of Bone Crypt's own cards, 1 in 15 of Necropolis's.
  const rows = panel.locator('[data-qa="scry-row"]')
  await expect(rows.first()).toContainText('Bone Crypt', SLOW)
  await expect(rows.nth(1)).toContainText('Necropolis')
  // The best map opens on its own, with its cards and what each adds.
  const detail = panel.locator('[data-qa="scry-detail"]')
  await expect(detail).toContainText('Bone Crypt')
  await rows.nth(1).click()
  await expect(detail.locator('[data-qa="scry-card"]').filter({ hasText: 'Coveted Possession' })).toBeVisible()
  await detail.getByText('The Celestial Justicar', { exact: true }).hover()
  await expect(overlay.page.getByRole('tooltip')).toContainText('The Celestial Justicar')
  // A map with no priced card isn't worth scrying.
  await expect(panel.getByText('Worth scrying', { exact: true })).toBeVisible()
  expect(searches).toEqual([])
  // An unpriced orb: its Price button sits in the Orb cell, Pays back a faint dot.
  await expect(detail.locator('[data-qa="scry-pays"]')).toHaveText('·')
  await expect(panel.locator('[data-qa="scry-high"]')).toHaveCount(0)

  // Price: one search, for Necropolis's orb.
  await detail.locator('[data-qa="scry-orb-price"]').click()
  await expect(detail.locator('[data-qa="scry-orb"]')).toContainText('150', SLOW)
  expect(searches).toHaveLength(1)
  expect(searches[0].query.type).toEqual({ discriminator: 'scrying_orb', option: '2279' })
  expect(searches[0].query.status.option).toBe('securable')
  await expect(detail).toContainText(/Pays back\s*\d+ maps?/)
  await expect(rows.nth(1).locator('[data-qa="scry-payback"]')).toHaveText(/^\d+ maps?$|^never$/)
  // Price orbs looks up the rest of the top maps.
  await panel.locator('[data-qa="scry-price-orbs"]').click()
  await expect(rows.first().locator('[data-qa="scry-payback"]')).toBeVisible({ timeout: 30_000 })
  await overlay.snap('scrying ranked with an orb priced')

  // The map you run comes off the gain, and leaves the list.
  await expect(rows.filter({ hasText: /^Cage/ })).toHaveCount(1)
  // Your map is the pinned first row, still changeable there.
  await expect(panel.locator('[data-qa="scry-yours"]')).toBeVisible()
  await panel.locator('select[data-qa="scry-from"]').selectOption('Cage Map')
  await expect(rows.filter({ hasText: /^Cage/ })).toHaveCount(0)
  // Cards per map is a chip with a number menu.
  await expect(panel.locator('[data-qa="scry-cards"]')).toHaveText(/3 cards/)
})

// Scrying Orbs pick A (2026-12-20): poe.ninja's ScryingOrb rows (one per map
// area, real Covens prices) price the orb at once; Price orbs searches trade
// only for maps poe.ninja has no row for.
test('Scrying shows poe.ninja\'s orb price at once, and Price orbs skips those maps', async ({ overlay }) => {
  const recorded = fs.readFileSync(DENSE, 'utf8')
  const SCRY = JSON.stringify({ type: 'ScryingOrb', lines: [{ name: 'Necropolis', chaos: 234.4, graph: FLAT }, { name: 'Bone Crypt', chaos: 11, graph: FLAT }] })
  await overlay.page.route('**/dense/overviews*', (route) => route.fulfill({
    contentType: 'application/json',
    body: recorded.replace(/\[\s*\{"type":"/, () => `[${CARDS},${SCRY},{"type":"`)
  }))
  const searches: Array<{ query: { type: { option: string } } }> = []
  await overlay.page.route('**/api/trade/search/**', async (route) => {
    searches.push(route.request().postDataJSON())
    await route.fulfill({ contentType: 'application/json', headers: LIMIT, body: JSON.stringify({ id: `q-${searches.length}`, total: 0, result: [] }) })
  })
  await overlay.boot({
    overlayActive: true,
    widgets: [{ wmType: 'woke-scrying' }],
    patch: c => {
      const w = c.widgets.find((w: { wmType: string }) => w.wmType === 'woke-scrying')
      w.wmFlags = ['invisible-on-blur']
      w.wmWants = 'show'
      w.anchor = { pos: 'cc', x: 50, y: 50 }
    }
  })
  const panel = overlay.widget('woke-scrying')
  const rows = panel.locator('[data-qa="scry-row"]')
  await expect(rows.nth(1)).toContainText('Necropolis', SLOW)
  await rows.nth(1).click()
  const detail = panel.locator('[data-qa="scry-detail"]')
  // The orb's price and payback with no search.
  // 234.4c shows as 1.3 divine at the recorded divine rate.
  await expect(detail.locator('[data-qa="scry-orb"]')).toContainText('1.3', SLOW)
  await expect(detail.locator('[data-qa="scry-orb-ninja"]')).toBeVisible()
  await expect(detail.locator('[data-qa="scry-orb-price"]')).toHaveCount(0)
  await expect(rows.nth(1).locator('[data-qa="scry-payback"]')).toBeVisible()
  expect(searches).toEqual([])
  // Price orbs: never Necropolis's (2279) or Bone Crypt's.
  await panel.locator('[data-qa="scry-price-orbs"]').click()
  await overlay.page.waitForTimeout(500)
  expect(searches.map(s => s.query.type.option)).not.toContain('2279')
})
