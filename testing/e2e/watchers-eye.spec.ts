// Watcher's Eye finder: an aura typed in Ctrl+Space opens the finder with it
// ticked, its mods list with their ranges, a picked mod can take a minimum,
// rows read with # and the range in a cell that turns into the Min box,
// Saved keeps setups, and Price check opens the price check on the picks,
// searching for them. Aura names have the gem tooltip (tip-audit gate).
import { test, expect } from './harness'

test("an aura in Ctrl+Space opens the Watcher's Eye finder, and Price check searches the picked mods", async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot()
  await overlay.showScreen('screens/map-real-01.png')
  await overlay.pressHotkey('Ctrl + Space')
  const search = overlay.widget('woke-search')
  const box = search.getByRole('textbox', { name: 'Search', exact: true })
  // The mod list loads a moment after the palette opens: type again until it's in.
  const result = search.getByRole('button', { name: /Grace on Watcher's Eye/ })
  await expect(async () => {
    await box.fill('grace')
    await expect(result).toBeVisible({ timeout: 1000 })
  }).toPass({ timeout: 20_000 })
  await result.click()
  await expect(search.getByText(/chance to Suppress Spell Damage while affected by Grace/).first()).toBeVisible()
  await overlay.snap('watchers-eye-search')

  await search.getByRole('button', { name: 'Open in the finder' }).click()
  const finder = overlay.widget('woke-watchers-eye')
  // No PoB build in this test: only the aura asked for is ticked.
  await expect(finder.locator('[data-qa="we-source"]')).toContainText('No PoB build')
  const groups = finder.locator('[data-qa="we-group"]')
  await expect(groups).toHaveCount(1)
  await expect(groups.first()).toContainText('Grace')
  await expect(groups.first().locator('[data-qa="we-mod"]')).toHaveCount(5)

  // Only the ticked aura has a chip; + Aura opens the type-to-pick box in its
  // place, the same width, its gem tooltip on hover.
  await expect(finder.locator('[data-qa^="we-aura-"]')).toHaveCount(1)
  const addOpen = finder.locator('[data-qa="we-add-open"]')
  await expect(addOpen).toHaveText(/Aura/)
  const addW = (await addOpen.boundingBox())!.width
  await addOpen.click()
  const add = finder.locator('[data-qa="we-add-aura"]')
  await expect(add).toBeFocused()
  expect(Math.abs((await add.boundingBox())!.width - addW)).toBeLessThan(1)
  await add.fill('hat')
  await expect(finder.locator('[data-qa="we-add-list"] [role="option"]')).toHaveCount(1)
  await finder.locator('[data-qa="we-add-Hatred"]').hover()
  await expect(overlay.page.getByRole('tooltip')).toContainText('Hatred')
  await add.press('Enter')
  await expect(groups).toHaveCount(2)
  await expect(finder.locator('[data-qa="we-aura-Hatred"]')).toBeVisible()
  // Escape closes it back to the chip.
  await add.press('Escape')
  await expect(add).toHaveCount(0)
  await expect(addOpen).toBeVisible()

  // A row reads with # for its roll and the range in its own cell; the
  // hover has the full line and what it rolls.
  const suppress = finder.locator('[data-qa="we-mod"]', { hasText: 'Suppress Spell Damage' })
  await expect(suppress.locator('[data-qa="we-line"]')).toHaveText('+#% chance to Suppress Spell Damage while affected by Grace')
  await expect(suppress.locator('[data-qa="we-range"]')).toHaveText('12–15')
  const fixed = finder.locator('[data-qa="we-mod"]', { hasText: 'Unaffected by Enfeeble' })
  await expect(fixed.locator('[data-qa="we-range"]')).toHaveText('')
  await overlay.page.mouse.move(0, 0)
  await suppress.getByText(/Suppress Spell Damage/).hover()
  await expect(overlay.page.getByRole('tooltip')).toContainText('Rolls 12 to 15')
  await expect(overlay.page.getByRole('tooltip')).toContainText(/\(12.15\)% chance to Suppress Spell Damage/)

  // Ticking turns the range cell into the Min box, same width: the row keeps its size.
  const cell = suppress.locator('[data-qa="we-cell"]')
  const before = { cell: (await cell.boundingBox())!, row: (await suppress.boundingBox())! }
  await suppress.click()
  await expect(suppress).toHaveAttribute('aria-checked', 'true')
  const min = suppress.locator('[data-qa="we-min"]')
  await expect(min).toHaveAttribute('placeholder', '12')
  const after = { cell: (await cell.boundingBox())!, row: (await suppress.boundingBox())!, min: (await min.boundingBox())! }
  expect(Math.abs(after.cell.width - before.cell.width)).toBeLessThan(1)
  expect(Math.abs(after.min.width - before.cell.width)).toBeLessThan(1)
  expect(Math.abs(after.row.height - before.row.height)).toBeLessThan(1)
  await min.fill('14')
  await min.press('Tab')
  const pen = finder.locator('[data-qa="we-mod"]', { hasText: 'Penetrates #% Cold Resistance' })
  await pen.click()
  const rule = finder.locator('[data-qa="we-rule"]')
  await expect(rule).toHaveText('2 of 2')
  // Need 2 by default, which is both picks; 3 needs a third pick.
  const need = (n: number) => finder.locator(`[data-qa="we-need-${n}"]`)
  const main = finder.locator('[data-qa="we-search"]')
  await expect(need(2)).toHaveAttribute('aria-pressed', 'true')
  await expect(need(3)).toBeDisabled()
  await expect(main).toHaveText('Price check')
  await need(1).click()
  await expect(rule).toHaveText('1 of 2')
  await expect(main).toHaveText('Search on trade')
  await expect(main).toBeEnabled()
  await need(2).click()
  await expect(main).toHaveText('Price check')

  // A third pick at Need 2: "Search on trade", never greyed.
  const third = finder.locator('[data-qa="we-mod"]', { hasText: 'Movement Speed while affected by Grace' })
  await third.click()
  await expect(rule).toHaveText('2 of 3')
  await expect(main).toHaveText('Search on trade')
  await expect(main).toBeEnabled()
  await expect(finder.locator('[data-qa="we-trade"]')).toBeEnabled()
  await third.click()
  await expect(rule).toHaveText('2 of 2')

  // Saved: save without typing a name keeps the setup under a made-up one.
  const savedBtn = finder.locator('[data-qa="we-setup-saved"]')
  const menu = overlay.page.locator('[data-qa="we-setup-saved-menu"]')
  await savedBtn.click()
  await expect(menu.locator('[data-qa="we-setup-save-name"]')).toHaveValue('Hatred, Grace · 2 mods')
  await menu.locator('[data-qa="we-setup-save"]').click()
  await expect(menu).toHaveCount(0)
  await expect(finder.locator('[data-qa="we-setup-saved-count"]')).toHaveText('1')

  // Save the setup under a name, change it, and load it back.
  await savedBtn.click()
  await menu.locator('[data-qa="we-setup-save-name"]').fill('Cold crit')
  await menu.locator('[data-qa="we-setup-save-name"]').press('Enter')
  await expect(finder.locator('[data-qa="we-setup-saved-count"]')).toHaveText('2')
  await finder.locator('[data-qa="we-aura-Hatred"]').click()
  await expect(groups).toHaveCount(1)
  await savedBtn.click()
  await menu.locator('[data-qa="we-setup-saved-item"]', { hasText: 'Cold crit' }).click()
  await expect(groups).toHaveCount(2)
  await expect(rule).toHaveText('2 of 2')
  await expect(suppress.locator('[data-qa="we-min"]')).toHaveValue('14')
  // Remove the made-up one from the menu.
  await savedBtn.click()
  await menu.locator('[data-qa="we-setup-saved-item"]', { hasText: 'Hatred, Grace' }).locator('[data-qa="we-setup-saved-remove"]').click()
  await expect(menu.locator('[data-qa="we-setup-saved-item"]')).toHaveCount(1)
  // A click outside closes the menu.
  await overlay.page.mouse.click(2, 2)
  await expect(menu).toHaveCount(0)
  await expect(finder.locator('[data-qa="we-setup-saved-count"]')).toHaveText('1')
  await overlay.snap('watchers-eye-finder')

  // Nothing searched trade until Price check.
  expect(overlay.app.requests.filter(r => r.url.includes('api/trade/search')).length).toBe(0)
  await main.click()
  const pc = overlay.widget('price-check')
  await expect(pc.getByText("Watcher's Eye").first()).toBeVisible()
  await expect(pc.getByText(/Suppress Spell Damage while affected by Grace/).first()).toBeVisible()
  // Its search names the jewel and asks for both mods.
  await expect.poll(() => overlay.app.requests.some(r => r.url.includes('api/trade/search') &&
    r.body.includes("Watcher's Eye") && r.body.includes('stat_') && (r.body.match(/explicit\.stat_/g) ?? []).length >= 2)).toBe(true)
  await overlay.snap('watchers-eye-price-check')
})
