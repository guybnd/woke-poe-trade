// The item tooltip on the market tracker: the rows that started it, on prices
// with a real week of movement.
import fs from 'node:fs'
import { fileURLToPath } from 'node:url'
import { test, expect, tempDir } from './harness'
import { lootFilter } from './loot-filter-kit'
import type { Page } from '@playwright/test'

type Row = [type: string, name: string, variant: string, chaos: number, graph: Array<number | null>, shows: string]

const ROWS: Row[] = [
  ['Essence', 'Shrieking Essence of Loathing', '', 80, [0, -59.5, -59.5, -59.5, -67.52, -69.28, 3140], 'guaranteeing one property'],
  ['DivinationCard', 'A Chilling Wind', '', 75, [0, null, 650, null, 250, -80, 650], 'Level 21 Vaal Cold Snap'],
  ['Tattoo', 'Tattoo of the Hinekora Warmonger', '', 1221, [null, null, null, null, null, 0, 2900], 'Minions have 5% increased maximum Life'],
  ['SkillGem', 'Minion Life Support', '1', 28, [0, 64.71, 8.24, 41.18, 38.24, -87.47, 65.88], '30% more Minion maximum Life'],
  ['Scarab', 'Incursion Scarab of Champions', '', 8.7, [16.13, -12.75, 7.75, 18.5, -0.67, -50.73, 621.8], 'at least Magic'],
  ['UniqueArmour', "Foulborn Kitava's Thirst", 'Life Trigger', 166, [0, -14.89, -14.89, -19.15, -36.17, -36.17, 608.1], 'Armour: 202-247'],
  ['SkillGem', 'Pact of Lycia', '1', 692, [null, 0, -8.33, 0, 16.17, 8.33, 3838], 'Empowers the next 3 Channelling Spells'],
  ['SkillGem', 'Increased Critical Strikes Support', '20/20c', 814, [0, -0.99, -24.63, -23.03, -29.06, 23.15, 903.4], '117% increased Critical Strike Chance']
]

// Whether the tooltip is drawn over everything at its middle and corners, not
// behind a window. It takes no pointer events, so it's let take them for the check.
async function tipOnTop (page: Page): Promise<boolean> {
  return page.evaluate(() => {
    const tip = document.querySelector<HTMLElement>('[role="tooltip"]')
    if (!tip) return false
    tip.style.pointerEvents = 'auto'
    try {
      const r = tip.getBoundingClientRect()
      const points = [[r.left + r.width / 2, r.top + r.height / 2], [r.left + 4, r.top + 4], [r.right - 4, r.top + 4], [r.left + 4, r.bottom - 4], [r.right - 4, r.bottom - 4]]
      return points.every(([x, y]) => tip.contains(document.elementFromPoint(x, y)))
    } finally {
      tip.style.pointerEvents = ''
    }
  })
}

const DENSE = fileURLToPath(new URL('../fixtures/http/poe.ninja/poe1/api/economy/current/dense/overviews.json', import.meta.url))

