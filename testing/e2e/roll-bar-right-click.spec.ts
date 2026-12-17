// A right-click on a mod's roll bar sets the max. The bar is only 10 px tall, so a
// right-click on its numbers or just above it used to open the row's menu instead
// (Guy, 2026-12-17). Now the whole strip takes it, in PoE 1 and PoE 2.
import type { Locator } from '@playwright/test'
import { test, expect, type Overlay } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

const SLOW = { timeout: 20_000 }

async function firstBar (overlay: Overlay): Promise<{ row: Locator, bar: Locator }> {
  const panel = overlay.widget('price-check')
  const bar = panel.locator('[data-roll-slider]:visible').first()
  await expect(bar).toBeVisible(SLOW)
  const row = panel.locator('[data-pc-mod]', { has: bar }).first()
  return { row, bar }
}

async function rightClickSetsMax (overlay: Overlay, shot: string) {
  const { row, bar } = await firstBar(overlay)
  const max = row.locator('input').nth(1)
  const menu = overlay.page.getByRole('menu')
  const top = (await bar.locator('span').last().textContent())!.trim()

  // On the bar's top number: the max goes to the top of the range, no menu.
  await bar.locator('span').last().click({ button: 'right' })
  await expect(menu).toHaveCount(0)
  await expect(max).toHaveValue(top)

  // 4 px above the bar, at its middle: still the bar, not the row's menu.
  await max.fill('')
  const box = (await bar.boundingBox())!
  await overlay.page.mouse.move(box.x + box.width / 2, box.y + 2)
  await overlay.page.mouse.down({ button: 'right' })
  await overlay.page.mouse.up({ button: 'right' })
  await expect(menu).toHaveCount(0)
  await expect(max).not.toHaveValue('')
  await overlay.snap(shot)

  // The row's text still opens the menu.
  await row.locator('.w-pc-modtext, .search-text').first().click({ button: 'right' })
  await expect(menu).toBeVisible()
}

test('poe1: right-click on the roll bar\'s number or just above it sets the max', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-tiers.txt')
  await rightClickSetsMax(overlay, 'roll bar right click poe1')
})

test('poe2: right-click on the roll bar\'s number or just above it sets the max', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('RareRingResLife'))
  await rightClickSetsMax(overlay, 'roll bar right click poe2')
})
