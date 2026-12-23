// The rarity chip on gear: Any / Normal / Magic / Rare. A rare body armour can search
// magic bases with its mods (to craft or recombine), and the chip turns amber
// when Magic can't match the ticked prefixes and suffixes.
import type { Page } from '@playwright/test'
import { test, expect, pressSearch, pressButton } from './harness'
import { poe2Item, routePoe2 } from './poe2-world'

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }

async function fakeTrade (page: Page) {
  await page.route('**/api/trade/search/**', (route) => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({ id: 'q', total: 0, result: [] })
  }))
}

test('rare armour: the rarity chip searches magic, then rare, then any', async ({ overlay }) => {
  await fakeTrade(overlay.page)
  const searches: any[] = []
  overlay.page.on('request', (req) => {
    if (req.url().includes('/api/trade/search/')) searches.push(req.postDataJSON())
  })
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-es.txt')
  const panel = overlay.widget('price-check')
  const chip = panel.locator('[data-rarity-chip]')
  const search = panel.getByRole('button', { name: 'Search', exact: true })
  const rarity = () => searches.at(-1)?.query.filters.type_filters?.filters.rarity?.option

  await expect(chip.locator('span.shown')).toHaveText('Any')
  await expect(chip).toHaveAttribute('title', /Rarity filter: searching any non-unique item/)
  await pressButton(search)
  await expect.poll(rarity).toBe('nonunique')

  // Guy's pick C1: Normal on a rare searches its base as a white: mods off, item level on.
  await chip.click()
  await expect(chip.locator('span.shown')).toHaveText('Normal')
  await overlay.snap('rare armour as a white base')
  // The title takes the searched rarity's colour (Guy, 21 Dec).
  const title = panel.locator('.filter-name-label').first()
  await expect(title).toHaveAttribute('data-rarity', 'Normal')
  await pressButton(search)
  await expect.poll(rarity).toBe('normal')
  const asWhite = searches.at(-1)
  expect(asWhite.query.stats.flatMap((g: any) => g.filters.filter((f: any) => !f.disabled))).toEqual([])
  expect(asWhite.query.filters.misc_filters?.filters.ilvl?.min).toBe(86)

  await chip.click()
  await expect(chip.locator('span.shown')).toHaveText('Magic')
  await expect(chip).toHaveAttribute('data-step', 'magic')
  await expect(title).toHaveAttribute('data-rarity', 'Magic')
  await overlay.snap('rarity chip on magic')
  const before = searches.length
  await pressButton(search)
  await expect.poll(() => searches.length).toBe(before + 1)
  expect(rarity()).toBe('magic')
  // Stepping on from Normal puts the rare's own ticks back.
  expect(searches.at(-1).query.stats.flatMap((g: any) => g.filters.filter((f: any) => !f.disabled)).length).toBeGreaterThan(0)

  await chip.click()
  await expect(chip.locator('span.shown')).toHaveText('Rare')
  await pressButton(search)
  await expect.poll(rarity).toBe('rare')

  await chip.click()
  await expect(chip.locator('span.shown')).toHaveText('Any')
})

test('rare armour: Magic with two prefixes ticked turns the chip amber', async ({ overlay }) => {
  await fakeTrade(overlay.page)
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-es.txt')
  const panel = overlay.widget('price-check')
  const chip = panel.locator('[data-rarity-chip]')
  await chip.click()
  await expect(chip.locator('span.shown')).toHaveText('Normal')
  await chip.click()
  await expect(chip.locator('span.shown')).toHaveText('Magic')
  // Life and Stun and Block Recovery are two prefixes: tick both if they're off.
  for (const text of ['total maximum Life', 'Stun and Block Recovery']) {
    const row = panel.locator('[data-stat-row]').filter({ hasText: text }).first()
    await expect(row).toBeVisible()
    const box = row.locator('.w-pc-check').first()
    if (await box.locator('.fa-square').count()) await box.click()
  }
  await expect(chip).toHaveClass(/clash/)
  await expect(chip).toHaveAttribute('title', /2 prefixes are ticked/)
  await overlay.snap('rarity chip clash')
})

test('uniques have no rarity chip', async ({ overlay }) => {
  await fakeTrade(overlay.page)
  await overlay.boot()
  await overlay.copyItem('items/unique-kaoms-heart.txt')
  const panel = overlay.widget('price-check')
  await expect(panel.getByText(/Kaom/).first()).toBeVisible()
  await expect(panel.locator('[data-rarity-chip]')).toHaveCount(0)
})

