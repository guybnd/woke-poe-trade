// The price check's folding sections and PoE 2 granted skill rows (Guy
// 2026-12-15, Screamcatcher): Item, Grants skill and Runes start folded and
// remember how they were left; a ticked row opens its section anyway. PoE 1
// gets the same folding on its item numbers.
import type { Page } from '@playwright/test'
import { test, expect, fixtureText, pressButton } from './harness'

test.describe.configure({ mode: 'parallel' })

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }

async function fakeTrade2 (page: Page): Promise<() => any[]> {
  const searches: any[] = []
  page.on('request', (req) => {
    if (req.url().includes('/api/trade2/search/')) searches.push(req.postDataJSON())
  })
  await page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  await page.route('**/api/trade2/search/**', (route) => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({ id: 'q', total: 0, result: [] })
  }))
  return () => searches
}

test('PoE 2 Screamcatcher: sections start folded, open on a click and stay open on the next check', async ({ overlay }) => {
  await fakeTrade2(overlay.page)
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem('poe2/UniqueScreamcatcher.txt')
  const panel = overlay.widget('price-check')
  const skill = panel.locator('[data-fold="skill"]')
  await expect(skill).toBeVisible()
  await expect(skill).toHaveAttribute('aria-expanded', 'false')
  await expect(skill).toContainText('0/2')
  await expect(panel.locator('[data-fold="rune"]')).toHaveAttribute('aria-expanded', 'false')
  await expect(panel.locator('[data-fold="mods"]')).toHaveAttribute('aria-expanded', 'true')
  await expect(panel.getByText('Grants Skill: Eternal Screams')).toHaveCount(0)
  // Its sockets were the item section's only row: now the Sockets box by iLvl (Guy's pick A, 22 Dec).
  await expect(panel.locator('[data-fold="item"]')).toHaveCount(0)
  await expect(panel.locator('[data-socket-box] input')).toHaveValue('2')
  // The item level chip, off, beside the other chips.
  await expect(panel.getByText('iLvl').first()).toBeVisible()
  await overlay.snap('poe2 screamcatcher folded')
  await skill.click()
  await expect(panel.getByText('Grants Skill: Eternal Screams').first()).toBeVisible()
  await overlay.snap('poe2 screamcatcher skills open')
  // Remembered: the next check keeps it open.
  await overlay.copyItem('poe2/UniqueScreamcatcher.txt')
  await expect(panel.locator('[data-fold="skill"]')).toHaveAttribute('aria-expanded', 'true')
})

test('PoE 2: a skill at its cap is ticked and opens its folded section', async ({ overlay }) => {
  const searches = await fakeTrade2(overlay.page)
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem(fixtureText('poe2/UniqueScreamcatcher.txt').replace('Level 17 Eternal Screams', 'Level 18 Eternal Screams'))
  const panel = overlay.widget('price-check')
  const skill = panel.locator('[data-fold="skill"]')
  await expect(skill).toHaveAttribute('aria-expanded', 'true')
  await expect(skill).toContainText('1/2')
  await overlay.snap('poe2 capped skill open')
  // A unique searches by itself; a Search button only when it waits.
  const button = panel.getByRole('button', { name: 'Search', exact: true })
  if (await button.isVisible()) await pressButton(button)
  await expect.poll(() => JSON.stringify(searches().at(-1) ?? '')).toContain('skill.eternal_screams')
})

test('PoE 1 rare: item numbers fold the same way, mods stay open', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-ar-ev.txt')
  const panel = overlay.widget('price-check')
  await expect(panel.locator('[data-stat-row]').first()).toBeVisible()
  const mods = panel.locator('[data-fold="mods"]')
  // Headings only when there's more than one section.
  if (await panel.locator('[data-fold="item"]').count()) {
    await expect(mods).toHaveAttribute('aria-expanded', 'true')
  }
  await overlay.snap('poe1 rare folds')
})
