// A tool window's contents are built the first time it opens, not at startup
// (WPanel's `opened`), and then stay: what you typed is still there when you
// open it again. Its data loading and hotkeys don't wait for that.
// Settings works the same way: toolkit-health.spec.ts opens it first on a page.
import { test, expect } from './harness'

const TOOLS = ['woke-market-tracker', 'woke-trade-searches']

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: a window is empty until opened, then keeps what you typed`, async ({ overlay }) => {
    // A tool just placed shows itself; this is a later start, with both closed.
    await overlay.boot({ game, widgets: TOOLS.map(wmType => ({ wmType })) })
    await overlay.page.evaluate(() => { window.dispatchEvent(new Event('blur')) })
    await expect.poll(() => TOOLS.map(t => overlay.savedWidget(t)?.wmFlags.includes('uninitialized'))).toEqual([false, false])
    const placed = TOOLS.map(t => ({ ...overlay.savedWidget(t), wmWants: 'hide' as const }))
    await overlay.boot({ game, widgets: placed, overlayActive: true })
    const page = overlay.page
    const market = overlay.widget('woke-market-tracker')
    const panel = market.locator('[data-w-panel]').first()
    const parts = async () => await panel.evaluate(el => el.getElementsByTagName('*').length)
    const toggle = async () => {
      await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
      await page.locator('[data-w-popup]').getByRole('button', { name: 'Market', exact: true }).first().click()
    }
    await expect(panel).toBeAttached()
    expect(await parts()).toBe(0)

    await toggle()
    await expect(panel.locator('[data-tab-page]')).toBeVisible()
    const search = panel.locator('input').first()
    await search.fill('divine')
    // The title bar moves it, so the size and drag code found the late contents.
    const before = (await panel.boundingBox())!
    const head = (await panel.locator('[data-widget-drag]').first().boundingBox())!
    await page.mouse.move(head.x + 60, head.y + head.height / 2)
    await page.mouse.down()
    await page.mouse.move(head.x + 140, head.y + head.height / 2 + 30, { steps: 5 })
    await page.mouse.up()
    await expect.poll(async () => Math.round((await panel.boundingBox())!.x - before.x)).not.toBe(0)

    await overlay.widget('menu').getByRole('button', { name: 'Market', exact: true }).first().click()
    await expect(panel).toBeHidden()
    expect(await parts()).toBeGreaterThan(0)
    await toggle()
    await expect(search).toHaveValue('divine')
    // A tool nobody opened is still an empty frame.
    expect(await overlay.widget('woke-trade-searches').locator('[data-w-panel]').first().evaluate(el => el.childElementCount)).toBe(0)
  })

  test(`${game}: Map mods is built while the overlay is idle, before it's opened`, async ({ overlay }) => {
    await overlay.boot({ game, widgets: [{ wmType: 'woke-map-mods' }] })
    await overlay.page.evaluate(() => { window.dispatchEvent(new Event('blur')) })
    await expect.poll(() => overlay.savedWidget('woke-map-mods')?.wmFlags.includes('uninitialized')).toBe(false)
    await overlay.boot({ game, widgets: [{ ...overlay.savedWidget('woke-map-mods'), wmWants: 'hide' as const }] })
    const panel = overlay.widget('woke-map-mods').locator('[data-w-panel]').first()
    await expect(panel).toBeAttached()
    expect(await panel.evaluate(el => el.childElementCount)).toBe(0)
    await expect.poll(async () => await panel.evaluate(el => el.getElementsByTagName('*').length), { timeout: 20_000 }).toBeGreaterThan(100)
    await expect(panel).toBeHidden()
  })
}