// Guy's pick B (2026-12-21): a white base opens on Normal, and when few whites
// are listed one click searches any rarity.
test('white base: opens on Normal, few whites offers any rarity', async ({ overlay }) => {
  await fakeTrade(overlay.page)
  const searches: any[] = []
  overlay.page.on('request', (req) => {
    if (req.url().includes('/api/trade/search/')) searches.push(req.postDataJSON())
  })
  await overlay.boot()
  await overlay.copyItem('items/normal-glorious-plate.txt')
  const panel = overlay.widget('price-check')
  const chip = panel.locator('[data-rarity-chip]')
  const rarity = () => searches.at(-1)?.query.filters.type_filters?.filters.rarity?.option
  await expect(chip.locator('span.shown')).toHaveText('Normal')
  await expect(chip).toHaveAttribute('data-step', 'normal')
  const search = panel.getByRole('button', { name: 'Search', exact: true })
  if (!searches.length) await pressButton(search)
  await expect.poll(rarity).toBe('normal')
  const nudge = panel.locator('[data-few-whites]')
  await expect(nudge).toContainText('No white Glorious Plate listed')
  await overlay.snap('white base few whites')
  const before = searches.length
  await nudge.locator('[data-search-any-rarity]').click()
  await expect.poll(() => searches.length).toBe(before + 1)
  expect(rarity()).toBe('nonunique')
  await expect(chip.locator('span.shown')).toHaveText('Any')
  await expect(nudge).toHaveCount(0)
})

test('PoE 2 white base: opens on Normal, one white listed offers any rarity', async ({ overlay }) => {
  const trade = await routePoe2(overlay, { listings: [{ amount: 2, currency: 'exalted' }] })
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem(poe2Item('NormalItem'))
  const panel = overlay.widget('price-check')
  const chip = panel.locator('[data-rarity-chip]')
  const rarity = () => trade.searches.at(-1)?.body.query.filters.type_filters?.filters.rarity?.option
  await expect(chip.locator('span.shown')).toHaveText('Normal')
  const search = panel.getByRole('button', { name: 'Search', exact: true })
  if (!trade.searches.length) await pressButton(search)
  await expect.poll(rarity).toBe('normal')
  const nudge = panel.locator('[data-few-whites]')
  await expect(nudge).toContainText(/Only 1 white (Superior )?Divine Crown listed\./)
  await overlay.snap('poe2 white base few whites')
  const before = trade.searches.length
  await nudge.locator('[data-search-any-rarity]').click()
  await expect.poll(() => trade.searches.length).toBe(before + 1)
  expect(rarity()).toBe('nonunique')
})

// Guy, 22 Dec: "searching tablets, I can't search a normal rarity". Tablets,
// waystones, charms, relics, flasks and maps get the chip too.
test('PoE 2 normal tablet: the chip opens on Normal and steps to Magic, Rare, Any', async ({ overlay }) => {
  const trade = await routePoe2(overlay, { listings: [{ amount: 2, currency: 'exalted' }, { amount: 3, currency: 'exalted' }, { amount: 4, currency: 'exalted' }] })
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem(poe2Item('TabletNormal'))
  const panel = overlay.widget('price-check')
  const chip = panel.locator('[data-rarity-chip]')
  const rarity = () => trade.searches.at(-1)?.body.query.filters.type_filters?.filters.rarity?.option
  await expect(chip.locator('span.shown')).toHaveText('Normal')
  await expect(chip).toHaveAttribute('title', /Click to change: Any, Normal, Magic, Rare\./)
  const search = panel.getByRole('button', { name: 'Search', exact: true })
  if (!trade.searches.length) await pressButton(search)
  await expect.poll(rarity).toBe('normal')
  await overlay.snap('poe2 normal tablet rarity chip')
  await chip.click()
  await expect(chip.locator('span.shown')).toHaveText('Magic')
  const before = trade.searches.length
  await pressButton(search)
  await expect.poll(() => trade.searches.length).toBe(before + 1)
  expect(rarity()).toBe('magic')
})

test('PoE 2 charm: the chip skips Rare (charms are never rare)', async ({ overlay }) => {
  await routePoe2(overlay, { listings: [{ amount: 2, currency: 'exalted' }] })
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem(poe2Item('CharmQuality'))
  const chip = overlay.widget('price-check').locator('[data-rarity-chip]')
  await expect(chip.locator('span.shown')).toHaveText('Any')
  await chip.click()
  await expect(chip.locator('span.shown')).toHaveText('Normal')
  await chip.click()
  await expect(chip.locator('span.shown')).toHaveText('Magic')
  await chip.click()
  await expect(chip.locator('span.shown')).toHaveText('Any')
})

test('PoE 1 rare map: the chip is there and searches Normal', async ({ overlay }) => {
  await fakeTrade(overlay.page)
  const searches: any[] = []
  overlay.page.on('request', (req) => {
    if (req.url().includes('/api/trade/search/')) searches.push(req.postDataJSON())
  })
  await overlay.boot()
  await overlay.copyItem('items/map-rare-t16.txt')
  const panel = overlay.widget('price-check')
  const chip = panel.locator('[data-rarity-chip]')
  await expect(chip.locator('span.shown')).toHaveText('Any')
  await chip.click()
  await expect(chip.locator('span.shown')).toHaveText('Normal')
  await overlay.snap('poe1 map rarity chip')
  const before = searches.length
  await pressSearch(panel)
  await expect.poll(() => searches.length).toBeGreaterThan(before)
  expect(searches.at(-1)?.query.filters.type_filters?.filters.rarity?.option).toBe('normal')
})
