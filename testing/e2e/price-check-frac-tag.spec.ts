// Guy (2026-12-16): in Standard mode, pressing a fractured mod's "fractured"
// tag switches only the fracture: the row stays ticked with its roll and
// searches any copy of the mod; pressed again, fractured copies only.
// Tooltip lines does the same with its "fractured" chip
// (price-check-poe-mode.spec.ts). Checked on a PoE 1 and a PoE 2 item.
import { test, expect, fixtureText } from './harness'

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
  await win.locator('.btn.w-pc-primary').dispatchEvent('click')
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

test('PoE 2, Tooltip lines: the "fractured" chip switches the fracture, not the row', async ({ overlay }) => {
  await overlay.page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  await overlay.boot({ game: 'poe2', patch: (config: any) => { config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check').wokeWindowStyle = 'poe' } })
  await overlay.copyItem('poe2/FracturedFireResBody.txt')
  const win = overlay.page.locator('#price-window')
  const chip = win.locator('[data-frac-chip]').first()
  await expect(chip).toHaveText('fractured')
  await expect(chip).toHaveClass(/\bon\b/)
  await chip.click()
  await expect(chip).not.toHaveClass(/\bon\b/)
  await expect(chip).toHaveCSS('text-decoration-line', 'line-through')
  // Still a picked row (an unticked one goes back to a tooltip line).
  await expect(win.locator('.w-poe-row').filter({ has: overlay.page.locator('[data-frac-chip]') })).toHaveCount(1)
})

// Guy's pick (2026-12-16): a fractured res that is the item's only res makes no
// total; right-click "Change to pseudo" turns its row into the total, and
// "Back to the fractured mod" turns it back.
test('PoE 1, Rows: right-click a lone fractured res, Change to pseudo, and back', async ({ overlay }) => {
  await overlay.boot({ patch: rows })
  const lone = fixtureText('items/rare-body-fractured-fire-res.txt').replace(
    '{ Suffix Modifier "of the Ice" (Tier: 3) — Elemental, Cold, Resistance }\n+41(36-41)% to Cold Resistance',
    '{ Suffix Modifier "of the Gorilla" (Tier: 1) — Attribute }\n+50(46-50) to Strength')
  await overlay.copyItem(lone)
  const win = overlay.page.locator('#price-window')
  const menu = overlay.page.getByRole('menu')
  const frac = win.locator('[data-pc-mod]').filter({ has: overlay.page.locator('[data-frac-tag]') })
  await expect(frac).toContainText('Fire Resistance')
  await expect(win.locator('[data-pc-mod]', { hasText: 'total Elemental Resistance' })).toHaveCount(0)

  // On the mod's text: the roll bar's strip, mid-row, takes a right-click for its max.
  await frac.locator('.w-pc-modtext, .search-text').first().click({ button: 'right' })
  await menu.getByRole('menuitem', { name: 'Change to pseudo' }).click()
  const total = win.locator('[data-pc-mod]', { hasText: 'total Elemental Resistance' })
  await expect(total).toHaveCount(1)
  await expect(total.locator('.w-pc-check .fa-check-square')).toBeVisible()
  await expect(win.locator('[data-frac-tag]')).toHaveCount(0)

  await total.locator('.w-pc-modtext, .search-text').first().click({ button: 'right' })
  await menu.getByRole('menuitem', { name: 'Back to the fractured mod' }).click()
  await expect(win.locator('[data-frac-tag]').first()).toHaveText('fractured')
  await expect(total).toHaveCount(0)
})