test('hovering a market row shows the item at the cursor, with its price', async ({ overlay }) => {
  const recorded = fs.readFileSync(DENSE, 'utf8')
  const blocks = ROWS.map(([type, name, variant, chaos, graph]) =>
    `{"type":"${type}","lines":[${JSON.stringify({ name, ...(variant ? { variant } : {}), chaos, graph })}]}`)
  await overlay.page.route('**/dense/overviews*', (route) => route.fulfill({
    contentType: 'application/json',
    body: recorded.replace(/\[\s*\{"type":"/, () => `[${blocks.join(',')},{"type":"`)
  }))

  await overlay.boot({
    overlayActive: true,
    patch: (config) => {
      config.widgets.push({
        wmId: 9001,
        wmType: 'woke-market-tracker',
        wmTitle: 'Market',
        wmWants: 'show',
        wmZorder: 200,
        wmFlags: [],
        anchor: { pos: 'tl', x: 15, y: 15 },
        view: 'watchlist',
        period: '24h',
        minChaos: 5,
        typeFilter: '',
        watchlist: ROWS.map(([type, name, variant]) => ({ type, name, variant }))
      })
    }
  })
  const panel = overlay.widget('woke-market-tracker')
  const tip = overlay.page.getByRole('tooltip')
  await expect(panel.getByText('Minion Life Support')).toBeVisible()

  for (const [, name, , , , shows] of ROWS) {
    const row = panel.locator('.w-row', { hasText: name })
    await row.hover()
    await expect(tip).toContainText(name)
    await expect(tip).toContainText(shows)
    expect(await tipOnTop(overlay.page), `${name}'s tooltip is drawn over its window`).toBe(true)
    // Beside the cursor, and it follows.
    const r = (await row.boundingBox())!
    const near = async (x: number, y: number) => {
      await overlay.page.mouse.move(x, y)
      const t = (await tip.boundingBox())!
      expect(t.x).toBeCloseTo(x + 16, -1)
      expect(t.y).toBeCloseTo(y + 16, -1)
    }
    await near(r.x + 60, r.y + r.height / 2)
    await near(r.x + 200, r.y + r.height / 2)
    await overlay.snap(`tip ${name}`)
    await overlay.page.mouse.move(1800, 1000)
    await expect(tip).toHaveCount(0)
  }

  // The first hover asked for prices; once in, every tooltip has its strip.
  await expect(async () => {
    await panel.locator('.w-row', { hasText: 'Pact of Lycia' }).hover()
    await expect(tip).toContainText('7d', { timeout: 500 })
  }).toPass()
  await expect(tip).toContainText('+3838%')
  await overlay.snap('with price strip')

  // At the screen's edge it flips to stay on screen.
  await overlay.page.mouse.move(1800, 1000)
  const box = (await panel.locator('.w-row', { hasText: 'Pact of Lycia' }).boundingBox())!
  const size = { width: Math.round(box.x + 300), height: Math.round(box.y + 60) }
  await overlay.page.setViewportSize(size)
  await panel.locator('.w-row', { hasText: 'Pact of Lycia' }).hover()
  await expect(tip).toContainText('Pact of Lycia')
  const flipped = (await tip.boundingBox())!
  expect(flipped.x + flipped.width).toBeLessThanOrEqual(size.width)
  expect(flipped.x).toBeGreaterThanOrEqual(0)
  expect(flipped.y + flipped.height).toBeLessThanOrEqual(size.height)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })

  // It stays out of the way of the right-click menu.
  await panel.locator('.w-row', { hasText: 'Pact of Lycia' }).click({ button: 'right' })
  await expect(tip).toHaveCount(0)
  expect(overlay.errors).toEqual([])
})

test('a unique\'s base in the loot filter lists the uniques it can drop as, with their prices', async ({ overlay, fakeApp }) => {
  await overlay.boot({ widgets: [{ ...lootFilter(tempDir('woke-filters-')), presets: { currency: { on: true } } }] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+Shift+F')
  await overlay.pressHotkey('Alt + Shift + F')
  const page = overlay.page
  const box = page.getByPlaceholder('Find any item, or paste one')
  await box.fill('headhunt')
  await box.press('Enter')
  const tip = page.getByRole('tooltip')

  // Many uniques on one base: the best in full, then each with its price and grade.
  const chip = page.locator('[data-currency-item="Leather Belt"]').first()
  // Scrolling hides the tooltip. hover() scrolls the side panel to the chip and
  // its scroll event can land after the mouse enters, cancelling the tooltip:
  // scroll first and let the event pass, then hover.
  await chip.scrollIntoViewIfNeeded()
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
  await chip.hover()
  await expect(tip).toContainText('Headhunter')
  await expect(tip).toContainText('Leather Belt')
  await expect(tip).toContainText('worth it')
  await expect(tip).toContainText('Cyclopean Coil')
  await overlay.snap('unique base')
})

// The search box worked before prices were in, and a pick then opened Currency
// with no row (one in three runs of the test above on a busy PC).
test('a search pick made before prices are in opens the item\'s row once they are', async ({ overlay, fakeApp }) => {
  let release = () => {}
  const held = new Promise<void>(resolve => { release = resolve })
  await overlay.page.route('**/dense/overviews*', async route => { await held; await route.fallback() })
  await overlay.boot({ widgets: [{ ...lootFilter(tempDir('woke-filters-')), presets: { currency: { on: true } } }] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+Shift+F')
  await overlay.pressHotkey('Alt + Shift + F')
  const box = overlay.page.getByPlaceholder('Find any item, or paste one')
  await box.fill('headhunt')
  await expect(overlay.page.getByRole('option').first()).toBeVisible()
  await box.press('Enter')
  release()
  await expect(overlay.page.locator('[data-currency-item="Leather Belt"]').first()).toBeVisible()
  expect(overlay.errors).toEqual([])
})

test('a search pick waiting for prices gives way to what you do meanwhile', async ({ overlay, fakeApp }) => {
  let release = () => {}
  const held = new Promise<void>(resolve => { release = resolve })
  await overlay.page.route('**/dense/overviews*', async route => { await held; await route.fallback() })
  await overlay.boot({ widgets: [{ ...lootFilter(tempDir('woke-filters-')), presets: { currency: { on: true } } }] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+Shift+F')
  await overlay.pressHotkey('Alt + Shift + F')
  const page = overlay.page
  const box = page.getByPlaceholder('Find any item, or paste one')
  await box.fill('headhunt')
  await expect(page.getByRole('option').first()).toBeVisible()
  await box.press('Enter')
  const maps = page.locator('[data-loot-class="maps"]')
  await maps.click()
  const prices = page.waitForResponse('**/dense/overviews*')
  release()
  await prices
  // The jump would land within moments of the prices.
  await page.waitForTimeout(1500)
  await expect(maps).toHaveAttribute('aria-pressed', 'true')
  expect(overlay.errors).toEqual([])
})

// Bringing a panel to the front gave it the top z-order plus one, for good: in
// Guy's config Net worth reached 1004, over the tooltip's 1000, so its rows'
// tooltips opened behind the window.
test('a panel brought to the front a thousand times still draws under the tooltip of its rows (on load)', async ({ overlay }) => {
  const recorded = fs.readFileSync(DENSE, 'utf8')
  const [type, name, , chaos, graph] = ROWS[2]
  await overlay.page.route('**/dense/overviews*', (route) => route.fulfill({
    contentType: 'application/json',
    body: recorded.replace(/\[\s*\{"type":"/, () => `[{"type":"${type}","lines":[${JSON.stringify({ name, chaos, graph })}]},{"type":"`)
  }))
  await overlay.boot({
    overlayActive: true,
    patch: (config) => {
      config.widgets.push({
        wmId: 9001,
        wmType: 'woke-market-tracker',
        wmTitle: 'Market',
        wmWants: 'show',
        wmZorder: 1004,
        wmFlags: [],
        anchor: { pos: 'tl', x: 15, y: 15 },
        view: 'watchlist',
        period: '24h',
        minChaos: 5,
        typeFilter: '',
        watchlist: [{ type, name, variant: '' }]
      })
    }
  })
  const panel = overlay.widget('woke-market-tracker')
  const row = panel.locator('.w-row', { hasText: name })
  await expect(row).toBeVisible()
  // The z-index is on the widget's inner box (Widget.vue), not its outer div.
  const z = await panel.evaluate(el => getComputedStyle(el.firstElementChild!).zIndex)
  expect(Number(z)).toBeLessThan(900)
  // Near the row's top-left, so the tooltip (at the cursor + 16px) lands over the panel.
  await row.hover({ position: { x: 8, y: 2 } })
  const tip = overlay.page.getByRole('tooltip')
  await expect(tip).toContainText(name)
  expect(await tipOnTop(overlay.page)).toBe(true)
  expect(overlay.errors).toEqual([])
})
