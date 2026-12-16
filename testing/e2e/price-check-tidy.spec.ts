// Guy's picks (2026-12-16): a shorter mod list in Tooltip lines, so the listings
// get the room. The item's numbers are only the header (a picked one gets a min
// box in it), sockets, runes and a granted skill are chips beside it, a picked
// row is one line whose slider and Any / Near / Top open on hover, only the
// Prefixes / Suffixes headings are left, and the Pre ≤ / Suf ≤ boxes are gone.
// Checked in PoE 1 and PoE 2.
import type { Page } from '@playwright/test'
import { test, expect } from './harness'

const lines = (config: any) => {
  config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check').wokeWindowStyle = 'poe'
}

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }

async function fakeTrade (page: Page, api: 'trade' | 'trade2'): Promise<() => any[]> {
  const searches: any[] = []
  page.on('request', (req) => {
    if (req.url().includes(`/api/${api}/search/`)) searches.push(req.postDataJSON())
  })
  if (api === 'trade2') {
    await page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  }
  await page.route(`**/api/${api}/search/**`, (route) => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({ id: 'q', total: 0, result: [] })
  }))
  return () => searches
}

async function search (page: Page) {
  const button = page.locator('#price-window').getByRole('button', { name: 'Search', exact: true })
  await button.click()
}

test('PoE 2 rare armour: sockets and rune as chips, no sections, rows one line', async ({ overlay }) => {
  const searches = await fakeTrade(overlay.page, 'trade2')
  await overlay.boot({ game: 'poe2', patch: lines })
  await overlay.copyItem('poe2/ArmourHighValueRareItem.txt')
  const win = overlay.page.locator('#price-window')
  const top = win.locator('[data-pc-top]')
  await expect(top.locator('[data-stat-header] [data-cell="armour"]')).toBeVisible()

  // Sockets and the rune: chips beside the numbers, not rows under headings.
  const sockets = top.locator('[data-chip="item.rune_sockets"]')
  await expect(sockets).toHaveText('3 sockets')
  const rune = top.locator('[data-item-chip]', { hasText: '54%' })
  await expect(rune).toBeVisible()
  await expect(rune).toHaveAttribute('aria-pressed', 'false')
  // One line: the chips sit on the armour number's line, the rune's words in full.
  const armour = (await top.locator('[data-cell="armour"]').boundingBox())!
  const r = (await rune.boundingBox())!
  expect(Math.abs((r.y + r.height / 2) - (armour.y + armour.height / 2))).toBeLessThan(8)
  await expect(rune).toHaveText('Rune54% inc Armour, Evasion, ES')
  expect(await rune.evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBe(true)
  await expect(win.locator('[data-fold]')).toHaveCount(0)
  await expect(win.locator('form > [data-stat-row]', { hasText: 'Augmentable' })).toHaveCount(0)
  await expect(win.locator('[data-side-head="prefix"]')).toBeVisible()
  await expect(win.locator('[data-affix-cap]')).toHaveCount(0)

  // A picked mod row is one line; its slider opens on hover.
  await overlay.page.mouse.move(0, 0)
  const row = win.locator('form > .w-poe-row', { has: overlay.page.locator('.w-poe-more') }).first()
  await expect(row).toBeVisible()
  const more = row.locator('.w-poe-more')
  await expect(more).toBeHidden()
  expect((await row.boundingBox())!.height).toBeLessThan(44)
  await overlay.snap('poe2 tidy list')
  await row.hover()
  await expect(more).toBeVisible()
  await expect(more.locator('.w-rollpick')).toBeVisible()
  await overlay.snap('poe2 tidy row hover')

  // A chip searches it, lit when on; its row opens over the list on hover.
  await sockets.click()
  await expect(sockets).toHaveAttribute('aria-pressed', 'true')
  await top.hover()
  await expect(win.locator('[data-pick-panel] [data-pc-mod]', { hasText: 'Sockets' })).toBeVisible()
  await overlay.snap('poe2 tidy chip picked')
  await search(overlay.page)
  await expect.poll(() => JSON.stringify(searches().at(-1) ?? '')).toContain('rune_sockets')
  expect(overlay.errors).toEqual([])
})

test('PoE 1 rare armour: a picked number is one line in the header, its row on hover', async ({ overlay }) => {
  const searches = await fakeTrade(overlay.page, 'trade')
  await overlay.boot({ patch: lines })
  await overlay.copyItem('items/rare-body-armour-es.txt')
  const win = overlay.page.locator('#price-window')
  const es = win.locator('[data-stat-header] [data-cell="es"]')
  await expect(es).toBeVisible()
  if (!/sel/.test(await es.getAttribute('class') ?? '')) await es.click()
  await expect(es).toHaveClass(/sel/)

  // One line: the number, its low, bar and high. No Item section, no row in the list.
  expect((await es.boundingBox())!.height).toBeLessThan(36)
  await expect(win.locator('[data-fold]')).toHaveCount(0)
  await expect(win.locator('form > [data-pc-mod]', { hasText: 'Energy Shield:' })).toHaveCount(0)
  await expect(win.locator('[data-affix-cap]')).toHaveCount(0)
  await overlay.page.mouse.move(0, 0)
  const panelRow = win.locator('[data-pick-panel] [data-pc-mod]', { hasText: 'Energy Shield' })
  await expect(panelRow).toBeHidden()
  await overlay.snap('poe1 tidy header')

  // Hover: its row with the slider and Any / Near / Top.
  await es.hover()
  await expect(panelRow).toBeVisible()
  await expect(panelRow.locator('.w-rollpick')).toBeVisible()
  await overlay.snap('poe1 tidy header hover')

  // Its min box, in the row on hover, sets the search's min.
  const min = panelRow.locator('input').first()
  await min.fill('777')
  await min.press('Tab')
  await search(overlay.page)
  await expect.poll(() => JSON.stringify(searches().at(-1) ?? '')).toContain('777')
  expect(overlay.errors).toEqual([])
})

// Hovering a row opens its slider, so its tier ladder opens from the tier only (Guy, 2026-12-17).
for (const c of [{ game: 'poe1', item: 'items/rare-body-armour-tiers.txt', text: /maximum Life/i }, { game: 'poe2', item: 'poe2/ArmourHighValueRareItem.txt', text: /Strength/i }] as const) {
  test(`${c.game}: a row's tier ladder opens from its tier, not its text`, async ({ overlay }) => {
    await overlay.boot(c.game === 'poe2' ? { game: 'poe2', patch: lines } : { patch: lines })
    await overlay.copyItem(c.item)
    const win = overlay.page.locator('#price-window')
    const row = win.locator('form > :is(.w-poe-row, .w-poe-line)', { hasText: c.text }).first()
    await expect(row).toBeVisible()
    const tip = overlay.page.getByRole('tooltip')
    await row.locator(':is(.w-poe-row-text, .w-poe-line-text)').first().hover()
    await overlay.page.waitForTimeout(700)
    await expect(tip.locator('[data-mod-ladder]')).toHaveCount(0)
    await row.locator('.w-poe-tier').first().hover()
    await expect(tip.locator('[data-mod-ladder]')).toContainText('T1')
  })
}
