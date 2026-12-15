// The price window's Tooltip lines code is its own chunk. When it can't load,
// the window shows its rows as Rows instead of an empty title bar, in both
// games (WOKEPOET-1015: seen on the dev copy after a restart).
import { test, expect } from './harness'

test.describe.configure({ mode: 'parallel' })

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: the Tooltip lines chunk failing still shows the price check, as Rows`, async ({ overlay }) => {
    await overlay.page.route(/poe-kit[^/]*\.js/, route => route.abort())
    if (game === 'poe2') {
      await overlay.page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
    }
    // Tooltip lines (the app's default; the harness otherwise starts on Rows).
    const patch = (config: any) => { config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check').wokeWindowStyle = 'poe' }
    await overlay.boot(game === 'poe2' ? { game: 'poe2', patch } : { patch })
    await overlay.copyItem(game === 'poe2' ? 'poe2/RareRingResLife.txt' : 'items/rare-body-armour-ar-ev.txt')
    const panel = overlay.widget('price-check')
    await expect(panel.locator('[data-stat-row]').first()).toBeVisible()
    await overlay.snap(`${game} rows without the Tooltip lines chunk`)
  })
}
