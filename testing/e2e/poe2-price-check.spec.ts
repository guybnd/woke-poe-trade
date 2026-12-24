// The price check in PoE 2: listings, bulk, mod filters, the instant card and
// the window, with real PoE 2 items (fixtures/poe2), poe.ninja's PoE 2 replies
// (fixtures/poe2-ninja: 1 div = 404.3 ex = 14.05 c) and the PoE 2 trade site
// (/api/trade2, the "poe2" realm in the path).
import type { Locator } from '@playwright/test'
import { test, expect } from './harness'
import { ANNUL, DIVINE, POE2_LEAGUE, catchOpens, poe2Item, poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

const SLOW = { timeout: 20_000 }
const RING = poe2Item('RareRingResLife')

// A rare waits for Search unless the check searches by itself.
async function search (panel: Locator) {
  const button = panel.getByRole('button', { name: 'Search', exact: true })
  // The window shows before its item does: wait for Search, or for results if it searched by itself.
  await expect(button.or(panel.locator('[data-listing-count]')).first()).toBeVisible(SLOW)
  if (await button.isVisible()) await button.click()
}

type Stat = { id: string, disabled?: boolean, value?: { min?: number, max?: number } }
const statsOf = (body: { query: { stats?: Array<{ filters: Stat[] }> } }): Stat[] => (body.query.stats ?? []).flatMap(g => g.filters)

test('listings: a PoE 2 rare is searched on the PoE 2 trade site and its listings priced in exalts', async ({ overlay }) => {
  const trade = await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(RING)
  const panel = overlay.widget('price-check')
  // PoE 2 has pseudo totals too: life, mana and resistances read as totals.
  await expect(panel).toContainText('total maximum Life', SLOW)
  // A real click, always: most specs press Search without the mouse (pressSearch).
  await overlay.page.mouse.move(2, 2)
  await panel.getByRole('button', { name: 'Search', exact: true }).click()
  await expect.poll(() => trade.searches.length, SLOW).toBeGreaterThan(0)
  expect(trade.searches[0].url).toContain(`/api/trade2/search/poe2/${encodeURIComponent(POE2_LEAGUE)}`)
  // PoE 2's filter groups: item level sits under type filters there.
  expect(trade.searches[0].body.query.filters?.misc_filters?.filters?.ilvl).toBeUndefined()
  await expect.poll(() => trade.fetches.length, SLOW).toBeGreaterThan(0)
  const rows = panel.locator('.w-pc-table tbody tr:not(.w-pc-yours)')
  await expect(rows).toHaveCount(5, SLOW)
  await expect(panel.locator('[data-listing-count]')).toHaveAttribute('data-found', '5')
  // The cheapest first, in exalts; the divine listing last.
  await expect(rows.first()).toContainText('3')
  await expect(rows.first().locator('img[alt="exalted"]').first()).toBeVisible()
  await expect(rows.last().locator('img[alt="divine"]').first()).toBeVisible()
  await overlay.snap('poe2 price check listings')
})

test('mod filters: a PoE 2 rare\'s mods search by their own stat ids, and an unticked one drops out', async ({ overlay }) => {
  const trade = await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(RING)
  const panel = overlay.widget('price-check')
  const life = panel.locator('[data-stat-row]', { hasText: 'total maximum Life' }).first()
  await expect(life).toBeVisible(SLOW)
  for (const text of ['total maximum Mana', 'total Elemental Resistance', 'increased Rarity of Items found']) {
    await expect(panel.locator('[data-stat-row]', { hasText: text }).first()).toBeVisible()
  }
  await search(panel)
  await expect.poll(() => trade.searches.length, SLOW).toBeGreaterThan(0)
  const first = statsOf(trade.searches[trade.searches.length - 1].body)
  const on = (stats: Stat[]) => stats.filter(s => !s.disabled)
  expect(on(first).length).toBeGreaterThan(0)
  // Ids PoE 2's trade site knows: its pseudo totals and stat_ ids.
  for (const s of first) expect(s.id).toMatch(/^(pseudo\.pseudo_[a-z_]+|(explicit|implicit|rune|enchant|fractured|desecrated|sanctum|skill)\.stat_\d+(\|\d+)?)$/)
  const lifeId = first.find(s => s.id === 'pseudo.pseudo_total_life')
  expect(lifeId?.disabled ?? false).toBe(false)
  expect(lifeId?.value?.min).toBeGreaterThan(0)

  const before = trade.searches.length
  await life.locator('.w-pc-modtext').click()
  await search(panel)
  await expect.poll(() => trade.searches.length, SLOW).toBeGreaterThan(before)
  const after = statsOf(trade.searches[trade.searches.length - 1].body)
  expect(on(after).some(s => s.id === 'pseudo.pseudo_total_life')).toBe(false)
  expect(on(after).length).toBe(on(first).length - 1)
  await overlay.snap('poe2 price check mod filters')
})

test('instant card: a PoE 2 Divine Orb shows poe.ninja\'s price in exalts, with no search', async ({ overlay }) => {
  const trade = await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  const card = overlay.page.getByTestId('instant-ninja-card')
  // Pressed before the prices are in, the check opens the window: again until the card shows.
  await expect(async () => {
    await overlay.copyItem(DIVINE)
    await expect(card).toBeVisible({ timeout: 1500 })
  }).toPass({ timeout: 30_000 })
  const asked = trade.searches.length + trade.exchanges.length
  await expect(card).toContainText('Divine Orb')
  await expect(card.getByTestId('instant-ninja-price')).toContainText('404')
  // A retry above can land as "the key again" (a live check) under load: count from the card on.
  expect(trade.searches.length + trade.exchanges.length).toBe(asked)
  await overlay.snap('poe2 instant card divine')
})

test('bulk: Space on the card asks PoE 2\'s Currency Exchange, exalts first', async ({ overlay }) => {
  const trade = await routePoe2(overlay, {
    offers: [
      { pay: 'exalted', amount: 12, stock: 40 },
      { pay: 'exalted', amount: 13, stock: 9 },
      { pay: 'exalted', amount: 15, stock: 120 },
      { pay: 'divine', amount: 1, stock: 3 }
    ]
  })
  await overlay.boot({ game: 'poe2', patch: poe2League })
  const card = overlay.page.getByTestId('instant-ninja-card')
  await expect(async () => {
    await overlay.copyItem(ANNUL)
    await expect(card).toBeVisible({ timeout: 1500 })
  }).toPass({ timeout: 30_000 })
  await overlay.page.keyboard.press('Space')
  await expect(card).toHaveCount(0)
  const panel = overlay.widget('price-check')
  await expect(panel.getByTestId('bulk-each').first()).toHaveText('12', SLOW)
  await expect(panel.getByTestId('bulk-each').first().locator('img')).toHaveAttribute('alt', /exalt/)
  expect(trade.exchanges[0].url).toContain(`/api/trade2/exchange/poe2/${encodeURIComponent(POE2_LEAGUE)}`)
  expect(trade.exchanges[0].body.query.want).toEqual(['annul'])
  expect(trade.exchanges[0].body.query.have[0]).toBe('exalted')
  // Three sellers online: no "too few" line.
  await expect(panel.locator('[data-bulk-thin]')).toHaveCount(0)
  await overlay.snap('poe2 price check bulk')
})

// The trade site's PoE 2 bulk exchange is nearly empty (one AFK seller of
// Divine Orbs on 2 Dec 2026): the list says too few to trust.
test('bulk: one seller online says too few to trust', async ({ overlay }) => {
  await routePoe2(overlay, { offers: [{ pay: 'exalted', amount: 12, stock: 40 }] })
  await overlay.boot({ game: 'poe2', patch: poe2League })
  const card = overlay.page.getByTestId('instant-ninja-card')
  await expect(async () => {
    await overlay.copyItem(ANNUL)
    await expect(card).toBeVisible({ timeout: 1500 })
  }).toPass({ timeout: 30_000 })
  await overlay.page.keyboard.press('Space')
  const panel = overlay.widget('price-check')
  await expect(panel.getByTestId('bulk-each').first()).toHaveText('12', SLOW)
  await expect(panel.locator('[data-bulk-thin]')).toContainText('Only 1 seller online', SLOW)
  await expect(panel.locator('[data-bulk-thin]')).toContainText("too few to trust")
  await overlay.snap('poe2 price check bulk thin')
})

test('window: a PoE 2 check reads a divine in exalts, and its trade page is PoE 2\'s', async ({ overlay }) => {
  await routePoe2(overlay)
  const opened = await catchOpens(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(RING)
  const panel = overlay.widget('price-check')
  const win = overlay.page.locator('#price-window')
  await expect(win).toBeVisible(SLOW)
  // The title bar names the PoE 2 league (one word, the whole name on hover), and a divine in exalts.
  await expect(win.locator('[data-price-title-text]')).toHaveAttribute('title', POE2_LEAGUE, SLOW)
  await expect(win.getByTestId('price-window-div-rate')).toHaveText('=404 ex', SLOW)
  await search(panel)
  await expect(panel.locator('.w-pc-table tbody tr:not(.w-pc-yours)')).toHaveCount(5, SLOW)
  await panel.locator('button:has(.fa-external-link-alt)').first().click()
  await expect.poll(opened).toHaveLength(1)
  const url = new URL((await opened())[0])
  expect(url.pathname.startsWith(`/trade2/search/poe2/${encodeURIComponent(POE2_LEAGUE)}`)).toBe(true)
  await overlay.snap('poe2 price check window')
})

// PoE 2's own rows (Augmentable Sockets, Spirit, Gem Sockets) have no app string:
// they read their own words, never the raw key "ITEM.RUNE_SOCKETS". Augmentable
// sockets are the Sockets box by iLvl.
test('rows: a PoE 2 bow with three augment sockets shows a Sockets box, not its raw key', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('BowThreeAugments'))
  const panel = overlay.widget('price-check')
  const box = panel.locator('[data-socket-box]')
  await expect(box.locator('input')).toHaveValue('3', SLOW)
  await expect(box).toHaveAttribute('title', /Augmentable sockets/)
  const text = await panel.evaluate(el => el.textContent ?? '')
  expect(text).not.toMatch(/item\.(rune_sockets|gem_sockets|spirit)/i)
  await overlay.snap('poe2 augmentable sockets row')
  expect(overlay.errors).toEqual([])
})

