// The price window's rows are drawn by their own chunk. When it can't load, the
// window says so and offers a reload, instead of an empty title bar, in both
// games (WOKEPOET-1015: seen on the dev copy after a restart).
import { test, expect } from './harness'

test.describe.configure({ mode: 'parallel' })

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: the rows' chunk failing says so, and Reload brings the price check`, async ({ overlay }) => {
    const chunk = /poe-kit[^/]*\.js/
    await overlay.page.route(chunk, route => route.abort())
    if (game === 'poe2') {
      await overlay.page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
    }
    await overlay.boot(game === 'poe2' ? { game: 'poe2' } : {})
    const item = game === 'poe2' ? 'poe2/RareRingResLife.txt' : 'items/rare-body-armour-ar-ev.txt'
    await overlay.copyItem(item)
    const panel = overlay.widget('price-check')
    const failed = panel.locator('[data-price-load-failed]')
    await expect(failed).toContainText("The price check didn't load")
    await expect(panel.locator('[data-stat-row]')).toHaveCount(0)
    await overlay.snap(`${game} price check that did not load`)

    await overlay.page.unroute(chunk)
    const loaded = overlay.page.waitForEvent('load')
    await failed.getByRole('button', { name: 'Reload' }).click()
    await loaded
    await overlay.widget('price-check').waitFor({ state: 'attached' })
    await overlay.copyItem(item)
    await expect(panel.locator('[data-stat-row]').first()).toBeVisible()
    await expect(failed).toHaveCount(0)
  })
}
