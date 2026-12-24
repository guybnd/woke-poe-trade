// A site inside a window is a browser window of its own in the native app: its
// page script says where it goes, and what of ours lies over it. Run on the
// native side (spike/native/goldens/pages); today's app does this by itself.
import type { Page } from '@playwright/test'
import { test, expect } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

type Spot = [number, number, number, number]
type Told = { id: number, place?: Spot | null, cuts?: Spot[] }
const last = (page: Page) => page.evaluate(() => (window as unknown as { told: Told[] }).told.filter(t => t.place !== undefined).at(-1) as Told | undefined)
const near = (a: Spot, b: { x: number, y: number, width: number, height: number }) => {
  for (const [got, want] of [[a[0], b.x], [a[1], b.y], [a[2], b.width], [a[3], b.height]]) expect(Math.abs(got - want)).toBeLessThanOrEqual(2)
}

for (const game of ['poe1', 'poe2'] as const) {
  test(`a site follows its window, and is cut where another window or a menu lies over it (${game})`, async ({ overlay, page }) => {
    test.skip(!process.env.WOKE_NATIVE_HOST, 'the native side only')
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({
      overlayActive: true,
      game,
      patch: (c: Record<string, unknown>) => {
        if (game === 'poe2') poe2League(c as never)
        const all = c.widgets as Array<Record<string, unknown>>
        Object.assign(all.find(w => w.wmType === 'woke-regex-library')!, { wmWants: 'show', anchor: { pos: 'tl', x: 5, y: 5 } })
      }
    })
    await page.evaluate(() => {
      const w = window as unknown as { told: unknown[], chrome: { webview: { postMessage: (m: string) => void } } }
      w.told = []
      const send = w.chrome.webview.postMessage
      w.chrome.webview.postMessage = m => { if (m.startsWith('!{"site"')) w.told.push(JSON.parse(m.slice(1)).site); send(m) }
    })
    const lib = overlay.widget('woke-regex-library')
    await lib.locator('[data-qa="regex-poe-re"]').click()
    const win = overlay.widget('woke-poe-re')
    const site = win.locator('webview')
    await expect(site).toBeVisible()
    await page.waitForTimeout(500)
    near((await last(page))!.place!, (await site.boundingBox())!)
    expect((await last(page))!.cuts).toEqual([])

    // Dragged by its title bar: told while it moves, not only at the end.
    const drag = async (of: typeof win, dx: number, dy: number) => {
      const bar = (await of.locator('[data-widget-drag]').first().boundingBox())!
      const [x, y] = [bar.x + 60, bar.y + bar.height / 2]
      await page.mouse.move(x, y)
      await page.mouse.down()
      await page.mouse.move(x + dx / 2, y + dy / 2, { steps: 4 })
      await page.waitForTimeout(60)
      const half = await last(page)
      await page.mouse.move(x + dx, y + dy, { steps: 4 })
      await page.mouse.up()
      await page.waitForTimeout(200)
      return half
    }
    const before = (await last(page))!.place!
    const half = await drag(win, 80, 60)
    expect(half!.place![0]).toBeGreaterThan(before[0])
    near((await last(page))!.place!, (await site.boundingBox())!)

    // The library over the site: only what it covers is cut.
    const s = (await site.boundingBox())!
    const l = (await lib.locator('.w-surface').first().boundingBox())!
    await drag(lib, s.x + 40 - l.x, s.y + 40 - l.y)
    const panel = (await lib.locator('.w-surface').first().boundingBox())!
    const over = {
      x: Math.max(panel.x, s.x), y: Math.max(panel.y, s.y),
      width: Math.min(panel.x + panel.width, s.x + s.width) - Math.max(panel.x, s.x),
      height: Math.min(panel.y + panel.height, s.y + s.height) - Math.max(panel.y, s.y)
    }
    const told = (await last(page))!
    expect(told.cuts!.length).toBeGreaterThan(0)
    near(told.cuts!.reduce((a, b) => a[2] * a[3] >= b[2] * b[3] ? a : b), over)

    // Its own window back in front: whole again.
    await win.locator('[data-widget-drag]').first().click({ position: { x: 60, y: 8 } })
    await page.waitForTimeout(200)
    expect((await last(page))!.cuts).toEqual([])

    // A menu over it is cut out too, and gives the place back.
    await win.locator('[data-widget-drag]').first().click({ button: 'right', position: { x: 60, y: 8 } })
    await page.waitForTimeout(400)
    expect((await last(page))!.cuts!.length).toBeGreaterThan(0)
    await page.keyboard.press('Escape')
    await page.waitForTimeout(400)
    expect((await last(page))!.cuts).toEqual([])
    expect(overlay.errors).toEqual([])
  })
}
