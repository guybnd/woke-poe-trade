// Dragging the price check (Guy, 22 Dec: drags felt choppy). The window
// follows the cursor with no snapping and no layout per mouse move, and lands
// on release exactly where it was drawn, also when pushed past the screen
// edge. The cards beside it (Uniques on this base) move with it, not left
// behind until the drop. Both games.
import { test, expect } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: a dragged price check follows the cursor and lands where it was drawn`, async ({ overlay }) => {
    if (game === 'poe2') {
      await routePoe2(overlay)
      await overlay.boot({ game: 'poe2', patch: poe2League })
    } else {
      await overlay.boot()
    }
    await overlay.copyItem(game === 'poe2' ? poe2Item('RareRingResLife') : 'items/rare-ring.txt')
    const page = overlay.page
    const win = page.locator('#price-window')
    await expect(overlay.widget('price-check')).toContainText('Ring')
    const title = (await page.locator('[data-price-title]').first().boundingBox())!
    const start = (await win.boundingBox())!
    const side = page.getByText(/^Uniques on /).first()
    await expect(side).toBeVisible()
    const sideStart = (await side.boundingBox())!
    const x = title.x + title.width / 2
    const y = title.y + title.height / 2

    const cdp = await page.context().newCDPSession(page)
    await cdp.send('Performance.enable')
    const layouts = async () => (await cdp.send('Performance.getMetrics')).metrics.find(m => m.name === 'LayoutCount')!.value

    await page.mouse.move(x, y)
    await page.mouse.down()
    await page.mouse.move(x + 10, y + 5)
    await page.waitForTimeout(100)
    const before = await layouts()
    // Small steps, as a hand drags: a snapping window would stick near edges
    // and other windows, so each step is checked against the cursor.
    for (let i = 1; i <= 30; i++) {
      await page.mouse.move(x + 10 + i * 4, y + 5 + i * 3)
      await page.evaluate(() => new Promise(requestAnimationFrame))
      const now = (await win.boundingBox())!
      expect(Math.abs(now.x - (start.x + 10 + i * 4)), `step ${i} x`).toBeLessThan(1.5)
      expect(Math.abs(now.y - (start.y + 5 + i * 3)), `step ${i} y`).toBeLessThan(1.5)
    }
    const sideNow = (await side.boundingBox())!
    expect(Math.abs(sideNow.x - (sideStart.x + 10 + 30 * 4)), 'side card x').toBeLessThan(1.5)
    expect(Math.abs(sideNow.y - (sideStart.y + 5 + 30 * 3)), 'side card y').toBeLessThan(1.5)
    // Only the window's shift changes while it moves: no layout of the check.
    expect(await layouts() - before).toBeLessThanOrEqual(2)

    // Pushed far past the bottom right: it stops at the edge, and stays
    // exactly there on release (the drawn spot is the saved one).
    await page.mouse.move(x + 4000, y + 3000, { steps: 3 })
    await page.evaluate(() => new Promise(requestAnimationFrame))
    const drawn = (await win.boundingBox())!
    await page.mouse.up()
    await page.evaluate(() => new Promise(requestAnimationFrame))
    const landed = (await win.boundingBox())!
    expect(Math.abs(landed.x - drawn.x)).toBeLessThan(1.5)
    expect(Math.abs(landed.y - drawn.y)).toBeLessThan(1.5)
    expect(await win.evaluate(el => (el.closest('[data-wm-type="price-check"]') as HTMLElement).style.translate)).toBe('')
    const view = page.viewportSize()!
    expect(landed.x + landed.width).toBeLessThanOrEqual(view.width + 1)
    expect(landed.y).toBeLessThan(view.height)
  })
}
