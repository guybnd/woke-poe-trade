// Map mods polish (Guy's picks, all A, 2026-12-19; WOKEPOET-1098): number
// columns under one icon header, the shared stash search card (trimmed chip,
// Save into the Regex library in PoE 2 too), a data file that fails to load
// offers Try again instead of "Loading…" forever, the lock chip on PoE 2's
// minimums, and tab counts. PoE 1 and PoE 2, fake game only.
import { readFileSync } from 'fs'
import { test, expect } from './harness'

test.describe.configure({ mode: 'parallel' })

const WAYSTONE_MODS: Array<{ lines: string[] }> = JSON.parse(
  readFileSync(new URL('../../renderer/public/data/poe2/waystone-mods.json', import.meta.url), 'utf-8')).waystone

test('PoE 1: a failed reward file says so and Try again loads it', async ({ overlay }) => {
  let fail = true
  await overlay.page.route('**/map-bonuses.json*', route => fail ? route.fulfill({ status: 500, body: '' }) : route.fallback())
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-map-mods', wmWants: 'show' }] })
  const panel = overlay.widget('woke-map-mods')
  const failed = panel.getByTestId('map-bonus-failed')
  await expect(failed).toBeVisible()
  await expect(panel.getByTestId('map-mods-columns')).toHaveCount(0)
  await overlay.snap('map mods reward numbers failed')

  fail = false
  await panel.getByRole('button', { name: 'Try again' }).click()
  await expect(failed).toHaveCount(0)
  // The numbers come back in columns under one icon header.
  await expect(panel.getByTestId('map-mods-columns')).toBeVisible()
  await expect(panel.locator('[data-bonus="d"]').first()).toBeVisible()
})

test('PoE 1: Planner loading failure offers Try again', async ({ overlay }) => {
  let fail = true
  await overlay.page.route('**/map-bonuses.json*', route => fail ? route.fulfill({ status: 500, body: '' }) : route.fallback())
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-map-mods', wmWants: 'show' }] })
  const panel = overlay.widget('woke-map-mods')
  await panel.getByRole('tab', { name: /^Planner/ }).click()
  await expect(panel.getByTestId('map-mods-load-failed')).toBeVisible()
  fail = false
  await panel.getByTestId('map-mods-load-failed').getByRole('button', { name: 'Try again' }).click()
  await expect(panel.getByTestId('map-mods-load-failed')).toHaveCount(0)
  await expect(panel.getByTestId('map-planner').getByRole('row', { name: /of Defiance/ })).toBeVisible()
})

test('PoE 2: a failed waystone file says so and Try again loads it', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  let fail = true
  await overlay.page.route('**/poe2/waystone-mods.json*', route => fail ? route.fulfill({ status: 500, body: '' }) : route.fallback())
  await overlay.boot({ game: 'poe2', overlayActive: true, widgets: [{ wmType: 'woke-map-mods', wmWants: 'show' }] })
  const panel = overlay.widget('woke-map-mods')
  const failed = panel.getByTestId('map-mods-load-failed')
  await expect(failed).toBeVisible()
  await expect(failed).toContainText("Couldn't load")
  await overlay.snap('poe2 map mods load failed')

  fail = false
  await failed.getByRole('button', { name: 'Try again' }).click()
  await expect(failed).toHaveCount(0)
  await expect(panel.locator('[data-poe2-mod]').first()).toBeVisible()
})

test('PoE 2: reward columns, the minimums lock chip and Save into the Regex library', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', overlayActive: true, widgets: [{ wmType: 'woke-map-mods', wmWants: 'show' }] })
  const panel = overlay.widget('woke-map-mods')
  await expect(panel.getByTestId('poe2-mods-columns')).toBeVisible()
  // Each waystone mod row shows a number under the column of what it adds.
  const fire = panel.locator('[data-poe2-mod]').filter({ hasText: 'Damage as Extra Fire' }).first()
  await expect(fire.locator('[data-reward="effect"]')).toHaveText('16')
  await expect(fire.locator('[data-reward="rarity"]')).toHaveText('·')

  // Lighting Waystones to skip turns the minimums off, shown as one lock chip.
  const card = panel.getByTestId('poe2-stash-search')
  await expect(panel.getByTestId('poe2-mins-skip-note')).toHaveCount(0)
  await card.getByRole('button', { name: 'Waystones to skip' }).click()
  await expect(panel.getByTestId('poe2-mins-skip-note')).toBeVisible()
  await card.getByRole('button', { name: 'Waystones to run' }).click()
  await expect(panel.getByTestId('poe2-mins-skip-note')).toHaveCount(0)

  // The search saves into the Regex library, under Waystones (a minimum
  // gives a fresh profile a search).
  await panel.getByTestId('poe2-waystone-mins').locator('input').first().fill('40')
  await expect(card.locator('code')).not.toContainText('Rate mods')
  await card.getByRole('button', { name: /Save…/ }).click()
  const name = card.getByLabel('Name in the Regex library')
  await name.fill('My waystones')
  await name.press('Enter')
  // PoE 2's own list (regex-library/game-list.ts).
  await expect.poll(() => (overlay.savedWidget('woke-regex-library')?.poe2?.entries ?? [])
    .some((e: { name: string, category?: string }) => e.name === 'My waystones' && e.category === 'Waystones')).toBe(true)
  await overlay.snap('poe2 map mods columns and search card')
})

test('PoE 2: a search too long is trimmed, and the trimmed chip lists what was left out', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  // Every mod wanted or avoided by turns: too long for the box, so Trim to fit
  // (on by default) leaves some out.
  const ratings = Object.fromEntries(WAYSTONE_MODS.map((m, i) => [m.lines[0], i % 2 ? 'deadly' : 'good']))
  await overlay.boot({
    game: 'poe2',
    overlayActive: true,
    widgets: [{ wmType: 'woke-map-mods', wmWants: 'show', poe2: { waystone: { ratings, highlight: 'good', autoTrim: true, mins: {} } } }]
  })
  const panel = overlay.widget('woke-map-mods')
  // The tab counts the rated mods.
  await expect(panel.getByRole('tab', { name: /^Waystones/ })).toHaveText(new RegExp(`Waystones\\s*${Object.keys(ratings).length}$`))
  const trimmed = panel.getByTestId('poe2-stash-search').getByTestId('map-search-trimmed')
  await expect(trimmed).toBeVisible()
  const n = Number((await trimmed.innerText()).match(/\d+/)![0])
  expect(n).toBeGreaterThan(0)
  await trimmed.click()
  await expect(panel.locator('[data-poe2-mod]')).toHaveCount(n)
  await expect(panel.locator('[data-poe2-mod]').first()).toContainText('trimmed')
})
