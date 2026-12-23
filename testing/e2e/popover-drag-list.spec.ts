// Our own popover and drag list, in PoE 1 and PoE 2: the listing filter opens
// on hover, stays while the pointer is in it and inside its window, and closes
// after; a saved search is dragged to another place by its handle.
import { readFileSync } from 'fs'
import type { Page } from '@playwright/test'
import { test, expect, pressSearch } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

// The listing filter shows once a search has found something.
async function routePoe1 (page: Page) {
  const headers = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
  const [item] = JSON.parse(readFileSync(new URL('../fixtures/trade/listing-tiers.json', import.meta.url), 'utf-8'))
  await page.route('**/api/trade/search/**', route => route.fulfill({ headers, json: { id: 'q', total: 1, result: ['r0'] } }))
  await page.route('**/api/trade/fetch/**', route => route.fulfill({
    headers,
    json: { result: [{ id: 'r0', item, listing: { indexed: new Date().toISOString(), price: { amount: 30, currency: 'chaos' }, account: { name: 'seller', lastCharacterName: 'sellerc' } } }] }
  }))
}

for (const game of ['poe1', 'poe2'] as const) {
  test(`the listing filter opens on hover and closes when the pointer leaves (${game})`, async ({ overlay }) => {
    if (game === 'poe2') await routePoe2(overlay, { listings: [{ amount: 5, currency: 'exalted' }] })
    else await routePoe1(overlay.page)
    await overlay.boot(game === 'poe2' ? { game, patch: poe2League } : {})
    await overlay.copyItem(game === 'poe2' ? 'poe2/RareRingResLife.txt' : 'items/rare-ring.txt')
    const { page } = overlay
    const panel = overlay.widget('price-check')
    await pressSearch(panel)
    const button = panel.locator('.w-pc-online-btn').first()
    await expect(button).toBeVisible({ timeout: 15_000 })
    const pop = page.locator('[data-w-popover]')
    await expect(pop).toHaveCount(0)

    await button.hover()
    await expect(pop).toBeVisible()
    await expect(pop).toHaveCSS('opacity', '1')
    await overlay.snap(`listing filter popover ${game}`)
    // Under its button, inside the price check.
    const [b, p, w] = await Promise.all([button.boundingBox(), pop.boundingBox(), page.locator('#price-window').boundingBox()])
    expect(p!.y).toBeGreaterThan(b!.y + b!.height)
    expect(p!.y).toBeLessThan(b!.y + b!.height + 20)
    expect(p!.x).toBeGreaterThanOrEqual(w!.x)
    expect(p!.x + p!.width).toBeLessThanOrEqual(w!.x + w!.width + 1)

    // Into it, over the gap, and a pick keeps it open.
    const week = pop.getByText('1 Week Ago', { exact: false }).first()
    const to = (await week.boundingBox())!
    await page.mouse.move(b!.x + b!.width / 2, b!.y + b!.height + 5)
    await page.mouse.move(to.x + 5, to.y + 5, { steps: 5 })
    await page.mouse.down()
    await page.mouse.up()
    await expect(pop).toBeVisible()
    await page.mouse.move(5, 5)
    await expect(pop).toHaveCount(0)
    expect(overlay.errors).toEqual([])
  })

  test(`a saved search is dragged to another place by its handle (${game})`, async ({ overlay }) => {
    if (game === 'poe2') await routePoe2(overlay)
    const entries = ['first', 'second', 'third'].map((name, i) => ({
      id: i + 1, name, url: '', category: '', tags: [], notes: '', hotkeyOverlay: null, hotkeyExternal: null
    }))
    await overlay.boot({
      overlayActive: true,
      game,
      widgets: [{ wmType: 'woke-trade-searches', wmTitle: 'Trade searches', wmFlags: [], anchor: { pos: 'tl', x: 20, y: 12 }, enableHotkeys: false, entries, poe2: { entries: structuredClone(entries), folders: [] } }],
      patch: c => { if (game === 'poe2') poe2League(c) }
    })
    await overlay.widget('menu').locator('.fa-cog').click()
    const win = overlay.widget('settings')
    await win.locator('nav').getByText('Trade searches', { exact: true }).click()
    const names = win.getByPlaceholder('name', { exact: true })
    const order = () => names.evaluateAll(els => els.map(e => (e as HTMLInputElement).value))
    await expect.poll(order).toEqual(['first', 'second', 'third'])

    const { page } = overlay
    const handles = win.locator('[data-qa="drag-handle"]')
    const drag = async (from: number, to: number) => {
      await handles.nth(from).scrollIntoViewIfNeeded()
      const a = (await handles.nth(from).boundingBox())!
      const b = (await handles.nth(to).boundingBox())!
      await page.mouse.move(a.x + 8, a.y + 8)
      await page.mouse.down()
      await page.mouse.move(b.x + 8, b.y + 8 + Math.sign(to - from) * 4, { steps: 6 })
      await expect(win.locator('[data-lifted]')).toHaveCount(1)
      await page.mouse.up()
      await expect(win.locator('[data-lifted]')).toHaveCount(0)
    }
    await drag(0, 1)
    await expect.poll(order).toEqual(['second', 'first', 'third'])
    await drag(1, 0)
    await expect.poll(order).toEqual(['first', 'second', 'third'])
    // A press without a move lifts nothing and scrolls nothing, however long
    // it's held and wherever the handle is.
    await handles.nth(1).hover()
    await page.mouse.down()
    await page.waitForTimeout(200)
    await expect(win.locator('[data-lifted]')).toHaveCount(0)
    await page.mouse.up()
    expect(await order()).toEqual(['first', 'second', 'third'])
    // What was being typed is kept when a drag starts.
    await names.nth(2).fill('last')
    await drag(2, 0)
    await expect.poll(order).toEqual(['last', 'first', 'second'])
    expect(overlay.errors).toEqual([])
  })
}
