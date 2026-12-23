// Guy's picks (2026-12-16/17): a shorter mod list, so the listings
// get the room. The item's numbers sit on one header line, sockets, runes and a
// granted skill are chips beside them, a picked number or chip is a one-line row,
// every picked row's slider and Any / Near / Top open on hover, only the
// Prefixes / Suffixes headings are left, and the Pre ≤ / Suf ≤ boxes are gone.
// Checked in PoE 1 and PoE 2.
import type { Page } from '@playwright/test'
import { test, expect, fixtureText, pressButton } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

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
  await pressButton(button)
}

test('PoE 2 rare armour: sockets in their box, rune as a chip, no sections, rows one line', async ({ overlay }) => {
  const searches = await fakeTrade(overlay.page, 'trade2')
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem('poe2/ArmourHighValueRareItem.txt')
  const win = overlay.page.locator('#price-window')
  const top = win.locator('[data-pc-top]')
  await expect(top.locator('[data-stat-header] [data-cell="armour"]')).toBeVisible()

  // The rune: a chip beside the numbers. Sockets: their own box beside iLvl (Guy's pick A, 22 Dec).
  const sockets = win.locator('[data-socket-box]')
  await expect(sockets.locator('input')).toHaveValue('3')
  await expect(top.locator('[data-chip="item.rune_sockets"]')).toHaveCount(0)
  const rune = top.locator('[data-item-chip]', { hasText: '54%' })
  await expect(rune).toBeVisible()
  await expect(rune).toHaveAttribute('aria-pressed', 'false')
  // Its art and number; the words are on hover (Guy's pick B, 23 Dec).
  await expect(rune).toHaveText('54%')
  await expect(rune).toHaveAttribute('aria-label', '54% increased Armour, Evasion and Energy Shield')
  expect(await rune.evaluate(el => el.scrollWidth <= el.clientWidth + 1)).toBe(true)
  // A third socket is one past the base, so it starts picked: the box lit, and no row in the list.
  const socketsOn = sockets.locator('.w-poe-nlab')
  await expect(socketsOn).toHaveAttribute('aria-pressed', 'true')
  const socketRow = win.locator('form > .w-poe-row', { hasText: 'Augmentable Sockets' })
  await expect(socketRow).toHaveCount(0)
  await expect(win.locator('[data-side-head="prefix"]')).toBeVisible()
  await expect(win.locator('[data-affix-cap]')).toHaveCount(0)

  // A picked mod row shows its slider and Any / Near / Top on its second line, always, and
  // the next row sits below it: a hover changes nothing (Guy, 2026-12-17).
  await overlay.page.mouse.move(0, 0)
  const row = win.locator('form > .w-poe-row', { has: overlay.page.locator('.w-poe-more') }).first()
  await expect(row).toBeVisible()
  const more = row.locator('.w-poe-more')
  await expect(more).toBeVisible()
  await expect(more.locator('.w-rollpick')).toBeVisible()
  const box = (await row.boundingBox())!
  const m = (await more.boundingBox())!
  expect(m.y + m.height).toBeLessThanOrEqual(box.y + box.height + 1)
  await overlay.snap('poe2 tidy list')
  await row.hover()
  const after = (await row.boundingBox())!
  expect(after.height).toBe(box.height)

  // A click on its label unpicks it, again picks it; never a row.
  await socketsOn.click()
  await expect(socketsOn).toHaveAttribute('aria-pressed', 'false')
  await socketsOn.click()
  await expect(socketsOn).toHaveAttribute('aria-pressed', 'true')
  await expect(socketRow).toHaveCount(0)
  await overlay.snap('poe2 tidy chip picked')
  await search(overlay.page)
  await expect.poll(() => JSON.stringify(searches().at(-1) ?? '')).toContain('rune_sockets')
  expect(overlay.errors).toEqual([])
})

test('PoE 1 rare armour: a picked number is lit in the header and a one-line row in the list', async ({ overlay }) => {
  const searches = await fakeTrade(overlay.page, 'trade')
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-es.txt')
  const win = overlay.page.locator('#price-window')
  const es = win.locator('[data-stat-header] [data-cell="es"]')
  await expect(es).toBeVisible()
  if (!/sel/.test(await es.getAttribute('class') ?? '')) await es.click()
  await expect(es).toHaveClass(/sel/)

  // One line: the number, its low, bar and high. No Item section; its row is one line in the list.
  expect((await es.boundingBox())!.height).toBeLessThan(36)
  await expect(win.locator('[data-affix-cap]')).toHaveCount(0)
  await overlay.page.mouse.move(0, 0)
  const row = win.locator('form > [data-pc-mod]', { hasText: 'Energy Shield:' })
  await expect(row).toBeVisible()
  // Its slider and Any / Near / Top on its second line, like any picked row.
  await expect(row.locator('.w-rollpick')).toBeVisible()
  await overlay.snap('poe1 tidy header')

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
    await overlay.boot(c.game === 'poe2' ? { game: 'poe2' } : {})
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

// A total of three mods has a wide tier ("T1/2/2"): it keeps clear of the text, and
// the worth tag beside the boxes does too.
// The PoE 1 ring without its implicit, so three mods are behind the total.
const threeRes = () => fixtureText('items/rare-ring.txt').replace(/\{ Implicit[^\n]*\n[^\n]*\n-+\r?\n/, '')
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: a total's wide tier doesn't touch its text`, async ({ overlay }) => {
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot(game === 'poe2' ? { game, patch: poe2League } : {})
    await overlay.copyItem(game === 'poe2' ? poe2Item('RareRingResLife') : threeRes())
    const row = overlay.page.locator('#price-window .w-poe-row').filter({ hasText: /total Elemental Resistance/i }).first()
    await expect(row).toBeVisible({ timeout: 30_000 })
    await expect(row.locator('.w-poe-tier')).toHaveText(/^T\d+\/\d+\/\d+$/)
    const gaps = await row.evaluate(el => {
      const range = document.createRange()
      range.selectNodeContents(el.querySelector('.w-pc-modtext')!)
      const text = [...range.getClientRects()]
      const tier = document.createRange()
      tier.selectNodeContents(el.querySelector('.w-poe-tier')!)
      const nums = el.querySelector('.w-roll-input')!.closest('.ml-auto')!.getBoundingClientRect()
      return { left: Math.min(...text.map(r => r.left)) - tier.getBoundingClientRect().right, right: nums.left - Math.max(...text.map(r => r.right)) }
    })
    expect(gaps.left).toBeGreaterThanOrEqual(3)
    expect(gaps.right).toBeGreaterThanOrEqual(3)
    await overlay.snap(`${game} wide tier`)
  })
}
