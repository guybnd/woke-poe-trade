// Guy's pick (2026-12-16): a rare's mods sit under Prefixes and Suffixes, each
// heading with its count ("Prefixes 2/3"). A side with room has a "1 empty"
// chip at the right end of its heading; clicking it adds that side's
// open-affix row, ticked, and clicking again takes it off. The old row at the
// bottom of the list is gone. The row's count is its min box, in its text and
// in the search. Checked in PoE 1 and PoE 2, in Tooltip lines (the look in
// Guy's screenshot) and in Rows.
import type { Locator, Page } from '@playwright/test'
import { test, expect } from './harness'

// Tooltip lines (the fake game starts in Rows).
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

const head = (page: Page, side: 'prefix' | 'suffix') => page.locator(`#price-window [data-side-head="${side}"]`)

// The chip sits at the right end of its heading, its words unclipped.
async function expectChipAtEnd (heading: Locator) {
  const chip = heading.locator('[data-empty-chip]')
  const h = (await heading.boundingBox())!
  const c = (await chip.boundingBox())!
  expect(h.x + h.width - (c.x + c.width), 'chip at the right end').toBeLessThan(12)
  const clipped = await chip.evaluate(el => el.scrollWidth > el.clientWidth + 1)
  expect(clipped, 'chip words fit').toBe(false)
}

// The side heading a mod line sits under (null: above every heading).
async function sideOfLine (page: Page, words: RegExp): Promise<string | null> {
  return page.locator('#price-window form[data-tour="mods"]').evaluate((form, src) => {
    const re = new RegExp(src)
    let side: string | null = null
    for (const el of form.querySelectorAll('[data-side-head], [data-stat-row]')) {
      const s = (el as HTMLElement).dataset.sideHead
      if (s) side = s
      else if (re.test((el as HTMLElement).innerText)) return side
    }
    return 'not found'
  }, words.source)
}

test('PoE 1, Tooltip lines: mods under Prefixes and Suffixes; the "1 empty" chip adds the open prefix row', async ({ overlay, fakeApp }) => {
  await overlay.boot({ patch: lines })
  await overlay.copyItem('items/rare-ring.txt')
  const page = overlay.page
  // rare-ring.txt: 2 prefixes (Life, Physical Attack damage), 3 suffixes.
  await expect(head(page, 'prefix')).toContainText('Prefixes')
  await expect(head(page, 'prefix')).toContainText('2/3')
  await expect(head(page, 'suffix')).toContainText('3/3')
  await expect(head(page, 'suffix').locator('[data-empty-chip]')).toHaveCount(0)
  expect(await sideOfLine(page, /maximum Life/)).toBe('prefix')
  expect(await sideOfLine(page, /Resistance/)).toBe('suffix')
  // No open-affix row until the chip adds it.
  await expect(page.locator('#price-window').getByText(/Empty or Crafted/)).toHaveCount(0)
  const chip = head(page, 'prefix').locator('[data-empty-chip]')
  await expect(chip).toHaveText('+ 1 empty')
  await expectChipAtEnd(head(page, 'prefix'))
  await overlay.snap('poe1 sides before')

  await chip.click()
  await expect(chip).toHaveText('✓ 1 empty')
  const row = page.locator('#price-window .w-poe-row', { hasText: '1 Empty or Crafted Prefix' })
  await expect(row).toHaveCount(1)
  expect(await sideOfLine(page, /Empty or Crafted Prefix/)).toBe('prefix')
  await overlay.snap('poe1 sides, prefix row added')

  await row.locator('input.w-roll-input').first().fill('2')
  await expect(row).toContainText('2 Empty or Crafted Prefixes')

  const searches = () => fakeApp.requests.filter(r => r.url.includes('/api/trade/search'))
  await page.locator('#price-window .btn.w-pc-primary').dispatchEvent('click')
  await expect.poll(() => searches().length).toBeGreaterThan(0)
  const stats = JSON.parse(searches().at(-1)!.body).query.stats as Array<{ type: string, filters: Array<{ id: string, value: { min?: number } }> }>
  const either = stats.find(g => g.type === 'count' && g.filters.some(f => f.id === 'pseudo.pseudo_number_of_empty_prefix_mods'))
  expect(either?.filters.find(f => f.id === 'pseudo.pseudo_number_of_empty_prefix_mods')?.value.min).toBe(2)

  // Again: the row goes.
  await chip.click()
  await expect(chip).toHaveText('+ 1 empty')
  await expect(page.locator('#price-window').getByText(/Empty or Crafted/)).toHaveCount(0)
})

test('PoE 2, Tooltip lines: "2 empty" on Suffixes adds "1 Empty Suffix"; its count is the min box', async ({ overlay }) => {
  const searches = await fakeTrade2(overlay.page)
  await overlay.boot({ game: 'poe2', patch: lines })
  await overlay.copyItem('poe2/RareItem.txt')
  const page = overlay.page
  // RareItem.txt: 3 prefixes, 1 suffix.
  await expect(head(page, 'prefix')).toContainText('3/3')
  await expect(head(page, 'prefix').locator('[data-empty-chip]')).toHaveCount(0)
  await expect(head(page, 'suffix')).toContainText('1/3')
  const chip = head(page, 'suffix').locator('[data-empty-chip]')
  await expect(chip).toHaveText('+ 2 empty')
  await expectChipAtEnd(head(page, 'suffix'))
  expect(await sideOfLine(page, /Lightning Damage/i)).toBe('prefix')
  await overlay.snap('poe2 sides before')

  await chip.click()
  const row = page.locator('#price-window .w-poe-row', { hasText: 'Empty Suffix' })
  await expect(row).toContainText('1 Empty Suffix')
  // PoE 2 has no bench crafts, and each side is its own row: no side chips.
  await expect(row).not.toContainText('Crafted')
  await expect(row.locator('button', { hasText: /^(Any|Prefix|Suffix)$/ })).toHaveCount(0)
  await row.locator('input.w-roll-input').first().fill('2')
  await expect(row).toContainText('2 Empty Suffixes')
  await overlay.snap('poe2 sides, suffix row added')

  await page.locator('#price-window').getByRole('button', { name: 'Search', exact: true }).dispatchEvent('click')
  await expect.poll(() => searches().length).toBeGreaterThan(0)
  const filters = searches().at(-1).query.stats.flatMap((g: { filters: unknown[] }) => g.filters)
  expect(filters.find((f: { id: string }) => f.id === 'pseudo.pseudo_number_of_empty_suffix_mods')?.value.min).toBe(2)
  expect(filters.some((f: { id: string }) => f.id === 'pseudo.pseudo_number_of_empty_affix_mods')).toBe(false)
})

test('Rows look, PoE 2: the same headings and chip', async ({ overlay }) => {
  await fakeTrade2(overlay.page)
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem('poe2/RareItem.txt')
  const page = overlay.page
  await expect(head(page, 'suffix')).toContainText('Suffixes')
  await head(page, 'suffix').locator('[data-empty-chip]').click()
  await expect(page.locator('#price-window').getByText('1 Empty Suffix').first()).toBeVisible()
  expect(await sideOfLine(page, /Empty Suffix/)).toBe('suffix')
  await overlay.snap('poe2 rows look sides')
})

test('Rows look, PoE 1: the same headings and chip', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/rare-ring.txt')
  const page = overlay.page
  await expect(head(page, 'prefix')).toContainText('2/3')
  await head(page, 'prefix').locator('[data-empty-chip]').click()
  await expect(page.locator('#price-window').getByText('1 Empty or Crafted Prefix').first()).toBeVisible()
  await overlay.snap('poe1 rows look sides')
})
