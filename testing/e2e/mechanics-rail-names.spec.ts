// The League mechanics rail: bag slots with each mechanic's art by default
// (the name is the tip), a toggle at its foot shows full names beside them,
// and the choice is kept in the widget's config.
import { test, expect } from './harness'
import { expectTabsClearOfRail } from './mechanics-clear'

test('rail toggle switches art-only slots and full names, buttons never clipped', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot({ widgets: [{ wmType: 'woke-mechanics' }], overlayActive: true })
  const widget = overlay.widget('woke-mechanics')
  await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
  await overlay.page.locator('[data-w-popup]').getByRole('button', { name: /League mechanics/ }).first().click()
  const rail = widget.locator('[data-mech-rail]')
  const delve = rail.getByRole('tab', { name: 'Delve' })
  await expect(delve).toHaveText('')
  await expect(delve).toHaveAttribute('title', 'Delve')

  // No tab is wider than the rail's inside (the old 52px column clipped them).
  // scrollWidth, not screen boxes: panels carry CSS zoom.
  const fits = () => rail.evaluate(el => el.scrollWidth <= el.clientWidth)
  expect(await fits()).toBe(true)
  await overlay.snap('mechanics-rail-short')

  await widget.getByRole('button', { name: 'Show full names' }).click()
  await expect(delve).toHaveText('Delve')
  await expect(rail.getByRole('tab', { name: 'Expedition' })).toHaveText('Expedition')
  expect(await fits()).toBe(true)
  await overlay.snap('mechanics-rail-names')

  await widget.getByRole('button', { name: 'Hide names' }).click()
  await expect(delve).toHaveText('')
})

test('a fresh League mechanics panel opens clear of the tool rail at 1920x1080', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ widgets: [{ wmType: 'woke-mechanics' }], overlayActive: true })
  await overlay.widget('menu').getByRole('button', { name: 'All tools' }).click()
  await overlay.page.locator('[data-w-popup]').getByRole('button', { name: /League mechanics/ }).first().click()
  await expectTabsClearOfRail(overlay)
  await overlay.snap('mechanics-clear-of-rail-1920')
})
