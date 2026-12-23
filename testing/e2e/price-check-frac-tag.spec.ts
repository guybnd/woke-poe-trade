// Guy (2026-12-16): pressing a fractured mod's "fractured" chip switches only the
// fracture: the row stays picked with its roll and searches any copy of the mod;
// pressed again, fractured copies only. Checked on a PoE 1 and a PoE 2 item.
import { test, expect, pressSearch } from './harness'

test('PoE 1: the "fractured" chip switches the fracture, not the row', async ({ overlay, fakeApp }) => {
  await overlay.boot()
  await overlay.copyItem('items/rare-ring-fractured.txt')
  const win = overlay.page.locator('#price-window')
  const chip = win.locator('[data-frac-chip]').first()
  await expect(chip).toHaveText('fractured')
  await expect(chip).toHaveClass(/\bon\b/)
  const row = win.locator('.w-poe-row').filter({ has: overlay.page.locator('[data-frac-chip]') })

  await chip.click()
  await expect(chip).not.toHaveClass(/\bon\b/)
  // Still picked: only the fracture went.
  await expect(row).toHaveCount(1)
  const searches = () => fakeApp.requests.filter(r => r.url.includes('/api/trade/search'))
  await pressSearch(win)
  await expect.poll(() => searches().length).toBeGreaterThan(0)
  const body = searches().at(-1)!.body
  expect(body).toContain('explicit.stat_')
  expect(body).not.toContain('fractured.stat_')

  await chip.click()
  await expect(chip).toHaveClass(/\bon\b/)
  await expect(row).toHaveCount(1)
})

test('PoE 2: the "fractured" chip switches the fracture, not the row', async ({ overlay }) => {
  // PoE 2's league list, or the price check stops at "Failed to load leagues".
  await overlay.page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem('poe2/FracturedFireResBody.txt')
  const win = overlay.page.locator('#price-window')
  const chip = win.locator('[data-frac-chip]').first()
  await expect(chip).toHaveText('fractured')
  await expect(chip).toHaveClass(/\bon\b/)
  await chip.click()
  await expect(chip).not.toHaveClass(/\bon\b/)
  await expect(chip).toHaveCSS('text-decoration-line', 'line-through')
  // Still a picked row (an unticked one goes back to a tooltip line).
  const row = win.locator('.w-poe-row').filter({ has: overlay.page.locator('[data-frac-chip]') })
  await expect(row).toHaveCount(1)
  await expect(row).toContainText('Fire Resistance')
  await chip.click()
  await expect(chip).toHaveClass(/\bon\b/)
})
