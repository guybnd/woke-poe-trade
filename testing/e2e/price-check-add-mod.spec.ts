// "Add a mod": a search line under the stats adds any trade mod the item doesn't
// have. Adding, typing in it and Enter there never search: only Search does.
import type { Page } from '@playwright/test'
import { test, expect, pressSearch } from './harness'

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }

async function fakeTrade (page: Page) {
  await page.route('**/api/trade/search/**', (route) => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({ id: 'q', total: 0, result: [] })
  }))
}

test('an added mod waits for Search, then searches with the item', async ({ overlay }) => {
  await fakeTrade(overlay.page)
  const searches: any[] = []
  overlay.page.on('request', (req) => {
    if (req.url().includes('/api/trade/search/')) searches.push(req.postDataJSON())
  })
  await overlay.boot()
  await overlay.copyItem('items/rare-ring.txt')
  const panel = overlay.widget('price-check')
  await panel.getByRole('button', { name: 'Search', exact: true }).waitFor()
  const before = searches.length

  const box = panel.getByRole('combobox', { name: 'Add a mod to search for' })
  await box.click()
  await box.fill('rarity')
  // All by default: every kind of each match, pseudo first.
  await expect(panel.locator('[data-add-kind="all"]')).toHaveClass(/on/)
  await expect(panel.getByRole('option').nth(0)).toHaveText(/^#% increased Rarity of Items found\s*pseudo$/)
  await expect(panel.getByRole('option').nth(1)).toHaveText(/^#% increased Rarity of Items found\s*explicit$/)
  await overlay.snap('typing rarity')
  // Tab picks the next kind, Enter adds without searching.
  await box.press('Tab')
  await expect(panel.locator('[data-add-kind="pseudo"]')).toHaveClass(/on/)
  await box.press('Shift+Tab')
  await expect(panel.locator('[data-add-kind="all"]')).toHaveClass(/on/)
  await box.press('Enter')
  const row = panel.locator('[data-added-mod]')
  await expect(row).toHaveCount(1)
  await expect(row).toContainText('Rarity of Items found')
  // The new row's min has the focus.
  await overlay.page.keyboard.type('25')
  await expect(row.getByRole('spinbutton', { name: 'Min' })).toHaveValue('25')
  await overlay.page.waitForTimeout(500)
  expect(searches.length).toBe(before)
  await overlay.snap('added, waiting for Search')

  await pressSearch(panel)
  await expect.poll(() => searches.length).toBe(before + 1)
  const and = searches[before].query.stats[0]
  expect(and.filters).toContainEqual({ id: 'pseudo.pseudo_increased_rarity', value: { min: 25 }, disabled: false })
  // The item's own ticked stats are still there.
  expect(and.filters.length).toBeGreaterThan(1)

  // Unticking keeps it in the query, switched off; ✕ drops it.
  await row.getByRole('checkbox').click()
  await pressSearch(panel)
  await expect.poll(() => searches.length).toBe(before + 2)
  expect(searches[before + 1].query.stats[0].filters)
    .toContainEqual(expect.objectContaining({ id: 'pseudo.pseudo_increased_rarity', disabled: true }))
  await row.getByRole('button', { name: 'Remove' }).click()
  await expect(row).toHaveCount(0)
})

test('a new item drops the added mods', async ({ overlay }) => {
  await fakeTrade(overlay.page)
  await overlay.boot()
  await overlay.copyItem('items/rare-ring.txt')
  const panel = overlay.widget('price-check')
  const box = panel.getByRole('combobox', { name: 'Add a mod to search for' })
  await box.click()
  await box.fill('maximum life')
  await box.press('Enter')
  await expect(panel.locator('[data-added-mod]')).toHaveCount(1)
  await overlay.copyItem('items/rare-body-armour-es.txt')
  // The window shows the item class, not its name: wait for the ring's mods to go.
  await expect(panel.getByText(/Physical Damage to Attacks/)).toHaveCount(0)
  await expect(panel.getByRole('combobox', { name: 'Add a mod to search for' })).toBeVisible()
  await expect(panel.locator('[data-added-mod]')).toHaveCount(0)
})

// Groups like the trade site's: the first group is And, "+ group" adds one with its type
// menu open, each extra group has its own add line.
const GAMES = {
  poe1: { item: 'items/rare-ring.txt', api: '/api/trade/search/', boot: {} },
  poe2: { item: 'poe2/RareRingResLife.txt', api: '/api/trade2/search/', boot: { game: 'poe2' as const } }
}

for (const [game, g] of Object.entries(GAMES)) {
test(`${game}: added mods search as Count and Weighted sum v2 groups`, async ({ overlay }) => {
  const page = overlay.page
  const searches: any[] = []
  page.on('request', (req) => { if (req.url().includes(g.api)) searches.push(req.postDataJSON()) })
  await page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  await page.route(`**${g.api}**`, (route) => route.fulfill({
    contentType: 'application/json', headers: LIMITS, body: JSON.stringify({ id: 'q', total: 0, result: [] })
  }))
  await overlay.boot(g.boot)
  await overlay.copyItem(g.item)
  const panel = overlay.widget('price-check')
  await panel.getByRole('button', { name: 'Search', exact: true }).waitFor()

  const main = panel.getByRole('combobox', { name: 'Add a mod to search for' })
  await main.click()
  await main.fill('total to strength')
  await main.press('Enter')
  await expect(panel.locator('[data-added-mod]')).toHaveCount(1)

  // A second group, made a Count from its menu.
  await panel.locator('[data-add-group]').click()
  const second = panel.locator('[data-added-group]').nth(1)
  await second.locator('[data-type-option="count"]').click()
  await expect(second).toHaveAttribute('data-added-group', 'count')
  const inGroup = second.getByRole('combobox', { name: 'Add a mod to this group' })
  await inGroup.click()
  await inGroup.fill('total to dexterity')
  await inGroup.press('Enter')
  await inGroup.click()
  await inGroup.fill('total to intelligence')
  await inGroup.press('Enter')
  await expect(second.locator('[data-added-mod]')).toHaveCount(2)
  await second.locator('[data-group-min]').fill('2')
  await overlay.snap(`${game} count group`)

  await pressSearch(panel)
  await expect.poll(() => searches.length).toBeGreaterThan(0)
  let q = searches[searches.length - 1].query.stats
  expect(q[0].filters).toContainEqual(expect.objectContaining({ id: 'pseudo.pseudo_total_strength' }))
  const count = q.find((s: any) => s.type === 'count' && s.filters.some((f: any) => f.id === 'pseudo.pseudo_total_dexterity'))
  expect(count.value).toEqual({ min: 2 })
  expect(count.filters.map((f: any) => f.id)).toEqual(['pseudo.pseudo_total_dexterity', 'pseudo.pseudo_total_intelligence'])

  // Weighted sum v2: a × box per row and a total; signed out, it says it needs a sign-in.
  await second.locator('[data-group-type]').click()
  await second.locator('[data-type-option="weight2"]').click()
  await expect(second.locator('[data-weight]')).toHaveCount(2)
  await expect(second.locator('[data-weight-signin]')).toBeVisible()
  await second.locator('[data-group-min]').fill('60')
  await second.locator('[data-weight]').first().fill('2')
  await overlay.snap(`${game} weighted group`)
  const before = searches.length
  await pressSearch(panel)
  await expect.poll(() => searches.length).toBe(before + 1)
  q = searches[before].query.stats
  const w = q.find((s: any) => s.type === 'weight2')
  expect(w.value).toEqual({ min: 60 })
  expect(w.filters[0]).toMatchObject({ id: 'pseudo.pseudo_total_dexterity', value: { weight: 2 } })
  expect(w.filters[1]).toMatchObject({ id: 'pseudo.pseudo_total_intelligence', value: { weight: 1 } })

  // ✕ on the group drops it and its mods; the first group stays.
  await second.getByRole('button', { name: 'Remove group' }).click()
  await expect(panel.locator('[data-added-group]')).toHaveCount(1)
  await expect(panel.locator('[data-added-mod]')).toHaveCount(1)
})

test(`${game}: + group with nothing added opens the first group's menu, no empty And above it`, async ({ overlay }) => {
  await routeTrade(overlay, g)
  await overlay.boot(g.boot)
  await overlay.copyItem(g.item)
  const panel = overlay.widget('price-check')
  await panel.getByRole('button', { name: 'Search', exact: true }).waitFor()

  await panel.locator('[data-add-group]').click()
  await expect(panel.locator('[data-added-group]')).toHaveCount(1)
  await panel.locator('[data-type-option="count"]').click()
  await expect(panel.locator('[data-added-group]')).toHaveAttribute('data-added-group', 'count')

  // A second group now: the first (Count, empty) stays, it isn't an empty And.
  await panel.locator('[data-add-group]').click()
  await expect(panel.locator('[data-added-group]')).toHaveCount(2)
  await panel.locator('[data-added-group]').nth(1).locator('[data-type-option="not"]').click()
  await expect(panel.locator('[data-added-group]').nth(0)).toHaveAttribute('data-added-group', 'count')
  await expect(panel.locator('[data-added-group]').nth(1)).toHaveAttribute('data-added-group', 'not')
  // Each group has its own add line now, the first one too; the main line goes.
  await expect(panel.getByRole('combobox', { name: 'Add a mod to search for' })).toHaveCount(0)
  const firstLine = panel.locator('[data-added-group]').nth(0).getByRole('combobox', { name: 'Add a mod to this group' })
  await firstLine.click()
  await firstLine.fill('total to strength')
  await firstLine.press('Enter')
  await expect(panel.locator('[data-added-group]').nth(0).locator('[data-added-mod]')).toHaveCount(1)
  await overlay.snap(`${game} first group menu`)
})
}

async function routeTrade (overlay: any, g: { api: string }) {
  await overlay.page.route('**/api/trade2/data/leagues', (route: any) => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  await overlay.page.route(`**${g.api}**`, (route: any) => route.fulfill({
    contentType: 'application/json', headers: LIMITS, body: JSON.stringify({ id: 'q', total: 0, result: [] })
  }))
}

const BELT_POE2 = `Item Class: Belts
Rarity: Rare
Glyph Cord
Ornate Belt
--------
Requires: Level 60
--------
Item Level: 81
--------
{ Prefix Modifier "Bountiful" (Tier: 2) — Life }
+94(85-99) to maximum Life
{ Suffix Modifier "of the Volcano" (Tier: 1) — Elemental, Fire, Resistance }
+37(36-40)% to Fire Resistance`

// Mods the trade site searches by a choice: one line per choice.
test('poe2: a belt offers every "Legacy of ..." mod and searches the one picked', async ({ overlay }) => {
  const g = GAMES.poe2
  const searches: any[] = []
  overlay.page.on('request', (req) => { if (req.url().includes(g.api)) searches.push(req.postDataJSON()) })
  await routeTrade(overlay, g)
  await overlay.boot(g.boot)
  await overlay.copyItem(BELT_POE2)
  const panel = overlay.widget('price-check')
  await panel.getByRole('button', { name: 'Search', exact: true }).waitFor()

  const box = panel.getByRole('combobox', { name: 'Add a mod to search for' })
  await box.click()
  await box.fill('lega')
  // All 14, as mods a belt can have: only what follows them is "Not usually on this item".
  const legacies = panel.getByRole('option').filter({ hasText: /^Legacy of / })
  await expect(legacies).toHaveCount(14)
  await expect(panel.locator('[data-add-usual="no"]').filter({ hasText: /^Legacy of / })).toHaveCount(0)
  await expect(legacies.filter({ hasText: 'Ruby' })).toContainText('+60% to Fire Resistance, +5% to Maximum')
  await overlay.snap('typing lega on a belt')

  await box.fill('legacy ruby')
  await box.press('Enter')
  const row = panel.locator('[data-added-mod]')
  await expect(row).toContainText('Legacy of Ruby')
  await expect(row.getByRole('spinbutton', { name: 'Min' })).toHaveValue('1')
  // Its hover says what it grants.
  await row.getByText('Legacy of Ruby').hover()
  await expect(overlay.page.getByText('+60% to Fire Resistance, +5% to Maximum')).toBeVisible()
  await overlay.snap('Legacy of Ruby added')
  await pressSearch(panel)
  await expect.poll(() => searches.at(-1)?.query.stats[0].filters.map((f: any) => f.id) ?? []).toContain('explicit.stat_264262054|9')

  // Another Bloodvial mod, listed as usual too.
  await box.click()
  await box.fill('charm slot')
  await expect(panel.getByRole('option').first()).toContainText('Charm Slot')
  await expect(panel.getByRole('option').first()).not.toHaveAttribute('data-add-usual', 'no')
})

test('poe1: a Chronicle of Atzoatl offers temple rooms, a ring none', async ({ overlay }) => {
  const g = GAMES.poe1
  const searches: any[] = []
  overlay.page.on('request', (req) => { if (req.url().includes(g.api)) searches.push(req.postDataJSON()) })
  await routeTrade(overlay, g)
  await overlay.boot(g.boot)
  await overlay.copyItem(g.item)
  const panel = overlay.widget('price-check')
  await panel.getByRole('button', { name: 'Search', exact: true }).waitFor()
  const box = panel.getByRole('combobox', { name: 'Add a mod to search for' })
  await box.click()
  await box.fill('atlas of worlds')
  await expect(panel.getByText('No mod matches')).toBeVisible()

  await overlay.copyItem('items/chronicle-atzoatl.txt')
  await expect(panel.locator('[data-woke-temple]')).toBeVisible()
  await box.click()
  await box.fill('atlas of worlds')
  await expect(panel.getByRole('option')).toHaveText(/^Has Room: Atlas of Worlds \(Tier 3\)\s*pseudo$/)
  await overlay.snap('typing a room on a Chronicle')
  await box.press('Enter')
  await pressSearch(panel)
  await expect.poll(() => searches.at(-1)?.query.stats[0].filters ?? [])
    .toContainEqual(expect.objectContaining({ id: 'pseudo.pseudo_temple_cartography_room_3', value: expect.objectContaining({ option: 1 }) }))
})
