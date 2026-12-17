// The Jewel searcher (it was the Megalomaniac searcher): a tab per jewel.
// PoE 2: Megalomaniac and Pale Sovereign's Demand, whose tab lists the
// Affinities by tag with L / M / G boxes and searches trade2 with one count
// group per tier. PoE 1: Megalomaniac and Forbidden Flame and Flesh.
import { test, expect } from './harness'
import { POE2_LEAGUE, catchOpens, poe2League, routePoe2 } from './poe2-world'

const SLOW = { timeout: 20_000 }

test("PoE 2: the Pale Sovereign tab ticks Affinities by tier and searches one per tier", async ({ overlay }) => {
  await routePoe2(overlay)
  const opened = await catchOpens(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, overlayActive: true, widgets: [{ wmType: 'woke-megalo', wmWants: 'show' }] })
  // The config always has a Jewel searcher window too, so find the shown one by its tabs.
  const win = overlay.page.locator('[data-w-panel]').filter({ has: overlay.page.getByRole('tab', { name: 'Megalomaniac' }) })
  const tabs = win.getByRole('tablist')
  await expect(tabs.getByRole('tab')).toHaveText(['Megalomaniac', 'Pale Sovereign'], SLOW)
  await tabs.getByRole('tab', { name: 'Pale Sovereign' }).click()

  const pale = win.locator('[data-qa="pale"]')
  await expect(pale.locator('[data-qa="pale-tag-Attack"]')).toBeVisible(SLOW)
  await expect(pale.getByText('Pick a tag to see its Affinities.')).toBeVisible()
  await pale.locator('[data-qa="pale-tag-Attack"]').click()
  await pale.locator('[data-qa="pale-tag-Physical"]').click()
  const groups = pale.locator('[data-qa="pale-group"]')
  await expect(groups).toHaveCount(2)

  // Guy's copy: Moderate Crushing, Greater Assault; and Moderate Subdual as another option.
  const row = (name: string) => pale.locator('[data-qa="pale-row"]', { has: overlay.page.getByText(name, { exact: true }) })
  await row('Crushing').locator('[data-qa="pale-box-M"]').click()
  await row('Subdual').locator('[data-qa="pale-box-M"]').click()
  await row('Assault').locator('[data-qa="pale-box-G"]').click()
  await expect(row('Assault').locator('[data-qa="pale-box-L"]')).toHaveAttribute('aria-checked', 'false')
  await expect(pale.locator('[data-qa="pale-summary"]')).toHaveText('Jewels with Crushing or Subdual (Moderate) and Assault (Greater).')

  // A box's hover shows that tier's lines, as the game words them.
  await row('Crushing').locator('[data-qa="pale-box-M"]').hover()
  await expect(overlay.page.getByRole('tooltip')).toContainText('Moderate Crushing Affinity')
  await expect(overlay.page.getByRole('tooltip')).toContainText('12% increased Global Physical Damage')
  await overlay.snap('jewel searcher pale sovereign')

  await pale.locator('[data-qa="pale-search"]').click()
  await expect.poll(opened).toHaveLength(1)
  const url = new URL((await opened())[0])
  expect(url.pathname).toBe(`/trade2/search/poe2/${encodeURIComponent(POE2_LEAGUE)}`)
  const q = JSON.parse(new URLSearchParams(url.search).get('q')!)
  expect(q.query.name).toBe("Pale Sovereign's Demand")
  // One count group per tier ticked: Moderate (2 ticks), Greater (1).
  expect(q.query.stats.map((g: { type: string, value: { min: number }, filters: unknown[] }) => [g.type, g.value.min, g.filters.length])).toEqual([['count', 1, 2], ['count', 1, 1]])
  expect(JSON.stringify(q.query.stats)).toMatch(/explicit\.stat_\d+\|\d+/)

  // Any N: one group.
  await pale.locator('[data-qa="pale-mode"]').getByRole('button', { name: 'Any' }).click()
  await expect(pale.locator('[data-qa="pale-summary"]')).toHaveText('Jewels with at least 2 of these 3 Affinities.')
})

test('PoE 1: the Jewel searcher has Megalomaniac and Forbidden Flame and Flesh, no Pale Sovereign', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-megalo', wmWants: 'show' }] })
  // The config always has a Jewel searcher window too, so find the shown one by its tabs.
  const win = overlay.page.locator('[data-w-panel]').filter({ has: overlay.page.getByRole('tab', { name: 'Megalomaniac' }) })
  const tabs = win.getByRole('tablist')
  await expect(tabs.getByRole('tab')).toHaveText(['Megalomaniac', 'Forbidden Flame and Flesh'], SLOW)
  await expect(win.locator('[data-qa="megalo"]')).toBeVisible()
  await tabs.getByRole('tab', { name: 'Forbidden Flame and Flesh' }).click()
  await expect(win.locator('[data-qa="forbidden"]')).toBeVisible(SLOW)
  await expect(win.locator('[data-qa="megalo"]')).toHaveCount(0)
  await overlay.snap('jewel searcher poe1 forbidden tab')
})
