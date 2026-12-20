// A gem's other versions under its name: poe.ninja prices at once, folded to
// one line, and a trade search only for the row that is clicked.
import type { Page } from '@playwright/test'
import { test, expect, fixtureText } from './harness'

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }

const GEM = `Item Class: Skill Gems
Rarity: Gem
Eye of Winter of Transience
--------
Projectile, Spell, Cold, Duration
Level: 21 (Max)
Cost: 20 Mana
Cast Time: 0.70 sec
Quality: +20% (augmented)
--------
Requirements:
Level: 72
Int: 155
--------
Fires a projectile.
--------
Experience: 1/1
--------
Place into an item socket of the right colour to gain this skill. Right click to remove from a socket.
--------
Corrupted`

// Real poe.ninja prices for this gem on 2026-11-16.
const VERSIONS: Array<[string, number]> = [
  ['21/23c', 155], ['21/20c', 90], ['21c', 30], ['20/20', 25], ['20/20c', 20], ['1/20', 10], ['1', 3]
]

// The window, not the gem's instant card by the item (gem-instant-card.spec.ts).
const windowOnly = (config: any) => { // eslint-disable-line @typescript-eslint/no-explicit-any
  config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check').wokeNinjaInstant = false
}

async function fakeMarket (page: Page) {
  const searches: string[] = []
  await page.route('**/dense/overviews**', (route) => {
    const data = JSON.parse(fixtureText('http/poe.ninja/poe1/api/economy/current/dense/overviews.json'))
    const gems = data.itemOverviews.find((o: { type: string }) => o.type === 'SkillGem')
    gems.lines.push(...VERSIONS.map(([variant, chaos]) =>
      ({ name: 'Eye of Winter of Transience', variant, chaos, graph: [0, 0, 0, 0, 0, 0, 0] })))
    return route.fulfill({ contentType: 'application/json', body: JSON.stringify(data) })
  })
  await page.route('**/api/trade/search/**', (route) => {
    searches.push(route.request().postData() ?? '')
    return route.fulfill({
      contentType: 'application/json',
      headers: LIMITS,
      body: JSON.stringify({ id: 'q', total: 31, result: ['r0', 'r1', 'r2'] })
    })
  })
  await page.route('**/api/trade/fetch/**', (route) => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({
      result: route.request().url().split('/fetch/')[1].split('?')[0].split(',').map((id, i) => ({
        id,
        item: { frameType: 4, name: '', typeLine: 'Eye of Winter of Transience', corrupted: false },
        listing: {
          indexed: new Date().toISOString(),
          fee: 1,
          price: { amount: 22 + i, currency: 'chaos' },
          account: { name: `seller${id}`, lastCharacterName: `char${id}` }
        }
      }))
    })
  }))
  return searches
}

