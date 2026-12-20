// Drag an item row out of its window to pin it (WOKEPOET-1039), both games:
// a currency row from Flips' Sell for, dropped past the panel's edge, stays on
// screen as a pin with the item's name, art, price and tooltip. Let go inside
// the panel and nothing is pinned.
import { test, expect } from './harness'
import { routeExchange } from './ninja-exchange-route'

test.describe.configure({ mode: 'parallel' })

const FLIPS = { wmType: 'woke-scarab-flip', wmWants: 'show', family: 'sell-for' }

for (const game of ['poe1', 'poe2'] as const) {
  test(`drag a currency row out of its window to pin it (${game})`, async ({ overlay }) => {
    await routeExchange(overlay.page, game)
    if (game === 'poe2') await overlay.page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
    await overlay.boot(game === 'poe2' ? { game, overlayActive: true, widgets: [FLIPS] } : { overlayActive: true, widgets: [FLIPS] })
    const panel = overlay.widget('woke-scarab-flip')
    const row = panel.locator('[data-sell-row] [data-item-tip]').first()
    await expect(row).toBeVisible({ timeout: 20_000 })
    let name = (await row.innerText()).trim()
    const r = (await row.boundingBox())!
    // The panel's box: its widget element may draw none itself (display: contents).
    const p = await panel.evaluate((el) => {
      const rs = [el, ...el.querySelectorAll('*')].map(e => e.getBoundingClientRect()).filter(r => r.width > 0 && r.height > 0)
      const x = Math.min(...rs.map(r => r.left)); const y = Math.min(...rs.map(r => r.top))
      return { x, y, width: Math.max(...rs.map(r => r.right)) - x, height: Math.max(...rs.map(r => r.bottom)) - y }
    })
    const vw = overlay.page.viewportSize()!.width
    const page = overlay.page

    // A short drag that ends inside the panel pins nothing.
    await page.mouse.move(r.x + 20, r.y + r.height / 2)
    await page.mouse.down()
    await page.mouse.move(r.x + 60, r.y + r.height / 2 + 10, { steps: 6 })
    await expect(page.locator('[data-pin-ghost]')).toBeVisible()
    await expect(page.locator('[data-pin-ghost]')).not.toHaveAttribute('data-out', '')
    await page.mouse.up()
    await expect(page.locator('[data-pin-ghost]')).toHaveCount(0)
    await expect(page.locator('[data-item-price-pin]')).toHaveCount(0)

    // Out past the panel's edge: the ghost turns gold, letting go pins it there.
    const dropX = p.x + p.width + 120 < vw ? p.x + p.width + 120 : Math.max(20, p.x - 200)
    const dropY = p.y + 40
    // The rows can re-sort once every price is in: take the name of the row
    // under the pointer now, as the drag starts.
    await page.mouse.move(r.x + 20, r.y + r.height / 2)
    name = await page.evaluate(([x, y]) => (document.elementFromPoint(x, y)?.closest('[data-item-tip]') as HTMLElement | null)?.innerText.trim() ?? '', [r.x + 20, r.y + r.height / 2])
    await page.mouse.down()
    await page.mouse.move(dropX, dropY, { steps: 12 })
    await expect(page.locator('[data-pin-ghost]')).toHaveAttribute('data-out', '')
    await expect(page.locator('[data-pin-ghost]')).toHaveText(name)
    await page.mouse.up()

    const pin = page.locator('[data-item-price-pin]')
    await expect(pin).toHaveCount(1)
    await expect(pin).toContainText(name)
    await expect(pin.locator('[data-pin-price]')).toBeVisible()
    await expect(pin).toHaveAttribute('data-item-tip', '')
    const stored = await page.evaluate(() => JSON.parse(localStorage.getItem('woke.pins') ?? '[]'))
    expect(stored).toEqual([expect.objectContaining({ kind: 'item-price', title: `${name} price`, data: expect.objectContaining({ name, game }) })])
    await overlay.snap(`drag-to-pin-${game}`)

    // The pin's head (polish round 2, pick A): its controls fade in with the
    // mouse on the pin, the unpin button is a crossed-out thumbtack, and the
    // half-moon turns the head itself into the slider, so nothing moves.
    const frame = page.locator('[data-pin]', { has: pin })
    const head = frame.locator('[title^="Drag to move"]')
    const hb = (await head.boundingBox())!
    await overlay.moveMouse(Math.round(hb.x + 20), Math.round(hb.y + hb.height / 2))
    await page.mouse.move(hb.x + 20, hb.y + hb.height / 2)
    const fade = frame.locator('[data-pin-fade]')
    await expect.poll(() => fade.evaluate(el => getComputedStyle(el).opacity)).toBe('1')
    await expect(frame.locator('[data-pin-close] .fa-thumbtack-slash')).toHaveCount(1)
    const body = (await pin.locator('[data-pin-price]').boundingBox())!
    await fade.click()
    await expect(frame.locator('[data-pin-fade-range]')).toBeVisible()
    const sliding = (await head.boundingBox())!
    expect(Math.abs(sliding.height - hb.height)).toBeLessThan(1)
    expect(Math.abs((await pin.locator('[data-pin-price]').boundingBox())!.y - body.y)).toBeLessThan(1)
  })
}
