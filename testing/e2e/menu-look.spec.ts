// The shared right-click menu's look (Guy's picks, 2026-12-17): every row's icon in
// a framed square, gold headings, and the Always / Never tick pair as one
// three-way switch. And its Search only this. PoE 1 and PoE 2.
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
  // A total can't be left out, so only Search only this and the switch.
  expect(n).toBe(1)
  for (let i = 0; i < n; i++) expect(await rows.nth(i).locator('[data-menu-icon] > *').count()).toBeGreaterThan(0)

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

  // Search only this unticks every other mod.
  await menu.getByRole('menuitem', { name: /^Search only this/ }).click()
  await expect(panel.getByText(/^(Mods )?1 of \d+$/)).toBeVisible()
}

test('poe1: the mod menu has icons, the tick switch and Search only this', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-tiers.txt')
  await modMenu(overlay, 'menu look poe1')
})

test('poe2: the mod menu has icons, the tick switch and Search only this', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('RareRingResLife'))
  await modMenu(overlay, 'menu look poe2')
})
