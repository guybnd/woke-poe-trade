// PoE 2's Mageblood lookup (filters/poe2/MagebloodLookup.vue, Guy's picks
// 21 Dec 2026): opens folded to one line of the belt's legacies; open, a 5 by
// 3 grid of flask art whose last tile holds the extra copies and the "any
// legacy" switch. A real belt: the Topaz x2 + Bismuth x2 listing.
import type { Page } from '@playwright/test'
import { test, expect, pressButton } from './harness'
import type { Overlay } from './harness'

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
const ID = 'explicit.stat_264262054'

async function fakeTrade2 (page: Page): Promise<() => any[]> {
  const searches: any[] = []
  page.on('request', (req) => {
    if (req.url().includes('/api/trade2/search/')) searches.push(req.postDataJSON())
  })
  await page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  await page.route('**/api/trade2/search/**', (route) => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({ id: 'q', total: 0, result: [] })
  }))
  return () => searches
}

// Searches again when the lookup changed (a first search may run on its own).
async function search (panel: ReturnType<Overlay['widget']>) {
  const btn = panel.getByRole('button', { name: 'Search', exact: true })
  if (await btn.isVisible()) await pressButton(btn)
}

// The last search's count groups, as "min/max legacy-filters".
const groups = (s: any) => (s?.query.stats ?? []).filter((g: any) => g.type === 'count')
  .map((g: any) => `${g.value.min ?? ''}/${g.value.max ?? ''} ${g.filters.filter((f: any) => f.id.startsWith(ID)).length}`)

test('Mageblood: opens folded with the belt\'s legacies; the grid ticks and its last tile switches to any legacy', async ({ overlay }) => {
  const searches = await fakeTrade2(overlay.page)
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem('poe2/UniqueMagebloodDuplicates.txt')
  const panel = overlay.widget('price-check')
  const box = panel.locator('[data-mageblood-lookup]')
  // Folded: one line of the picks and the extra copies, no grid.
  await expect(box.locator('[data-mb-summary]')).toContainText('Bismuth')
  await expect(box.locator('[data-mb-summary]')).toContainText('Topaz')
  await expect(box.locator('[data-mb-summary]')).toContainText('+2 extra')
  await expect(box.locator('[data-legacy]')).toHaveCount(0)
  await overlay.snap('poe2 mageblood folded')

  await box.locator('[data-mb-fold]').click()
  await expect(box.locator('[data-legacy]')).toHaveCount(14)
  await expect(box.locator('[data-legacy][aria-checked="true"]')).toHaveCount(2)
  await expect(box.locator('[data-mb-line]')).toHaveText('Bismuth, Topaz + 2 extra copies of them')
  // Every flask's art loaded.
  await expect.poll(() => box.locator('[data-legacy] img').evaluateAll(imgs => imgs.filter(i => (i as HTMLImageElement).naturalWidth > 0).length)).toBe(14)
  await overlay.snap('poe2 mageblood grid')

  await search(panel)
  await expect.poll(() => groups(searches().at(-1))).toEqual(['2/ 6'])

  // Gold ticked: 3 picks leave room for 1 extra copy.
  await box.locator('[data-legacy="5"]').click()
  await expect(box.locator('[data-mb-line]')).toHaveText('Bismuth, Gold, Topaz + 1 extra copy of them')
  // The last tile's words switch to copies of any legacy.
  await box.locator('[data-mb-any]').click()
  await expect(box.locator('[data-mb-any]')).toContainText('any legacy')
  await expect(box.locator('[data-mb-line]')).toHaveText('Bismuth, Gold, Topaz + 1 extra copy of any legacy')
  await search(panel)
  await expect.poll(() => groups(searches().at(-1))).toEqual(['/3 14'])

  // Folding again keeps the picks on the line.
  await box.locator('[data-mb-fold]').click()
  await expect(box.locator('[data-mb-summary]')).toContainText('Gold')
  await expect(box.locator('[data-mb-summary]')).toContainText('+1 any')
})
