// Item pickers in the price check (Guy's picks, 21 Dec 2026): a jewel's ring,
// keystone or notables, picked in one box in place of their rows, and searched
// as picked. PoE 1 and PoE 2.
import type { Page } from '@playwright/test'
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { routePoe2 } from './poe2-world'

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }

async function fakeTrade (page: Page): Promise<() => any[]> {
  const searches: any[] = []
  await page.route('**/api/trade/search/**', (route) => {
    searches.push(route.request().postDataJSON())
    return route.fulfill({ contentType: 'application/json', headers: LIMITS, body: JSON.stringify({ id: 'q', total: 0, result: [] }) })
  })
  return () => searches
}

// The window, not the poe.ninja card: a second press opens it.
async function openWindow (overlay: Overlay, fixture: string) {
  await overlay.copyItem(fixture)
  const card = overlay.page.getByTestId('instant-ninja-card')
  if (await card.isVisible().catch(() => false)) await overlay.copyItem(fixture)
  await expect(overlay.widget('price-check').locator('[data-item-picker]')).toBeVisible({ timeout: 15_000 })
  return overlay.widget('price-check')
}

const statIds = (search: any): string[] => (search?.query?.stats ?? []).flatMap((g: any) => g.filters.map((f: any) => f.id))

test('PoE 1: Thread of Hope picks its ring from chips, and the search asks for it', async ({ overlay }) => {
  const searches = await fakeTrade(overlay.page)
  await overlay.boot()
  const panel = await openWindow(overlay, 'pickers/poe1/thread-of-hope.txt')
  const box = panel.locator('[data-item-picker][data-picker="ring"]')
  await expect(box.locator('[data-pick]')).toHaveText(['Small', 'Medium', 'Large', 'Very Large', 'Massive'])
  await expect(box.locator('[data-pick][aria-checked="true"]')).toHaveText('Large')
  // The ring's own row is gone: the box stands in for it.
  await expect(panel.locator('[data-stat-row]').filter({ hasText: /Large Ring/ })).toHaveCount(0)
  // The picker is one of the mods the heading counts.
  await expect(panel.getByRole('button', { name: /^Mods 1 of 2/ })).toBeVisible()
  await overlay.snap('poe1 thread of hope ring picker')
  await box.locator('[data-pick]', { hasText: 'Massive' }).click()
  await expect(box.locator('[data-pick][aria-checked="true"]')).toHaveText('Massive')
  await panel.getByRole('button', { name: /^Search$/ }).first().click().catch(() => {})
  await expect.poll(() => statIds(searches().at(-1))).toContain('explicit.stat_3642528642|5')
})

test('PoE 1: Megalomaniac lists its notables as Musts, and the Add box narrows as you type', async ({ overlay }) => {
  await fakeTrade(overlay.page)
  await overlay.boot()
  const panel = await openWindow(overlay, 'pickers/poe1/megalomaniac.txt')
  const box = panel.locator('[data-item-picker][data-picker="megalo"]')
  await expect(box.locator('[data-picked]')).toHaveCount(3)
  await expect(box.locator('[data-picker-must]')).toHaveText(['Must', 'Must', 'Must'])
  await box.locator('[data-picker-must]').first().click()
  await expect(box.locator('[data-picker-must]').first()).toHaveText('Want')
  await box.locator('[data-picked]').nth(2).locator('button').first().click()
  await expect(box.locator('[data-picked]')).toHaveCount(2)
  await box.locator('[data-picker-add]').fill('heavy hitter')
  await expect(box.locator('[data-pick-option]')).toHaveText(['Heavy Hitter'])
  await overlay.snap('poe1 megalomaniac notable picker')
  await box.locator('[data-pick-option]').first().click()
  await expect(box.locator('[data-picked]')).toHaveCount(3)
})

test("PoE 1: a cluster jewel's box offers only its enchant's other notables", async ({ overlay }) => {
  await fakeTrade(overlay.page)
  await overlay.boot()
  const panel = await openWindow(overlay, 'pickers/poe1/cluster-large-fire.txt')
  const box = panel.locator('[data-item-picker][data-picker="cluster"]')
  await expect(box.locator('[data-pick]')).toHaveCount(8)
  await expect(box.locator('[data-pick]', { hasText: 'Master of Fire' })).toBeVisible()
  // Its own notables stay rows.
  await expect(panel.locator('[data-stat-row]').filter({ hasText: 'Cremator' })).toHaveCount(1)
  await box.locator('[data-pick]', { hasText: 'Master of Fire' }).click()
  await box.locator('[data-pick]', { hasText: 'Burning Bright' }).click()
  await expect(box.locator('[data-picker-need]')).toContainText('of these 2')
  await overlay.snap('poe1 cluster notable picker')
})

test('PoE 2: Megalomaniac asks for at least 2 of its picks, or 3 with the switch', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2' })
  const panel = await openWindow(overlay, 'pickers/poe2/megalomaniac.txt')
  const box = panel.locator('[data-item-picker][data-picker="megalo"]')
  await expect(box.locator('[data-picked]')).toHaveCount(2)
  await expect(box.locator('[data-picker-match]')).toHaveCount(0)
  for (const name of ['Ruin', 'Grit']) {
    await box.locator('[data-picker-add]').fill(name)
    await box.locator('[data-pick-option]').first().click()
  }
  // Four picks, the first three Musts: turned into Wants, the switch shows on 2.
  while (await box.locator('[data-picker-must]', { hasText: 'Must' }).count()) await box.locator('[data-picker-must]', { hasText: 'Must' }).first().click()
  const match = box.locator('[data-picker-match]')
  await expect(match).toContainText('of these 4')
  await expect(match.getByRole('button', { name: '2', exact: true })).toHaveAttribute('aria-pressed', 'true')
  await overlay.snap('poe2 megalomaniac at least 2 of the wants')
  await match.getByRole('button', { name: '3', exact: true }).click()
  await expect(match.getByRole('button', { name: '3', exact: true })).toHaveAttribute('aria-pressed', 'true')
})

test('PoE 2: Prism of Belief picks its skill, at its level', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2' })
  const panel = await openWindow(overlay, 'poe2/PrismOfBelief.txt')
  const box = panel.locator('[data-item-picker][data-picker="prism"]')
  await expect(box.locator('[data-picked]')).toContainText('Shadow Extraction')
  await expect(box.locator('[data-picker-num] input').first()).toHaveValue('3')
  await box.locator('[data-picker-add]').fill('fireb')
  await expect(box.locator('[data-pick-option]').first()).toContainText('Fireball')
  await expect(panel.getByRole('button', { name: /^Mods 1 of 1/ })).toBeVisible()
  await overlay.snap('poe2 prism of belief skill picker')
  await box.locator('[data-pick-option]').first().click()
  await expect(box.locator('[data-picked]')).toContainText('Fireball')
})

test("PoE 2: Pale Sovereign's Demand: one Affinity per tier", async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2' })
  const panel = await openWindow(overlay, 'poe2/PaleSovereignsDemand.txt')
  const box = panel.locator('[data-item-picker][data-picker="pale"]')
  await expect(box.locator('[data-picked]')).toHaveCount(3)
  await overlay.snap('poe2 pale sovereign affinity picker')
})
