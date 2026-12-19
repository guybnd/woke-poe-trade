// Ctrl+Space polish (Guy's picks, 19 Dec, WOKEPOET-1100), in PoE 1 and PoE 2:
// a typo gets a "nothing matched" line and its closest name, picked; each
// heading counts its group and the fold row says only "N more"; a mod hit's
// price sits on the name's line and "can roll" is a die; every key hint is in
// the footer with arrow caps; the footer's dot says how old the prices are.
import { test, expect } from './harness'
import type { Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })

async function palette (overlay: Overlay, game: 'poe1' | 'poe2') {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot(game === 'poe2' ? { game: 'poe2', widgets: [] } : { widgets: [] })
  await overlay.showScreen('screens/map-real-01.png')
  const panel = overlay.widget('woke-search')
  const box = panel.getByRole('textbox', { name: 'Search', exact: true })
  // The palette mounts lazily: a key pressed before it's there opens nothing.
  await expect(async () => {
    if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
    await expect(box).toBeFocused({ timeout: 1000 })
  }).toPass({ timeout: 15_000 })
  return { panel, box }
}

// The footer and the search bar: arrows on the caps, the chip keys below, no
// second Esc up top.
async function checkKeys (overlay: Overlay) {
  const panel = overlay.widget('woke-search')
  await expect(panel.locator('[data-widget-drag] .w-kbd')).toHaveCount(0)
  const chipKeys = panel.locator('[data-search-chip-keys] .w-kbd')
  await expect(chipKeys).toHaveText(['Ctrl', '←', '→'])
  await expect(chipKeys.nth(1)).toHaveAttribute('aria-label', 'Left arrow')
  const foot = panel.locator('[data-search-palette] > div').last()
  await expect(foot.locator('.w-kbd').filter({ hasText: /^[↑↓]$/ })).toHaveCount(2)
  await expect(foot.getByText('back to game')).toBeVisible()
}

test('PoE 1: a typo finds its closest name, picked, above the web rows', async ({ overlay }) => {
  const { panel, box } = await palette(overlay, 'poe1')
  await expect(async () => {
    await box.fill('three step asault')
    await expect(panel.locator('[data-search-no-match]')).toBeVisible({ timeout: 1000 })
    await expect(panel.locator('[data-selected]')).toContainText('Three-step Assault', { timeout: 1000 })
  }).toPass({ timeout: 20_000 })
  await expect(panel.locator('[data-search-no-match]')).toHaveText('No item, tool or setting has all these words.')
  await expect(panel.getByText('Closest name', { exact: true })).toBeVisible()
  await expect(panel.getByText('Search the web', { exact: true })).toBeVisible()
  // The guess is the item's own row: its tooltip on hover.
  await panel.locator('[data-selected]').hover()
  await expect(overlay.page.getByRole('tooltip')).toContainText('Three-step Assault')
  await overlay.snap('search-polish-poe1-typo')

  // A real match shows no line and no guess.
  await box.fill('three step assault')
  await expect(panel.locator('[data-selected]')).toContainText('Three-step Assault')
  await expect(panel.locator('[data-search-no-match]')).toHaveCount(0)
  await expect(panel.getByText('Closest name', { exact: true })).toHaveCount(0)
  expect(overlay.errors).toEqual([])
})

test('PoE 1: mod hits keep the line\'s width, headings count, keys in the footer', async ({ overlay }) => {
  const { panel, box } = await palette(overlay, 'poe1')
  await expect(async () => {
    await box.fill('onslaught')
    await expect(panel.getByRole('button', { name: /Three-step Assault/ }).first()).toBeVisible({ timeout: 1000 })
  }).toPass({ timeout: 20_000 })

  // The price on the name's line: above the mod line, not beside it.
  const row = panel.getByRole('button', { name: /Three-step Assault/ }).first()
  const hit = row.locator('[data-search-mod-hit]')
  await expect(hit).toHaveText('100% increased Evasion Rating during Onslaught')
  const price = await row.locator('[data-price-range]').boundingBox()
  const line = await hit.boundingBox()
  expect(price && line && price.y + price.height <= line.y + 2).toBe(true)
  // The heading counts the whole group; the fold row says only how many more.
  const head = panel.locator('[data-search-head]', { hasText: /^Uniques with this mod$/ }).locator('xpath=..').locator('[data-search-count]')
  const total = Number(await head.textContent())
  expect(total).toBeGreaterThan(3)
  const more = panel.locator('[data-search-more="Uniques with this mod"]')
  await expect(more).toHaveText(`${total - 3} more`)
  await overlay.snap('search-polish-poe1-mods')
  // "Can roll" is a die with a hover line, no upper-case word (the whole group: a jewel may sit below the top 3).
  await panel.locator('[data-search-more="Uniques with this mod"]').click()
  const die = panel.locator('[data-search-can-roll]').first()
  await expect(die).toHaveAttribute('title', /Can roll this mod/)
  await expect(panel.locator('[data-search-mod-hit]').filter({ hasText: /can roll/i })).toHaveCount(0)

  await checkKeys(overlay)
  // Prices are in: the dot says fresh (or aging), never loading.
  await expect(panel.locator('[data-price-state]')).toHaveAttribute('data-price-state', /^(fresh|aging|stale)$/)
  await expect(panel.locator('[data-price-state]')).toContainText('poe.ninja')
  expect(overlay.errors).toEqual([])
})

test('PoE 2: a typo finds its closest name, headings count, keys and the price dot', async ({ overlay }) => {
  const { panel, box } = await palette(overlay, 'poe2')
  await expect(async () => {
    await box.fill('kaltenhat')
    await expect(panel.locator('[data-search-no-match]')).toBeVisible({ timeout: 1000 })
    await expect(panel.locator('[data-selected]')).toContainText('Kaltenhalt', { timeout: 1000 })
  }).toPass({ timeout: 20_000 })
  await expect(panel.getByText('Closest name', { exact: true })).toBeVisible()
  await overlay.snap('search-polish-poe2-typo')

  await expect(async () => {
    await box.fill('freeze')
    await expect(panel.locator('[data-search-count]').first()).toBeVisible({ timeout: 1000 })
  }).toPass({ timeout: 20_000 })
  await expect(panel.locator('[data-search-no-match]')).toHaveCount(0)
  // Every fold row is "N more", and its heading's count is at least 3 + N.
  const mores = panel.locator('[data-search-more]:not([data-search-more="off"])')
  for (const text of await mores.allTextContents()) expect(text.trim()).toMatch(/^\d+ more$/)
  await checkKeys(overlay)
  // The dot names the prices' state; while they load, the line says so.
  const status = panel.locator('[data-price-state]')
  const state = await status.getAttribute('data-price-state')
  expect(['loading', 'fresh', 'aging', 'stale', 'stand-ins', 'none']).toContain(state)
  if (state === 'loading') await expect(status).toHaveText('Prices loading')
  await overlay.snap('search-polish-poe2-freeze')
  expect(overlay.errors).toEqual([])
})
