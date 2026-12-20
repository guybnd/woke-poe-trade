// Boss runs: jewels at their unidentified trade price once you click Search
// trade, estimated chances marked as estimates, and a drop poe.ninja doesn't
// list filled in from trade.
import fs from 'fs'
import { fileURLToPath } from 'url'
import { test, expect } from './harness'

const DENSE = fileURLToPath(new URL('../fixtures/http/poe.ninja/poe1/api/economy/current/dense/overviews.json', import.meta.url))
const FLAT = [0, 0, 0, 0, 0, 0, 0]
const JEWELS = JSON.stringify({
  type: 'UniqueJewel',
  lines: [
    { name: 'Sublime Vision', variant: 'Prismatic Jewel', chaos: 393, graph: FLAT },
    { name: "Watcher's Eye", variant: 'Prismatic Jewel', chaos: 42, graph: FLAT }
  ]
})
// Priced by poe.ninja, so the lookups reach the key without a long wait.
const OTHERS = JSON.stringify({
  type: 'UniqueWeapon',
  lines: [{ name: 'Voidforge', variant: 'Infernal Sword', chaos: 5000, graph: FLAT }]
})
const ORB = JSON.stringify({ type: 'Currency', lines: [{ name: 'Orb of Dominance', chaos: 1500, graph: FLAT }] })
const SLOW = { timeout: 20_000 }

test('Boss runs: unidentified jewel prices and estimated chances', async ({ overlay }) => {
  const recorded = fs.readFileSync(DENSE, 'utf8')
  await overlay.page.route('**/dense/overviews*', (route) => route.fulfill({
    contentType: 'application/json',
    body: recorded.replace(/\[\s*\{"type":"/, () => `[${JEWELS},${OTHERS},${ORB},{"type":"`)
  }))

  const searches: Array<{ query: { name?: string, type: string, status: { option: string }, filters: unknown } }> = []
  await overlay.page.route('**/api/trade/search/**', async (route) => {
    const body = route.request().postDataJSON()
    searches.push(body)
    const known = body.query.name === 'Sublime Vision' || body.query.type === 'Decaying Reliquary Key'
    await route.fulfill({
      contentType: 'application/json',
      headers: { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' },
      body: JSON.stringify({ id: known ? `q-${searches.length}` : 'none', total: known ? 12 : 0, result: known ? [1, 2, 3].map(n => `r${searches.length}-${n}`) : [] })
    })
  })
  await overlay.page.route('**/api/trade/fetch/**', (route) => route.fulfill({
    contentType: 'application/json',
    headers: { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' },
    body: JSON.stringify({
      result: route.request().url().split('/fetch/')[1].split('?')[0].split(',').map(id => ({
        id,
        item: { ilvl: 86, properties: [] },
        listing: {
          indexed: '2026-11-05T00:00:00Z',
          price: { amount: 80, currency: 'divine' },
          account: { name: 'seller', lastCharacterName: 'seller_char', online: { league: 'Allflame' } }
        }
      }))
    })
  }))

  await overlay.boot({
    overlayActive: true,
    widgets: [{ wmType: 'woke-boss-runs' }],
    patch: c => {
      const w = c.widgets.find((w: { wmType: string }) => w.wmType === 'woke-boss-runs')
      w.wmFlags = ['invisible-on-blur']
      w.wmWants = 'show'
      w.anchor = { pos: 'cc', x: 50, y: 50 }
      w.selected = 'uber-uber-elder'
      w.tier = 'all'
      w.sort = 'hour'
      w.runSeconds = {}
      w.rates = {}
      w.extraDrops = {}
      w.kills = {}
      w.ownEntry = false
    }
  })

  const panel = overlay.widget('woke-boss-runs')
  const row = panel.locator('.w-row').filter({ hasText: 'Sublime Vision' }).first()
  await expect(row).toBeVisible(SLOW)
  await expect(row).toContainText('~1.50%', SLOW)
  // The notes under the table are one chip row, each sentence in its tip (pick b1).
  await expect(panel.locator('[data-note="estimate"]')).toHaveAttribute('title', /is an estimated chance/)
  await expect(row.locator('[data-rate-source="estimate"]').first()).toBeVisible()

  // Nothing searches trade until you ask: poe.ninja's one price would mislead,
  // so the jewel "varies", the list says what it leaves out and offers a check.
  await expect(row.getByText('varies', { exact: true })).toBeVisible(SLOW)
  await expect(panel.getByTestId('boss-varies-drops')).toHaveAttribute('title', /Sublime Vision/)
  await expect(panel.getByTestId('boss-varies-drops')).toContainText('Check')
  expect(searches).toEqual([])
  // Search trade looks up the opened boss's jewels, unidentified at instant buyout.
  await panel.getByText('Search trade').click()
  await expect(row.getByText('unid', { exact: true })).toBeVisible(SLOW)
  const vision = searches.find(s => s.query.name === 'Sublime Vision')!.query
  expect(vision.status.option).toBe('securable')
  expect(vision.filters).toEqual({ misc_filters: { filters: { identified: { option: 'false' } } } })
  // The key poe.ninja doesn't list is filled in from trade, by type.
  await expect(panel.locator('.w-row').filter({ hasText: 'Decaying Reliquary Key' }).first()).toContainText('trade', SLOW)
  expect(searches.find(s => s.query.type === 'Decaying Reliquary Key')!.query.filters).toEqual({})
  await overlay.snap('uber uber elder with unidentified prices and estimates')

  // The price strip names what the price is built from and lets you go back.
  await row.getByText('unid', { exact: true }).click()
  await expect(panel).toContainText('12 unidentified instant buyouts')
  await expect(panel.getByRole('button', { name: 'poe.ninja' })).toBeVisible()
  await overlay.snap('price strip for an unidentified jewel')

  // Each drop is the shared profit line: ⊘ leaves it out (struck, in place)
  // and back; a click on the price sets yours (gold, a pin), ⋯ puts it back.
  const voidforge = panel.locator('[data-boss-drop]').filter({ hasText: 'Voidforge' }).first()
  await voidforge.hover()
  await voidforge.locator('[data-line-out]').click()
  await expect(voidforge).toContainText('left out')
  await overlay.snap('boss drop left out')
  await voidforge.hover()
  await voidforge.locator('[data-line-out]').click()
  await expect(voidforge).not.toContainText('left out')
  await voidforge.locator('[data-boss-price]').click()
  const box = voidforge.getByRole('spinbutton')
  await box.fill('7000')
  await box.press('Enter')
  await expect(voidforge.locator('[data-boss-price] .fa-thumbtack')).toBeVisible()
  await voidforge.hover()
  await voidforge.locator('[data-line-more]').click()
  await overlay.page.getByRole('menuitem', { name: "Back to poe.ninja's price" }).click()
  await expect(voidforge.locator('[data-boss-price] .fa-thumbtack')).toHaveCount(0)
  // poe.ninja's 5000c again (in divines or chaos, whichever shows).
  await expect(voidforge.locator('[data-boss-price]')).not.toContainText('7')

  // Rates tab: estimates are labelled, with the source named.
  await panel.getByText('Rates & sources').click()
  await expect(panel).toContainText('use estimated chances, not measured kills')
  await expect(panel.getByText('estimate', { exact: true }).first()).toBeVisible()
  await overlay.snap('rates tab with estimates')
})
