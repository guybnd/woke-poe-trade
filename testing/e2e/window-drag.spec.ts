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
    expect(await win.evaluate(el => (el as HTMLElement).style.translate)).toBe('')
    const view = page.viewportSize()!
    expect(landed.x + landed.width).toBeLessThanOrEqual(view.width + 1)
    expect(landed.y).toBeLessThan(view.height)
  })
}

// Guy, 22 Dec: with the side cards moving along, the window stopped about a
// tenth of the screen from where it started, and the white circle (where the
// item was checked) slid with it. The window reaches every edge, the circle
// stays on the item, and the side card keeps beside the window. Both games,
// checked from an item on the left (stash) and on the right (inventory).
for (const game of ['poe1', 'poe2'] as const) {
  for (const side of ['stash', 'inventory'] as const) {
    test(`${game}: a price check from the ${side} drags to every screen edge, the circle stays put`, async ({ overlay }) => {
      if (game === 'poe2') await routePoe2(overlay)
      // From the inventory at UI size 130: the side cards and the circle sit
      // under its zoom.
      if (side === 'inventory') await overlay.page.addInitScript(() => { try { localStorage.setItem('woke.uiSize', '130') } catch {} })
      const config = await overlay.boot(game === 'poe2' ? { game: 'poe2', patch: poe2League } : {})
      const page = overlay.page
      const view = page.viewportSize()!
      await overlay.moveMouse(side === 'stash' ? Math.round(view.width * 0.2) : Math.round(view.width * 0.85), Math.round(view.height * 0.6))
      await overlay.copyItem(game === 'poe2' ? poe2Item('RareRingResLife') : 'items/rare-ring.txt')
      const win = page.locator('#price-window')
      await expect(overlay.widget('price-check')).toContainText('Ring')
      const card = page.getByText(/^Uniques on /).first()
      await expect(card).toBeVisible()
      // The circle marking where the item was checked shows while the overlay
      // has the mouse, as it does while dragging.
      await overlay.pressHotkey(config.overlayKey)
      const circle = page.locator('[data-check-circle]')
      await expect(circle).toBeVisible()
      const circleAt = (await circle.boundingBox())!

      const corners = [[-1, -1], [1, -1], [1, 1], [-1, 1]] as const
      for (const [cx, cy] of corners) {
        const t = (await page.locator('[data-price-title]').first().boundingBox())!
        const x = t.x + t.width / 2
        const y = t.y + t.height / 2
        const w0 = (await win.boundingBox())!
        const s0 = (await card.boundingBox())!
        await page.mouse.move(x, y)
        await page.mouse.down()
        await page.mouse.move(x + cx * 20, y + cy * 20)
        await page.mouse.move(x + cx * view.width, y + cy * view.height, { steps: 12 })
        await page.evaluate(() => new Promise(requestAnimationFrame))
        const w = (await win.boundingBox())!
        const where = `${game} ${side} corner ${cx},${cy} mid-drag ${JSON.stringify(w)}`
        if (cx < 0) expect(w.x, where).toBeLessThan(1.5)
        else expect(w.x + w.width, where).toBeGreaterThan(view.width - 1.5)
        if (cy < 0) expect(w.y, where).toBeLessThan(1.5)
        else expect(w.y + w.height, where).toBeGreaterThan(view.height - 40)
        const c = (await circle.boundingBox())!
        const dbg = await circle.evaluate(e => { const cs = getComputedStyle(e); const p = e.closest('[data-wm-type]') as HTMLElement; return JSON.stringify({ tr: cs.translate, pos: cs.position, l: cs.left, t: cs.top, vars: p?.style.cssText.slice(0, 200), n: document.querySelectorAll('[data-check-circle]').length }) })
        expect(Math.abs(c.x - circleAt.x) + Math.abs(c.y - circleAt.y), `${where}: circle moved ${JSON.stringify(circleAt)} -> ${JSON.stringify(c)} ${dbg}`).toBeLessThan(1.5)
        // The side card moved as far as the window did.
        const s = (await card.boundingBox())!
        expect(Math.abs((s.x - s0.x) - (w.x - w0.x)), `${where}: side card x`).toBeLessThan(1.5)
        expect(Math.abs((s.y - s0.y) - (w.y - w0.y)), `${where}: side card y`).toBeLessThan(1.5)
        // Never the whole full-screen check: shifting that held the window back
        // from the edges in game.
        expect(await overlay.widget('price-check').evaluate(e => (e as HTMLElement).style.translate), where).toBe('')
        await page.mouse.up()
        await page.evaluate(() => new Promise(requestAnimationFrame))
        const landed = (await win.boundingBox())!
        expect(Math.abs(landed.x - w.x), `${where}: landed x`).toBeLessThan(1.5)
        expect(Math.abs(landed.y - w.y), `${where}: landed y`).toBeLessThan(1.5)
        const c2 = (await circle.boundingBox())!
        expect(Math.abs(c2.x - circleAt.x) + Math.abs(c2.y - circleAt.y), `${where}: circle after drop`).toBeLessThan(1.5)
      }
    })
  }
}
