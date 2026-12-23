// Tooltip picks (Guy, 20 Dec): with Alt held, a listing's defence and damage
// numbers break down into base, flat, increased and quality; two kept
// tooltips dropped together compare, the lines the other lacks lit. Both games.
import { readFileSync } from 'fs'
import type { Locator, Page } from '@playwright/test'
import { test, expect, pressSearch, pressButton } from './harness'
import type { Overlay } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })
const SLOW = { timeout: 20_000 }

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
const ITEMS: unknown[] = JSON.parse(readFileSync(new URL('../fixtures/trade/listing-tiers.json', import.meta.url), 'utf-8'))

async function fakeTrade (page: Page) {
  await page.route('**/api/trade/search/**', route => route.fulfill({
    contentType: 'application/json', headers: LIMITS,
    body: JSON.stringify({ id: 'q', total: ITEMS.length, result: ITEMS.map((_, i) => `r${i}`) })
  }))
  await page.route('**/api/trade/fetch/**', route => route.fulfill({
    contentType: 'application/json', headers: LIMITS,
    body: JSON.stringify({
      result: ITEMS.map((item, i) => ({
        id: `r${i}`, item,
        listing: { indexed: new Date().toISOString(), fee: 1, price: { amount: 30 + i, currency: 'chaos' }, account: { name: `seller${i}`, lastCharacterName: `char${i}` } }
      }))
    })
  }))
}

// Holds Alt over a listing row, then points at a number line in its tooltip.
async function breakdownOf (overlay: Overlay, row: Locator, label: string): Promise<Locator> {
  const tip = overlay.page.locator('[role="tooltip"]:not([data-keyword-tip])').first()
  await row.hover()
  await expect(tip).toContainText(label, SLOW)
  await overlay.page.keyboard.down('Alt')
  await expect(tip).toHaveAttribute('data-tip-pinned', 'true')
  const line = tip.locator('section div').filter({ hasText: new RegExp(`^${label}:`) }).first()
  await line.hover()
  const box = tip.locator('[data-tip-breakdown]')
  await expect(box).toBeVisible()
  return box
}

test('PoE 1: Alt over a listing number shows how it is made', async ({ overlay }) => {
  await fakeTrade(overlay.page)
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-es.txt')
  const panel = overlay.widget('price-check')
  await pressSearch(panel)
  const rows = panel.locator('.w-pc-table tbody tr')
  await expect(rows.nth(1)).toBeVisible(SLOW)
  // Mind Thirst (no quality): Physical Damage 158-304 from 53-98, added and increased.
  const box = await breakdownOf(overlay, rows.nth(1), 'Physical Damage')
  await expect(box).toContainText('Base')
  await expect(box).toContainText('Increased')
  await expect(box.locator('div').last()).toContainText('158-304')
  await overlay.snap('poe1 breakdown physical damage')
  await overlay.page.keyboard.up('Alt')
  expect(overlay.errors).toEqual([])
})

// Morior Invictus as live trade2 lists it, 20 Dec: 281% and Q20 on a 182 Armour base.
const MORIOR = {
  name: 'Morior Invictus', typeLine: 'Grand Regalia', baseType: 'Grand Regalia', rarity: 'Unique', frameType: 3, identified: true,
  properties: [
    { name: '[Quality]', values: [['+20%', 1]], displayMode: 0, type: 6 },
    { name: '[Armour]', values: [['832', 1]], displayMode: 0, type: 16 },
    { name: '[Evasion|Evasion Rating]', values: [['754', 1]], displayMode: 0, type: 17 },
    { name: '[EnergyShield|Energy Shield]', values: [['229', 1]], displayMode: 0, type: 18 }
  ],
  explicitMods: ['281% increased [Armour|Armour], [Evasion|Evasion] and [EnergyShield|Energy Shield]', '+61 to maximum Life per Socket filled']
}

test('PoE 2: Alt over Morior Invictus Armour works back to its 182 base', async ({ overlay }) => {
  const trade = await routePoe2(overlay, { listings: [{ amount: 3, currency: 'exalted', item: MORIOR }, { amount: 4, currency: 'exalted', item: MORIOR }] })
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('MoriorInvictus'))
  const panel = overlay.widget('price-check')
  const search = panel.getByRole('button', { name: 'Search', exact: true })
  await expect(search.or(panel.locator('[data-listing-count]')).first()).toBeVisible(SLOW)
  if (await search.isVisible()) await pressButton(search)
  await expect.poll(() => trade.fetches.length, SLOW).toBeGreaterThan(0)
  const rows = panel.locator('.w-pc-table tbody tr:not(.w-pc-yours)')
  await expect(rows.first()).toBeVisible(SLOW)
  const box = await breakdownOf(overlay, rows.first(), 'Armour')
  await expect(box).toContainText('182')
  await expect(box).toContainText('+281%')
  await expect(box).toContainText('+20%')
  await expect(box.locator('div').last()).toContainText('832')
  await overlay.snap('poe2 breakdown morior armour')
  await overlay.page.keyboard.up('Alt')
  expect(overlay.errors).toEqual([])
})