// PoE 2 gems can take a level from corruption, which the trade site counts into
// Gem Level and can't filter on. Each listing shows that part: "20 +1" is 19 + 1.
test('gems: a listing\'s level from corruption shows beside its level', async ({ overlay }) => {
  const props = (level: string, fromGem?: number) => [
    { name: 'Level', values: [[level, fromGem ? 1 : 0]], type: 5, displayMode: 0 },
    ...(fromGem ? [
      { name: '', values: [[`${fromGem} Levels from Gem`, 0]], displayMode: 0 },
      { name: '', values: [['+1 Level from Corruption', 1]], displayMode: 0 }
    ] : []),
    { name: '[Quality]', values: [['+20%', 1]], type: 6, displayMode: 0 }
  ]
  const gem = (level: string, fromGem?: number) => ({ typeLine: 'Falling Thunder', baseType: 'Falling Thunder', frameType: 4, corrupted: true, properties: props(level, fromGem) })
  const trade = await routePoe2(overlay, {
    listings: [
      { amount: 3, currency: 'exalted', item: gem('20', 19) },
      { amount: 5, currency: 'exalted', item: gem('20 (Max)') }
    ]
  })
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('CorruptedLevelGem'))
  const panel = overlay.widget('price-check')
  await search(panel)
  await expect.poll(() => trade.fetches.length, SLOW).toBeGreaterThan(0)
  // The search asks for the total level: the site counts corruption in.
  expect(trade.searches[0].body.query.filters?.misc_filters?.filters?.gem_level).toEqual({ min: 19 })
  const rows = panel.locator('.w-pc-table tbody tr:not(.w-pc-yours)')
  await expect(rows).toHaveCount(2, SLOW)
  const mark = rows.first().locator('[data-corrupt-level]')
  await expect(mark).toHaveText('+1')
  await expect(mark).toHaveAttribute('title', '19 from the gem, +1 from corruption')
  await expect(rows.last().locator('[data-corrupt-level]')).toHaveCount(0)
  await overlay.snap('poe2 gem level from corruption')
})

