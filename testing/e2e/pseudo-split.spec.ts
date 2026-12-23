// Splitting a pseudo total into its mods from the chip, and the stat rows'
// right-click menu. Neither searches.
import { test, expect } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

test('the Pseudo chip splits a total into its mods and folds them back', async ({ overlay }) => {
  const searches: string[] = []
  await overlay.page.route('**/api/trade/search/**', (route) => {
    searches.push(route.request().postData() ?? '')
    return route.abort()
  })
  await overlay.boot()
  await overlay.copyItem('items/rare-ring.txt')
  const panel = overlay.widget('price-check')
  const chip = panel.getByRole('button', { name: /pseudo x 4/i }).first()
  await expect(chip).toBeVisible()
  const fireRow = panel.getByRole('button', { name: /^\+?38% to Fire Resistance$/ })
  await expect(fireRow).toHaveCount(0)

  await chip.click()
  await expect(fireRow).toHaveCount(1)
  await expect(panel.getByRole('button', { name: /^\+?46% to Lightning Resistance$/ })).toHaveCount(1)
  // Fire and Lightning can now be swapped, each to Cold (the other is on the ring).
  await expect(panel.locator('[data-woke-swap-marker]')).toHaveCount(2)
  await overlay.snap('pseudo-split-open')

  // Right-click offers the row's actions, including the swap.
  await fireRow.click({ button: 'right' })
  const menu = overlay.page.getByRole('menu')
  await expect(menu.getByText('Price as', { exact: true })).toBeVisible()
  await expect(menu.getByRole('menuitem', { name: /^Cold/ })).toBeVisible()
  await expect(overlay.page.getByText('Search only this')).toBeVisible()
  await overlay.snap('pseudo-split-menu')
  await overlay.page.keyboard.press('Escape')

  await chip.click()
  await expect(fireRow).toHaveCount(0)
  expect(searches).toEqual([])
})

test('poe2: a total opens into its mods and folds them back', async ({ overlay }) => {
  const { searches } = await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('RareRingResLife'))
  const panel = overlay.widget('price-check')
  await expect(panel).toContainText('total maximum Life', { timeout: 30_000 })
  const fire = panel.getByRole('button', { name: /^\+?37% to Fire Resistance$/ })
  await expect(fire).toHaveCount(0)
  const before = searches.length
  await panel.locator('button[title^="Split into"]').first().click()
  await expect(fire).toHaveCount(1)
  await expect(panel.getByRole('button', { name: /^\+?34% to Cold Resistance$/ })).toHaveCount(1)
  await overlay.snap('poe2 total opened')
  await fire.click({ button: 'right' })
  await expect(overlay.page.getByText('Search only this')).toBeVisible()
  await overlay.page.keyboard.press('Escape')
  await panel.locator('button[title^="Fold its mods back"]').first().click()
  await expect(fire).toHaveCount(0)
  expect(searches.length).toBe(before)
})

test('Search only this unticks every other stat', async ({ overlay }) => {
  await overlay.page.route('**/api/trade/search/**', (route) => route.abort())
  await overlay.boot()
  await overlay.copyItem('items/rare-ring.txt')
  const panel = overlay.widget('price-check')
  const life = panel.getByRole('button', { name: /total maximum Life$/ })
  await life.click({ button: 'right' })
  await overlay.page.getByText('Search only this').click()
  await expect(panel.getByRole('button', { name: /^1 of \d+/ })).toBeVisible()
})

test('switching presets folds an open split, so coming back finds the total as it was', async ({ overlay }) => {
  await overlay.page.route('**/api/trade/search/**', (route) => route.abort())
  await overlay.boot()
  await overlay.copyItem('items/rare-ring.txt')
  const panel = overlay.widget('price-check')
  const chip = panel.getByRole('button', { name: /pseudo x 4/i }).first()
  const fireRow = panel.getByRole('button', { name: /^\+?38% to Fire Resistance$/ })
  await chip.click()
  await expect(fireRow).toHaveCount(1)
  await panel.getByRole('button', { name: 'Base item' }).click()
  await panel.getByRole('button', { name: 'Pseudo', exact: true }).click()
  await expect(fireRow).toHaveCount(0)
  // The chip splits again rather than saying the mods are already listed.
  await chip.click()
  await expect(fireRow).toHaveCount(1)
})

test("a cluster jewel's resistance row folds its line away and the chip opens it", async ({ overlay }) => {
  await overlay.page.route('**/api/trade/search/**', (route) => route.abort())
  await overlay.boot()
  await overlay.copyItem(`Item Class: Jewels
Rarity: Rare
Eagle Spark
Small Cluster Jewel
--------
Requirements:
Level: 54
--------
Item Level: 84
--------
Adds 3 Passive Skills (enchant)
Added Small Passive Skills grant: 6% increased Mana Reservation Efficiency of Skills (enchant)
--------
{ Prefix Modifier "Potent" (Tier: 1) — }
Added Small Passive Skills have 35% increased Effect
{ Suffix Modifier "of the Storm" (Tier: 5) — Elemental, Lightning, Resistance }
Added Small Passive Skills also grant: +2(2-3)% to Lightning Resistance
{ Suffix Modifier "of the Prism" (Tier: 4) — Elemental, Fire, Cold, Lightning, Resistance }
Added Small Passive Skills also grant: +3(2-3)% to all Elemental Resistances
--------
Place into an allocated Small, Medium or Large Jewel Socket on the Passive Skill Tree. Added passives do not interact with jewel radiuses. Right click to remove from the Socket.`)
  const panel = overlay.widget('price-check')
  await expect(panel.getByRole('button', { name: /2% to Fire, Cold or Lightning Resistance$/ })).toHaveCount(1)
  const line = panel.getByRole('button', { name: /also grant: \+?2% to Lightning Resistance$/ })
  await expect(line).toHaveCount(0)
  // Only one row for the mod until the chip opens it.
  await panel.locator('button[title^="Split into"]').click()
  await expect(line).toHaveCount(1)
  await overlay.snap('cluster-res-split')
})
