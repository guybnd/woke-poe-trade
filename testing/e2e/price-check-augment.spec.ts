// PoE 2's Augment lines (runes and soul cores) in the price check (Guy's picks
// 2026-12-19, WOKEPOET-1101): right-click a rune chip, Exclude it, and the search
// leaves out listings with that line; "Add a mod" finds a line by the rune's name.
// PoE 1 has no augment sockets: its Add a mod offers no Augment kind.
import type { Page } from '@playwright/test'
import { test, expect } from './harness'

const lines = (config: any) => {
  config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check').wokeWindowStyle = 'poe'
}

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
const AES_RUNE = 'rune.stat_3523867985'

async function fakeTrade (page: Page, api: 'trade' | 'trade2'): Promise<() => any[]> {
  const searches: any[] = []
  page.on('request', (req) => {
    if (req.url().includes(`/api/${api}/search/`)) searches.push(req.postDataJSON())
  })
  if (api === 'trade2') {
    await page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  }
  await page.route(`**/api/${api}/search/**`, (route) => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({ id: 'q', total: 0, result: [] })
  }))
  return () => searches
}

test('PoE 2: right-click a rune chip, Exclude it; add Iron Rune by name', async ({ overlay }) => {
  const searches = await fakeTrade(overlay.page, 'trade2')
  await overlay.boot({ game: 'poe2', patch: lines })
  await overlay.copyItem('poe2/ArmourHighValueRareItem.txt')
  const win = overlay.page.locator('#price-window')
  const search = win.getByRole('button', { name: 'Search', exact: true })
  await search.waitFor()

  const rune = win.locator('[data-pc-top] [data-item-chip]', { hasText: '54%' })
  await expect(rune).toHaveText('Rune54% inc Armour, Evasion, ES')
  await rune.click({ button: 'right' })
  await overlay.snap('poe2 rune chip menu')
  await overlay.page.getByText('Exclude it', { exact: true }).click()
  await expect(rune).toHaveText('Not54% inc Armour, Evasion, ES')
  await overlay.snap('poe2 rune chip excluded')

  await search.click()
  await expect.poll(() => searches().length).toBeGreaterThan(0)
  const groups = searches().at(-1).query.stats as Array<{ type: string, filters: Array<{ id: string }> }>
  expect(groups.find(g => g.type === 'not')?.filters.map(f => f.id)).toContain(AES_RUNE)
  expect(groups[0].filters.map(f => f.id)).not.toContain(AES_RUNE)

  // A left click ends the Not: back to a plain chip, off.
  await rune.click()
  await expect(rune).toHaveText('Rune54% inc Armour, Evasion, ES')
  await expect(rune).toHaveAttribute('aria-pressed', 'false')

  // Add a mod: the rune's name finds the line it gives on body armour, as an Augment row.
  const box = win.getByRole('combobox', { name: 'Add a mod to search for' })
  await box.click()
  await box.fill('iron rune')
  await expect(win.locator('[data-add-kind="rune"]')).toHaveText('Augment')
  const first = win.getByRole('option').first()
  await expect(first).toHaveAttribute('data-add-rune', 'Iron Rune')
  await expect(first).toContainText('Iron Rune · 16% increased Armour, Evasion and Energy Shield')
  await overlay.snap('poe2 add a mod iron rune')
  await box.press('Enter')
  const row = win.locator('[data-added-mod]')
  await expect(row).toHaveCount(1)
  await expect(row).toContainText(/augment/i)
  await expect(row.getByRole('spinbutton', { name: 'Min' })).toHaveValue('16')
  await expect(row.locator('.w-add-text')).toHaveAttribute('title', /Given by .*Iron Rune/)

  const before = searches().length
  await search.click()
  await expect.poll(() => searches().length).toBe(before + 1)
  expect(searches().at(-1).query.stats[0].filters).toContainEqual(expect.objectContaining({ id: AES_RUNE, value: expect.objectContaining({ min: 16 }) }))
  expect(overlay.errors).toEqual([])
})

test('PoE 1: Add a mod has no Augment kind', async ({ overlay }) => {
  await fakeTrade(overlay.page, 'trade')
  await overlay.boot({ patch: lines })
  await overlay.copyItem('items/rare-ring.txt')
  const win = overlay.page.locator('#price-window')
  await win.getByRole('button', { name: 'Search', exact: true }).waitFor()
  const box = win.getByRole('combobox', { name: 'Add a mod to search for' })
  await box.click()
  await box.fill('rarity')
  await expect(win.locator('[data-add-kind="explicit"]')).toBeVisible()
  await expect(win.locator('[data-add-kind="rune"]')).toHaveCount(0)
  // PoE 1 keeps its plain order: no "Not usually on this item".
  await expect(win.locator('[data-add-unusual]')).toHaveCount(0)
  await box.fill('iron rune')
  await expect(win.locator('[data-add-rune]')).toHaveCount(0)
  expect(overlay.errors).toEqual([])
})

// Explicit mods the item's kind doesn't roll go last, under "Not usually on
// this item" (Guy, 2026-12-22): a body armour's "fire" lists Fire Resistance
// first and a weapon's "Adds # to # Fire Damage" below. Nothing is hidden. A
// unique keeps the plain order.
test('PoE 2: Add a mod lists mods the item can roll first, the rest under Not usually on this item', async ({ overlay }) => {
  await fakeTrade(overlay.page, 'trade2')
  await overlay.boot({ game: 'poe2', patch: lines })
  await overlay.copyItem('poe2/ArmourHighValueRareItem.txt')
  const win = overlay.page.locator('#price-window')
  await win.getByRole('button', { name: 'Search', exact: true }).waitFor()
  const box = win.getByRole('combobox', { name: 'Add a mod to search for' })
  await box.click()
  await box.fill('fire')
  await win.locator('[data-add-kind="explicit"]').click()
  const sep = win.locator('[data-add-unusual]')
  await expect(sep).toHaveText('Not usually on this item')
  const options = win.getByRole('option')
  await expect(options.first()).not.toHaveAttribute('data-add-usual', 'no')
  await expect(win.locator('[data-add-usual="no"]').first()).toBeVisible()
  await overlay.snap('poe2 add a mod not usually on this item')
  // Picking a line from under the divider still adds it.
  await win.locator('[data-add-usual="no"]').first().click()
  await expect(win.locator('[data-added-mod]')).toHaveCount(1)

  await overlay.copyItem('poe2/SvalinnTowerShield.txt')
  await win.getByRole('button', { name: 'Search', exact: true }).waitFor()
  await box.click()
  await box.fill('fire')
  await expect(options.first()).toBeVisible()
  await expect(win.locator('[data-add-unusual]')).toHaveCount(0)
  expect(overlay.errors).toEqual([])
})
