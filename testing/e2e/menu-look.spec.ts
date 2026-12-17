// The shared right-click menu's look (Guy's picks, 2026-12-17): every row's icon in
// a framed square, gold headings, the numbers a row sets boxed at the right, and
// the Always / Never tick pair as one three-way switch. PoE 1 and PoE 2.
import { test, expect, type Overlay } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

const SLOW = { timeout: 20_000 }

async function modMenu (overlay: Overlay, shot: string) {
  const panel = overlay.widget('price-check')
  // A rolled line both items have: the total life.
  const row = panel.locator('[data-pc-mod]', { hasText: /maximum Life/ }).first()
  await expect(row).toBeVisible(SLOW)
  await row.locator('.w-pc-modtext, .search-text').first().click({ button: 'right' })
  const menu = overlay.page.getByRole('menu')
  await expect(menu).toBeVisible()

  // Every row has an icon in its square, never a blank one.
  const rows = menu.locator('[role="menuitem"], [role="menuitemcheckbox"]')
  const n = await rows.count()
  expect(n).toBeGreaterThan(3)
  for (let i = 0; i < n; i++) expect(await rows.nth(i).locator('[data-menu-icon] > *').count()).toBeGreaterThan(0)

  // My roll: the number in its own box, not in brackets.
  const mine = menu.getByRole('menuitem', { name: /^My roll/ })
  await expect(mine.locator('[data-menu-value]')).toHaveText(/^\d/)
  await expect(mine).not.toContainText('(')

  // The tick choice: three states, one lit; a click keeps the menu open and moves the light.
  const sw = menu.locator('[data-menu-switch]')
  await expect(sw.getByRole('menuitemradio')).toHaveText(['Auto', 'Always', 'Never'])
  await expect(sw.getByRole('menuitemradio', { name: 'Auto' })).toHaveAttribute('aria-checked', 'true')
  await sw.getByRole('menuitemradio', { name: 'Always' }).click()
  await expect(menu).toBeVisible()
  await expect(sw.getByRole('menuitemradio', { name: 'Always' })).toHaveAttribute('aria-checked', 'true')
  await expect(sw.getByRole('menuitemradio', { name: 'Auto' })).toHaveAttribute('aria-checked', 'false')
  await overlay.snap(shot)
  await sw.getByRole('menuitemradio', { name: 'Auto' }).click()
  await expect(sw.getByRole('menuitemradio', { name: 'Auto' })).toHaveAttribute('aria-checked', 'true')
}

test('poe1: the mod menu has icons, boxed numbers and the tick switch', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-tiers.txt')
  await modMenu(overlay, 'menu look poe1')
})

test('poe2: the mod menu has icons, boxed numbers and the tick switch', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('RareRingResLife'))
  await modMenu(overlay, 'menu look poe2')
})
