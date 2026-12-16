// Guy (2026-12-16): the open-affix row ("1 Empty or Crafted Modifier") drew
// its Any / Prefix / Suffix chips cut off at the bottom of the row, and its
// count couldn't be changed. Now the row has a min box: the count follows it,
// in the row's text and in the search. Checked in PoE 1 and PoE 2, in the
// default Tooltip lines look, where the row is drawn as a picked PoE row.
import type { Locator, Page } from '@playwright/test'
import { test, expect } from './harness'

// Tooltip lines, the look in Guy's screenshot (the fake game starts in Rows).
const lines = (config: any) => {
  config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check').wokeWindowStyle = 'poe'
}

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }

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

// Every chip sits inside its row's frame, and its words inside the chip.
async function expectChipsInside (row: Locator) {
  const box = (await row.boundingBox())!
  const chips = row.locator('button', { hasText: /^(Any|Prefix|Suffix)$/ })
  await expect(chips).toHaveCount(3)
  for (const chip of await chips.all()) {
    const c = (await chip.boundingBox())!
    expect(c.y + c.height, `${await chip.innerText()} chip inside the row`).toBeLessThanOrEqual(box.y + box.height - 1)
    const clipped = await chip.evaluate(el => el.scrollHeight > el.clientHeight + 1 || el.scrollWidth > el.clientWidth + 1)
    expect(clipped, `${await chip.innerText()} chip's words fit`).toBe(false)
  }
}

async function pickEmptyRow (page: Page, words: RegExp) {
  const win = page.locator('#price-window')
  await win.locator('.w-poe-line', { hasText: words }).click()
  const row = win.locator('.w-poe-row', { hasText: words })
  await expect(row).toHaveCount(1)
  return row
}

test('PoE 1: the open-affix row fits its chips, and its count is the min box', async ({ overlay, fakeApp }) => {
  await overlay.boot({ patch: lines })
  await overlay.copyItem('items/rare-ring.txt')
  const row = await pickEmptyRow(overlay.page, /Empty or Crafted Modifier/)
  await expect(row).toContainText('1 Empty or Crafted Modifier')
  await expectChipsInside(row)
  await overlay.snap('poe1 open-affix row')

  await row.locator('input.w-roll-input').first().fill('2')
  await expect(row).toContainText('2 Empty or Crafted Modifiers')
  await overlay.snap('poe1 open-affix row, count 2')

  const searches = () => fakeApp.requests.filter(r => r.url.includes('/api/trade/search'))
  await overlay.page.locator('#price-window .btn.w-pc-primary').dispatchEvent('click')
  await expect.poll(() => searches().length).toBeGreaterThan(0)
  const stats = JSON.parse(searches().at(-1)!.body).query.stats as Array<{ type: string, filters: Array<{ id: string, value: { min?: number } }> }>
  const either = stats.find(g => g.type === 'count' && g.filters.some(f => f.id === 'pseudo.pseudo_number_of_empty_prefix_mods'))
  expect(either?.filters.find(f => f.id === 'pseudo.pseudo_number_of_empty_prefix_mods')?.value.min).toBe(2)
})

test('PoE 2: the open-affix row fits its chips, says nothing of crafts, and its count is the min box', async ({ overlay }) => {
  const searches = await fakeTrade2(overlay.page)
  await overlay.boot({ game: 'poe2', patch: lines })
  await overlay.copyItem('poe2/RareItem.txt')
  const row = await pickEmptyRow(overlay.page, /Empty Modifier/)
  // PoE 2 has no bench crafts.
  await expect(row).toContainText('1 Empty Modifier')
  await expect(row).not.toContainText('Crafted')
  await expectChipsInside(row)
  await overlay.snap('poe2 open-affix row')

  await row.locator('input.w-roll-input').first().fill('2')
  await expect(row).toContainText('2 Empty Modifiers')
  await overlay.snap('poe2 open-affix row, count 2')

  await overlay.page.locator('#price-window').getByRole('button', { name: 'Search', exact: true }).dispatchEvent('click')
  await expect.poll(() => searches().length).toBeGreaterThan(0)
  const filters = searches().at(-1).query.stats.flatMap((g: { filters: unknown[] }) => g.filters)
  expect(filters.find((f: { id: string }) => f.id === 'pseudo.pseudo_number_of_empty_suffix_mods')?.value.min).toBe(2)
})
