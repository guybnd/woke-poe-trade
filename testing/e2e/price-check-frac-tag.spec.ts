// Guy (2026-12-16): in Standard mode, pressing a fractured mod's "fractured"
// tag switches only the fracture: the row stays ticked with its roll and
// searches any copy of the mod; pressed again, fractured copies only.
// PoE mode does the same with its "Fractured only" chip
// (price-check-poe-mode.spec.ts). Checked on a PoE 1 and a PoE 2 item.
import { test, expect } from './harness'

// The Rows layout (the default is Tooltip lines).
const rows = (config: any) => {
  config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check').wokeWindowStyle = 'standard'
}

test('PoE 1, Standard: the fractured tag switches the fracture, not the row', async ({ overlay, fakeApp }) => {
  await overlay.boot({ patch: rows })
  await overlay.copyItem('items/rare-ring-fractured.txt')
  const win = overlay.page.locator('#price-window')
  const tag = win.locator('[data-frac-tag]').first()
  await expect(tag).toHaveText('fractured')
  const row = win.locator('[data-pc-mod]').filter({ has: overlay.page.locator('[data-frac-tag]') })
  await expect(row.locator('.w-pc-check .fa-check-square')).toBeVisible()

  await tag.click()
  await expect(tag).toHaveText('explicit')
  // Still ticked: only the fracture went.
  await expect(row.locator('.w-pc-check .fa-check-square')).toBeVisible()
  const searches = () => fakeApp.requests.filter(r => r.url.includes('/api/trade/search'))
  await win.locator('.btn.w-pc-primary').click()
  await expect.poll(() => searches().length).toBeGreaterThan(0)
  const body = searches().at(-1)!.body
  expect(body).toContain('explicit.stat_')
  expect(body).not.toContain('fractured.stat_')

  await tag.click()
  await expect(tag).toHaveText('fractured')
  await expect(row.locator('.w-pc-check .fa-check-square')).toBeVisible()
})

test('PoE 2, Standard: the fractured tag switches the fracture, not the row', async ({ overlay }) => {
  // PoE 2's league list, or the price check stops at "Failed to load leagues".
  await overlay.page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  await overlay.boot({ game: 'poe2', patch: rows })
  await overlay.copyItem('poe2/FracturedFireResBody.txt')
  const win = overlay.page.locator('#price-window')
  const tag = win.locator('[data-frac-tag]').first()
  await expect(tag).toHaveText('fractured')
  const row = win.locator('[data-pc-mod]').filter({ has: overlay.page.locator('[data-frac-tag]') })
  await expect(row).toContainText('Fire Resistance')
  await tag.click()
  await expect(tag).toHaveText('explicit')
  await expect(row.locator('.w-pc-check .fa-check-square')).toBeVisible()
  await tag.click()
  await expect(tag).toHaveText('fractured')
})
