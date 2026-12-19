// Flips' Sell for tab in both games: per currency, divines or the small unit
// (chaos in PoE 1, exalts in PoE 2), the gap, sorting by it, and the hover
// with both ways. poe.ninja's exchange pages are real replies cut to 9 days
// (fixtures/ninja-exchange): PoE 1 Covens, PoE 2 Fate of the Vaal.
import { test, expect } from './harness'
import { routeExchange } from './ninja-exchange-route'

test.describe.configure({ mode: 'parallel' })

const FLIPS = { wmType: 'woke-scarab-flip', wmWants: 'show' }

test('Flips Sell for (PoE 1): divines or chaos per currency, sorted by gap', async ({ overlay }) => {
  await routeExchange(overlay.page, 'poe1')
  await overlay.boot({ overlayActive: true, widgets: [{ ...FLIPS, family: 'sell-for' }] })
  const panel = overlay.widget('woke-scarab-flip')
  // The recipes' tabs are still there, Sell for after them.
  await expect(panel.getByRole('tab', { name: 'Sell for' })).toHaveAttribute('aria-selected', 'true')
  await expect(panel.getByRole('tab').last()).toHaveText('Sell for')
  await expect(panel.getByRole('tab').first()).not.toHaveText('Sell for')

  const rows = panel.locator('[data-sell-row]')
  await expect(rows).toHaveCount(3, { timeout: 20_000 })
  // Biggest gap first. Regal's +116% is past 30%: "check in game", not an
  // orange number. All three are over 100 to a divine, but only a gap over 10%
  // is doubted for that: Fusing's +3% shows, and none is dimmed.
  await expect(rows.locator('[data-item-tip]')).toHaveText(['Regal Orb', 'Orb of Fusing', 'Exalted Orb'])
  await expect(rows.locator('[data-sell-for-cell]')).toHaveText(['divines', 'divines', 'either'])
  // Each row shows the orb that pays more (both, dimmed, for either), and a
  // gap bar where the gap is one a seller gets.
  await expect(rows.nth(0).locator('[data-sell-for-cell]')).toHaveAttribute('data-sell-for', 'divine')
  await expect(rows.nth(1).locator('[data-sell-for-cell] img')).toHaveAttribute('src', /divine\.png$/)
  await expect(rows.nth(2).locator('[data-sell-for-cell] img')).toHaveCount(2)
  await expect(rows.locator('[data-sell-gap-bar]')).toHaveCount(1)
  await expect(rows.nth(1).locator('[data-sell-gap-bar]')).toBeVisible()
  await expect(rows.locator('[data-sell-gap]')).toHaveText(['check in game', '+3%', '<1%'])
  // No paragraph: it's the Sell for head's hover, with a divine and a chaos orb.
  await expect(panel.getByText(/sell it for divines, or for chaos\?/)).toHaveCount(0)
  await expect(panel.locator('[data-sell-for-head]')).toHaveAttribute('title', /sell it for divines, or for chaos\?/)
  await expect(panel.locator('[data-sell-for-head] img')).toHaveCount(2)
  // Footer: the source chip and the freshness dot.
  await expect(panel.locator('[data-flip-source]')).toHaveAttribute('title', /Currency Exchange/)
  await expect(panel.locator('[data-age-dot]')).not.toHaveAttribute('data-age-state', 'loading')
  await expect(panel.locator('[data-sell-row][data-unsure]')).toHaveCount(0)
  await expect(rows.nth(0).locator('[data-sell-gap]')).toHaveAttribute('title', /pays 116% more by these averages\. A gap this big is rarely there for a seller/)
  const fusingGap = rows.nth(1).locator('[data-sell-gap]')
  await expect(fusingGap).toHaveAttribute('title', /Orb of Fusing, 7-day average:\nSold for divines: .* div each on average, worth 0\.139c on average \(each day's rate at that day's divine price; the divine averaged \d+c\)\nSold for chaos: 0\.135c each on average\nSelling for divines pays 3% more\./)
  await overlay.snap('flips-sell-for')

  // Gap again: smallest first.
  await panel.getByRole('button', { name: /Gap, sorted descending/ }).click()
  await expect(rows.locator('[data-sell-gap]')).toHaveText(['<1%', '+3%', 'check in game'])
  await panel.getByRole('button', { name: 'Sort by Item' }).click()
  await expect(rows.locator('[data-item-tip]')).toHaveText(['Exalted Orb', 'Orb of Fusing', 'Regal Orb'])

  // Back to a recipe tab: its list, not Sell for's.
  await panel.getByRole('tab').first().click()
  await expect(panel.locator('[data-sell-for]')).toHaveCount(0)
  await expect(panel.getByRole('tab', { name: 'Sell for' })).toHaveAttribute('aria-selected', 'false')
})

