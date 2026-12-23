// A catalysed row's slider stripes the part only catalysed items reach, and says so
// once the min leaves out every item without catalyst quality (Guy's pick B).
import { test, expect, pickedMod } from './harness'

test('the catalyst-only part of the slider is marked', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/unique-belt-catalysed.txt')
  const win = overlay.page.locator('#price-window')
  await expect(win).toContainText('Elemental Damage with Attack Skills')
  const row = await pickedMod(win, 'Elemental Damage with Attack Skills')
  // Only the catalysed row gets a band.
  await expect(win.locator('[data-catalyst-band]')).toHaveCount(1)
  const input = row.locator('input.w-roll-input').first()
  await input.fill('24')
  await expect(win.locator('[data-catalyst-hint]')).toHaveCount(0)
  await expect(input).not.toHaveClass(/w-roll-cat/)
  await input.fill('27')
  await expect(win.locator('[data-catalyst-hint]')).toHaveText('Above 25: only catalysed items match.')
  await input.blur()
  await expect(input).toHaveClass(/w-roll-cat/)
  await overlay.snap('poe catalyst slider')
})