test('a gem lists its other versions with poe.ninja prices and searches one only on a click', async ({ overlay }) => {
  const searches = await fakeMarket(overlay.page)
  await overlay.boot({ patch: windowOnly })
  await overlay.copyItem(GEM)
  const panel = overlay.widget('price-check')
  const fold = panel.getByRole('button', { name: /7 versions/ })
  await expect(fold).toBeVisible()
  // Open from the start: poe.ninja prices for every version, nothing searched.
  const table = panel.locator('[data-gem-versions]')
  // One row per level/quality, clean and corrupted prices side by side.
  const row = table.locator('[data-version-row="20/20"]')
  const cell = table.locator('[data-version="20/20"]')
  await expect(table.getByRole('row')).toHaveCount(7)
  await expect(row).toContainText('25')
  await expect(row).toContainText('20')
  // Your row: the gold edge, no word (Guy's pick A, 2026-12-20); the word stays on hover.
  await expect(table.locator('[data-version-row="21/20"]')).toHaveAttribute('data-own', 'true')
  await expect(table.locator('[data-version-row="21/20"] td').first()).toHaveAttribute('title', 'yours')
  await expect(table).not.toContainText('yours')
  await expect(table).not.toContainText('–')
  await overlay.page.waitForTimeout(300)
  const before = searches.length

  // Folding and opening again spends nothing.
  await fold.click()
  await expect(table.getByRole('row')).toHaveCount(0)
  // Folded: low and high around a range bar, a tick where your gem sits, and your price.
  const range = fold.locator('[data-version-range]')
  await expect(range.locator('[data-own-tick]')).toBeVisible()
  await expect(range).toContainText('3')
  await expect(range).toContainText('155')
  await expect(range).toContainText('yours')
  await expect(range).toContainText('90')
  await fold.click()
  await expect(table.getByRole('row')).toHaveCount(7)
  await overlay.page.waitForTimeout(300)
  expect(searches.length).toBe(before)

  // A click on a price sets the price check to that version and runs its search, once.
  await cell.click()
  await expect(row).toHaveAttribute('data-searched', 'true')
  await expect(cell).toHaveAttribute('aria-current', 'true')
  await expect(table).not.toContainText('searched')
  await expect.poll(() => searches.length).toBe(before + 1)
  const body = JSON.parse(searches[searches.length - 1])
  expect(body.query.filters.misc_filters.filters).toMatchObject({
    gem_level: { min: 20 }, quality: { min: 20 }, corrupted: { option: 'false' }
  })
  await expect(panel).toContainText('31')
  await overlay.snap('gem-versions-open')

  // A second click on the searched price spends nothing.
  await cell.click()
  await overlay.page.waitForTimeout(300)
  expect(searches.length).toBe(before + 1)

  // Your own row puts the search back to your gem.
  const own = table.locator('[data-version-row="21/20"]')
  await expect(own).toHaveAttribute('data-own', 'true')
  await table.locator('[data-version="21/20c"]').click()
  await expect(own).toHaveAttribute('data-searched', 'true')
  await expect(own.locator('td').first()).toHaveAttribute('title', 'yours, searched')
  // The copied gem's filters were searched when it opened: that answer is
  // reused (trade cache), so going back costs at most one search.
  await overlay.page.waitForTimeout(300)
  expect(searches.length).toBeLessThanOrEqual(before + 2)

  // Each row is the item: its tooltip and item menu, and neither searches.
  const page = overlay.page
  const other = table.locator('[data-version="21/23c"]')
  await other.hover()
  await expect(page.getByRole('tooltip')).toContainText('Eye of Winter of Transience')
  await expect(page.getByRole('tooltip')).toContainText('Click to search this version')
  await other.click({ button: 'right' })
  await expect(page.getByRole('menu').getByRole('menuitem', { name: 'Price check' })).toBeVisible()
  await page.keyboard.press('Escape')
  expect(searches.length).toBeLessThanOrEqual(before + 2)
})

test('a version that matches the copied filters still searches on its first click', async ({ overlay }) => {
  const searches = await fakeMarket(overlay.page)
  await overlay.boot({ patch: windowOnly })
  // An uncorrupted 20/20 copy: its filters are already the 20/20 row's.
  await overlay.copyItem(GEM.replace('Level: 21 (Max)', 'Level: 20 (Max)').replace('\n--------\nCorrupted', ''))
  const table = overlay.widget('price-check').locator('[data-gem-versions]')
  const own = table.locator('[data-version-row="20/20"]')
  await expect(own).toHaveAttribute('data-own', 'true')
  await expect(own).not.toHaveAttribute('data-searched', 'true')
  await overlay.page.waitForTimeout(300)
  const before = searches.length
  // The click isn't dead: it marks the row and asks for the search, which the
  // trade cache answers if the copy already searched these filters.
  await table.locator('[data-version="20/20"]').click()
  await expect(own).toHaveAttribute('data-searched', 'true')
  await overlay.page.waitForTimeout(300)
  expect(searches.length).toBeLessThanOrEqual(before + 1)
})

test('a gem shows what a Vaal Orb on its 20/20 gives, outcomes on hover, and spends no search', async ({ overlay }) => {
  const searches = await fakeMarket(overlay.page)
  await overlay.boot({ patch: windowOnly })
  await overlay.copyItem(GEM)
  const panel = overlay.widget('price-check')
  const chip = panel.locator('[data-vaal-chip]')
  // 20/20 25c, 20/20c 20c, 21/20c 90c: more than half the outcomes lose a little, level 21 wins big.
  await expect(chip).toContainText('Vaal 20/20')
  await overlay.page.waitForTimeout(300)
  const before = searches.length
  await chip.hover()
  const card = overlay.page.locator('[data-vaal-card]')
  await expect(card).toContainText('Level 21')
  await expect(card).toContainText('12.5%')
  await expect(card).toContainText('Average, minus 1 Vaal Orb')
  await overlay.snap('gem-vaal-card')
  await overlay.page.mouse.move(0, 0)
  await expect(card).toHaveCount(0)
  expect(searches.length).toBe(before)
})