test('Flips Sell for (PoE 2): divines or exalts, the only tab there', async ({ overlay }) => {
  await routeExchange(overlay.page, 'poe2')
  await overlay.page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  await overlay.boot({ game: 'poe2', overlayActive: true, widgets: [FLIPS] })
  const panel = overlay.widget('woke-scarab-flip')
  // One tab only, so no tab strip.
  await expect(panel.getByRole('tab')).toHaveCount(0)
  const rows = panel.locator('[data-sell-row]')
  await expect(rows).toHaveCount(2, { timeout: 20_000 })
  await expect(rows.locator('[data-item-tip]')).toHaveText(['Orb of Annulment', 'Orb of Alchemy'])
  await expect(rows.locator('[data-sell-for-cell]')).toHaveText(['exalts', 'exalts'])
  await expect(rows.locator('[data-sell-for-cell] img').first()).toHaveAttribute('src', /poe2\/exa\.png$/)
  // Annulment's +35% is past 30%; Alchemy is over 100 to a divine, but its +4% shows.
  await expect(rows.locator('[data-sell-gap]')).toHaveText(['check in game', '+4%'])
  await expect(panel.locator('[data-sell-row][data-unsure]')).toHaveCount(0)
  await expect(rows.nth(0).locator('[data-sell-gap]')).toHaveAttribute('title', /Sold for exalts: 20\.8ex each on average/)
  // The intro paragraph is gone; it's the head's hover, with PoE 2's orbs.
  await expect(panel.getByText(/sell it for divines, or for exalts\?/)).toHaveCount(0)
  await expect(panel.locator('[data-sell-for-head]')).toHaveAttribute('title', /sell it for divines, or for exalts\?/)
  await expect(panel.locator('[data-sell-for-head] img').first()).toHaveAttribute('src', /poe2\/divine\.png$/)
  // Alchemy's +4% has a gap bar; Annulment's wild gap has none.
  await expect(rows.nth(1).locator('[data-sell-gap-bar]')).toBeVisible()
  await expect(rows.nth(0).locator('[data-sell-gap-bar]')).toHaveCount(0)
  await expect(panel.locator('[data-age-dot]')).toBeVisible()
  await overlay.snap('flips-sell-for-poe2')

  // Settings > Market & flips: no PoE 1 controls, just what Flips is here.
  await overlay.widget('menu').locator('.fa-cog').click()
  const settings = overlay.widget('settings')
  await settings.getByText('Market & flips', { exact: true }).first().click()
  await expect(settings.locator('[data-flips-poe2-note]')).toBeVisible()
  await expect(settings.locator('[data-setting="Sell discount"]')).toHaveCount(0)
  await expect(settings.locator('[data-flip-weights]')).toHaveCount(0)
})

// Flips stays mounted while hidden: its Sell for tab mustn't read poe.ninja
// then (in PoE 2 it's always the open tab).
for (const game of ['poe1', 'poe2'] as const) {
  test(`Flips Sell for (${game}): hidden, it asks poe.ninja for nothing`, async ({ overlay }) => {
    await routeExchange(overlay.page, game)
    if (game === 'poe2') await overlay.page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
    const asked: string[] = []
    overlay.page.on('request', r => { if (r.url().includes(`poe.ninja/${game}/api/economy/exchange/current/details`)) asked.push(r.url()) })
    await overlay.boot({ game, widgets: [{ ...FLIPS, wmWants: 'hide', family: 'sell-for' }] })
    await expect(overlay.widget('woke-scarab-flip')).toBeHidden()
    await overlay.page.waitForTimeout(4000)
    expect(asked).toEqual([])
  })
}
