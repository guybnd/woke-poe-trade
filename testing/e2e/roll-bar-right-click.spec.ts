// The roll bar (Guy, 2026-12-17). A right-click on it sets the max: the bar is only
// 10 px tall, so a right-click on its numbers or just off it used to open the
// row's menu instead. Now the whole strip takes it. Both ends also get a grab
// handle you drag with the left button (pick B). PoE 1 and PoE 2.
import type { Locator } from '@playwright/test'
import { test, expect, pickedMod, type Overlay } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

const SLOW = { timeout: 20_000 }

async function firstBar (overlay: Overlay): Promise<{ row: Locator, bar: Locator }> {
  const panel = overlay.widget('price-check')
  await pickedMod(panel, 'maximum Life')
  const bar = panel.locator('[data-roll-slider]:visible').first()
  await expect(bar).toBeVisible(SLOW)
  // The mod row around it (a `has:` locator from the panel would match no row).
  const row = bar.locator('xpath=ancestor::*[@data-pc-mod][1]')
  return { row, bar }
}

async function rollBar (overlay: Overlay, shot: string) {
  const { page } = overlay
  const { row, bar } = await firstBar(overlay)
  const menu = page.getByRole('menu')
  const top = (await bar.locator('span').last().textContent())!.trim()
  const track = bar.locator('[data-end="max"]').locator('..')

  // On the bar's top number: the max goes to the top of the range, no menu.
  await bar.locator('span').last().click({ button: 'right' })
  await expect(menu).toHaveCount(0)
  await expect(bar).toHaveAttribute('data-max', top)

  // 5 px below the bar, a third of the way along: in the strip's extra room, still
  // the bar, not the row's menu.
  const box = (await track.boundingBox())!
  await page.mouse.move(box.x + box.width / 3, box.y + box.height + 5)
  await page.mouse.down({ button: 'right' })
  await page.mouse.up({ button: 'right' })
  await expect(menu).toHaveCount(0)
  const third = Number(await bar.getAttribute('data-max'))
  expect(third).toBeLessThan(Number(top))

  // The max handle drags with the left button, back to the top.
  // The ↔ arrow over the handle, and for the whole drag, off the bar too.
  const handle = bar.locator('[data-end="max"]')
  const cursorOf = (l: Locator) => l.evaluate(el => getComputedStyle(el).cursor)
  expect(await cursorOf(handle)).toContain('ew-resize')
  const h = (await handle.boundingBox())!
  await page.mouse.move(h.x + h.width / 2, h.y + h.height / 2)
  await page.mouse.down()
  await page.mouse.move(box.x + box.width + 20, h.y + h.height / 2, { steps: 4 })
  expect(await cursorOf(row)).toContain('ew-resize')
  await page.mouse.up()
  expect(await cursorOf(row)).not.toContain('ew-resize')
  await expect(bar).toHaveAttribute('data-max', top)
  await expect(menu).toHaveCount(0)
  await overlay.snap(shot)

  // The row's text still opens the menu.
  await row.locator('.w-pc-modtext').first().click({ button: 'right' })
  await expect(menu).toBeVisible()
}

test('poe1: the roll bar takes a right-click on its numbers or just below it, and drags by its handles', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-tiers.txt')
  await rollBar(overlay, 'roll bar poe1')
})

test('poe2: the roll bar takes a right-click on its numbers or just below it, and drags by its handles', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('RareRingResLife'))
  await rollBar(overlay, 'roll bar poe2')
})
