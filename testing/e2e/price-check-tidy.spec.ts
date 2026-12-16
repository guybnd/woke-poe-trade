// Guy's picks (2026-12-16/17): a shorter mod list in Tooltip lines, so the listings
// get the room. The item's numbers sit on one header line, sockets, runes and a
// granted skill are chips beside them, a picked number or chip is a one-line row,
// every picked row's slider and Any / Near / Top open on hover, only the
// Prefixes / Suffixes headings are left, and the Pre ≤ / Suf ≤ boxes are gone.
// Checked in PoE 1 and PoE 2.
import type { Locator, Page } from '@playwright/test'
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
  // The chips' words in full: on the number's line when they fit, else under it, never squeezed.
  await expect(rune).toHaveText('Rune54% inc Armour, Evasion, ES')
  expect(await rune.evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBe(true)
  expect(await sockets.evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBe(true)
  await expect(win.locator('[data-fold]')).toHaveCount(0)
  // A third socket is one past the base, so it starts picked: lit, and a one-line row in the list.
  await expect(sockets).toHaveAttribute('aria-pressed', 'true')
  const socketRow = win.locator('form > .w-poe-row', { hasText: 'Augmentable Sockets' })
  await expect(socketRow).toBeVisible()
  expect((await socketRow.boundingBox())!.height).toBeLessThan(44)
  await expect(win.locator('[data-side-head="prefix"]')).toBeVisible()
  await expect(win.locator('[data-affix-cap]')).toHaveCount(0)

  // A picked mod row is one line; its slider opens on hover.
  await overlay.page.mouse.move(0, 0)
  const row = win.locator('form > .w-poe-row:not(.w-poe-off)', { has: overlay.page.locator('.w-poe-swap') }).first()
  await expect(row).toBeVisible()
  const more = row.locator('.w-poe-swap')
  await expect(more).toBeHidden()
  expect((await row.boundingBox())!.height).toBeLessThan(44)
  await overlay.snap('poe2 tidy list')
  await row.hover()
  await expect(more).toBeVisible()
  await expect(more.locator('.w-rollpick')).toBeVisible()
  await overlay.snap('poe2 tidy row hover')
  await expectInLine(row)
  // Its first words still untick it.
  const picked = win.locator('form > .w-poe-row:not(.w-poe-off)')
  const n = await picked.count()
  await row.locator('[data-swap-name]').click()
  await expect(picked).toHaveCount(n - 1)

  // An unpicked row isn't searched: no slider on hover.
  const off = win.locator('form > .w-poe-row.w-poe-off', { has: overlay.page.locator('.w-poe-swap') }).first()
  if (await off.count()) {
    await off.hover()
    await expect(off.locator('.w-poe-swap')).toBeHidden()
  }

  // A click unpicks it (no row), again picks it (its row comes back).
  await sockets.click()
  await expect(sockets).toHaveAttribute('aria-pressed', 'false')
  await expect(socketRow).toHaveCount(0)
  await sockets.click()
  await expect(sockets).toHaveAttribute('aria-pressed', 'true')
  await expect(socketRow).toBeVisible()
  await overlay.snap('poe2 tidy chip picked')
  await search(overlay.page)
  await expect.poll(() => JSON.stringify(searches().at(-1) ?? '')).toContain('rune_sockets')
  expect(overlay.errors).toEqual([])
})

test('PoE 1 rare armour: a picked number is lit in the header and a one-line row in the list', async ({ overlay }) => {
  const searches = await fakeTrade(overlay.page, 'trade')
  await overlay.boot({ patch: lines })
  await overlay.copyItem('items/rare-body-armour-es.txt')
  const win = overlay.page.locator('#price-window')
  const es = win.locator('[data-stat-header] [data-cell="es"]')
  await expect(es).toBeVisible()
  if (!/sel/.test(await es.getAttribute('class') ?? '')) await es.click()
  await expect(es).toHaveClass(/sel/)

  // One line: the number, its low, bar and high. No Item section; its row is one line in the list.
  expect((await es.boundingBox())!.height).toBeLessThan(36)
  await expect(win.locator('[data-fold]')).toHaveCount(0)
  await expect(win.locator('[data-affix-cap]')).toHaveCount(0)
  await overlay.page.mouse.move(0, 0)
  const row = win.locator('form > [data-pc-mod]', { hasText: 'Energy Shield:' })
  await expect(row).toBeVisible()
  expect((await row.boundingBox())!.height).toBeLessThan(44)
  await overlay.snap('poe1 tidy header')

  // Hover: its slider and Any / Near / Top, like any picked row.
  await row.hover()
  await expect(row.locator('.w-rollpick')).toBeVisible()
  await overlay.snap('poe1 tidy header hover')
  await expectInLine(row)

  // Unpicking the number takes its row away.
  await es.click()
  await expect(row).toHaveCount(0)
  await es.click()
  await expect(row).toBeVisible()

  // Its min box sets the search's min.
  const min = row.locator('input').first()
  await min.fill('777')
  await min.press('Tab')
  await search(overlay.page)
  await expect.poll(() => JSON.stringify(searches().at(-1) ?? '')).toContain('777')
  expect(overlay.errors).toEqual([])
})

// Hovering a row opens its slider, so its tier ladder opens from the tier only (Guy, 2026-12-17).
for (const c of [{ game: 'poe1', item: 'items/rare-body-armour-tiers.txt', text: /maximum Life/i }, { game: 'poe2', item: 'poe2/ArmourHighValueRareItem.txt', text: /Strength/i }] as const) {
  test(`${c.game}: a row's tier ladder opens from its tier, not its text`, async ({ overlay }) => {
    await fakeTrade(overlay.page, c.game === 'poe2' ? 'trade2' : 'trade')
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

// Guy's pick A (2026-12-17): the slider takes the text's place on the row's own line, after
// its first words, so it covers nothing below and the next row can be hovered straight away.
async function expectInLine (row: Locator) {
  const more = row.locator('.w-poe-swap')
  // Nothing moves on hover: the row keeps the height and place it had before.
  await row.page().mouse.move(0, 0)
  const before = (await row.boundingBox())!
  await row.hover()
  await expect(more).toBeVisible()
  const r = (await row.boundingBox())!
  expect(Math.abs(r.y - before.y)).toBeLessThan(1)
  expect(Math.abs(r.height - before.height)).toBeLessThan(1)
  const m = (await more.boundingBox())!
  expect(m.y).toBeGreaterThanOrEqual(r.y - 1)
  expect(m.y + m.height).toBeLessThanOrEqual(r.y + r.height + 1)
  const name = more.locator('.w-poe-swap-name')
  await expect(name).toBeVisible()
  expect(await name.evaluate(el => el.textContent!.trim().length)).toBeGreaterThan(3)
  // The pointer moves just below the row: it lands on what's there, not on the slider.
  const below = await row.page().evaluate(({ x, y }) => {
    const el = document.elementFromPoint(x, y)
    return el ? !el.closest('.w-poe-swap') : true
  }, { x: m.x + m.width / 2, y: r.y + r.height + 4 })
  expect(below).toBe(true)
}