// ---- compare: drop one kept tooltip on another ----

async function palette (overlay: Overlay, game: 'poe1' | 'poe2') {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game, widgets: [] })
  const panel = overlay.widget('woke-search')
  const box = panel.getByRole('textbox', { name: 'Search', exact: true })
  await expect(async () => {
    if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
    await expect(box).toBeFocused({ timeout: 1000 })
  }).toPass({ timeout: 15_000 })
  await overlay.searchReady(game)
  return { panel, box }
}

const live = (overlay: Overlay) => overlay.page.locator('[role="tooltip"]:not([data-keyword-tip]):not([data-tip-parked])')

// Hovers a result row by name, holds Alt and drags the tooltip off by its name.
async function keep (overlay: Overlay, panel: Locator, box: Locator, query: string, name: string, to: { x: number, y: number }) {
  const tip = live(overlay).filter({ hasText: name }).first()
  await expect(async () => {
    await box.fill(query)
    await panel.getByRole('button', { name: new RegExp(`^${name}`) }).first().hover({ timeout: 1000 })
    await expect(tip).toBeVisible({ timeout: 2000 })
  }).toPass(SLOW)
  await overlay.page.keyboard.down('Alt')
  const hb = (await tip.locator('header').first().boundingBox())!
  await overlay.page.mouse.move(hb.x + 20, hb.y + hb.height / 2)
  await overlay.page.mouse.down()
  await overlay.page.mouse.move(hb.x + 60, hb.y + 20, { steps: 3 })
  await overlay.page.mouse.move(to.x, to.y, { steps: 6 })
  await overlay.page.mouse.up()
  await overlay.page.keyboard.up('Alt')
}

async function compares (overlay: Overlay, game: 'poe1' | 'poe2', a: string, b: string) {
  const { panel, box } = await palette(overlay, game)
  await keep(overlay, panel, box, a.toLowerCase(), a, { x: 300, y: 760 })
  await keep(overlay, panel, box, b.toLowerCase(), b, { x: 1300, y: 760 })
  const kept = overlay.page.locator('[data-tip-parked]')
  await expect(kept).toHaveCount(2)
  // Drag B by its name onto A: they snap side by side and compare.
  const kb = kept.filter({ hasText: b })
  const ka = kept.filter({ hasText: a })
  const hb = (await kb.locator('header').first().boundingBox())!
  const ab = (await ka.boundingBox())!
  await overlay.page.mouse.move(hb.x + 20, hb.y + hb.height / 2)
  await overlay.page.mouse.down()
  await overlay.page.mouse.move(ab.x + ab.width / 2, ab.y + 30, { steps: 8 })
  await overlay.page.mouse.up()
  await expect(kept.filter({ has: overlay.page.locator('[data-tip-diff]') })).toHaveCount(2)
  await expect(ka).toHaveAttribute('data-tip-pair')
  const a2 = (await ka.boundingBox())!
  const b2 = (await kb.boundingBox())!
  expect(Math.abs(b2.y - a2.y)).toBeLessThan(3)
  expect(Math.abs(b2.x - (a2.x + a2.width)) < 3 || Math.abs(b2.x + b2.width - a2.x) < 3).toBe(true)
  await overlay.snap(`${game} two kept tooltips compared`)
  // Dragging one away splits them.
  const hb2 = (await kb.locator('header').first().boundingBox())!
  await overlay.page.mouse.move(hb2.x + 20, hb2.y + hb2.height / 2)
  await overlay.page.mouse.down()
  await overlay.page.mouse.move(hb2.x + 20, hb2.y + 300, { steps: 6 })
  await overlay.page.mouse.up()
  await expect(overlay.page.locator('[data-tip-diff]')).toHaveCount(0)
  // The pin button keeps one over the game.
  await ka.locator('[data-tip-over-game-btn]').click()
  await expect(ka).toHaveAttribute('data-tip-over-game', 'true')
  expect(overlay.errors).toEqual([])
}

test('PoE 1: two kept tooltips dropped together compare', async ({ overlay }) => {
  await compares(overlay, 'poe1', 'Orb of Alchemy', 'Divine Orb')
})

test('PoE 2: two kept tooltips dropped together compare', async ({ overlay }) => {
  await compares(overlay, 'poe2', 'Orb of Alchemy', 'Orb of Annulment')
})