// Gear to craft on can be searched as a base, a rare waystone as one of many.
test('a fractured bow switches to Base item, a rare waystone to Bulk', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  const panel = overlay.widget('price-check')
  const tabs = panel.locator('[data-trade-presets]')
  await overlay.copyItem(poe2Item('FracturedItem'))
  await expect(tabs.getByRole('button')).toHaveText(['Pseudo', 'Base item'], SLOW)
  await tabs.getByText('Base item', { exact: true }).click()
  await expect(tabs.getByRole('button', { name: 'Base item' })).toHaveAttribute('aria-pressed', 'true')
  const rows = panel.locator('[data-stat-row]')
  await expect(rows.filter({ hasText: 'Onslaught' })).toHaveCount(0)
  await expect(rows.first()).toBeVisible()
  await overlay.snap('poe2 preset switch, base item')
  await overlay.copyItem(poe2Item('RareMap'))
  await expect(tabs.getByRole('button')).toHaveText(['Pseudo', 'Bulk'], SLOW)
  await tabs.getByText('Bulk', { exact: true }).click()
  await expect(tabs.getByRole('button', { name: 'Bulk' })).toHaveAttribute('aria-pressed', 'true')
  await overlay.snap('poe2 preset switch, bulk')
  expect(overlay.errors).toEqual([])
})
