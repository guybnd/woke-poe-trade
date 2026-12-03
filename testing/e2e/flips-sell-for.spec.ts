// Flips' Sell for tab in both games: per currency, divines or the small unit
// (chaos in PoE 1, exalts in PoE 2), the gap, sorting by it, and the hover
// with both ways. poe.ninja's exchange pages are real replies cut to 9 days
// (fixtures/ninja-exchange): PoE 1 Covens, PoE 2 Fate of the Vaal.
import type { Page } from '@playwright/test'
import { test, expect, fixtureText } from './harness'

test.describe.configure({ mode: 'parallel' })

const page = (name: string) => JSON.parse(fixtureText(`ninja-exchange/${name}.json`))

// The overview's busiest currencies, with the divine's price as poe.ninja
// sends it (PoE 1: divines a chaos; PoE 2: exalts and chaos a divine).
async function routeExchange (p: Page, game: 'poe1' | 'poe2') {
  const files: Record<string, string> = game === 'poe1'
    ? { 'divine-orb': 'poe1-covens-divine', 'orb-of-fusing': 'poe1-covens-orb-of-fusing', 'regal-orb': 'poe1-covens-regal-orb', 'exalted-orb': 'poe1-covens-exalted-orb' }
    : { 'divine-orb': 'poe2-fotv-divine-orb', 'orb-of-annulment': 'poe2-fotv-orb-of-annulment', 'orb-of-alchemy': 'poe2-fotv-orb-of-alchemy' }
  const overview = game === 'poe1'
    ? {
        core: { primary: 'chaos', secondary: 'divine', rates: { divine: 0.005818 }, items: [] },
        items: [
          { id: 'divine', name: 'Divine Orb', detailsId: 'divine-orb' }, { id: 'chaos', name: 'Chaos Orb', detailsId: 'chaos-orb' },
          { id: 'fusing', name: 'Orb of Fusing', detailsId: 'orb-of-fusing' }, { id: 'regal', name: 'Regal Orb', detailsId: 'regal-orb' },
          { id: 'exalted', name: 'Exalted Orb', detailsId: 'exalted-orb' }
        ],
        lines: [
          { id: 'divine', primaryValue: 171.9, volumePrimaryValue: 8194101 }, { id: 'chaos', primaryValue: 1, volumePrimaryValue: 8000000 },
          { id: 'fusing', primaryValue: 0.1524, volumePrimaryValue: 29607 }, { id: 'regal', primaryValue: 0.2419, volumePrimaryValue: 3750 },
          { id: 'exalted', primaryValue: 1.23, volumePrimaryValue: 47942 }
        ]
      }
    : {
        core: { primary: 'divine', secondary: 'chaos', rates: { exalted: 161.3, chaos: 33.03 }, items: [] },
        items: [
          { id: 'divine', name: 'Divine Orb', detailsId: 'divine-orb' }, { id: 'exalted', name: 'Exalted Orb', detailsId: 'exalted-orb' },
          { id: 'annul', name: 'Orb of Annulment', detailsId: 'orb-of-annulment' }, { id: 'alch', name: 'Orb of Alchemy', detailsId: 'orb-of-alchemy' }
        ],
        lines: [
          { id: 'divine', primaryValue: 1, volumePrimaryValue: 1616 }, { id: 'exalted', primaryValue: 0.0062, volumePrimaryValue: 1346 },
          { id: 'annul', primaryValue: 0.1198, volumePrimaryValue: 2825 }, { id: 'alch', primaryValue: 0.0026, volumePrimaryValue: 26 }
        ]
      }
  await p.route(`**/poe.ninja/${game}/api/economy/exchange/current/overview*`, route => {
    const type = new URL(route.request().url()).searchParams.get('type')
    return route.fulfill({ json: type === 'Currency' ? overview : { core: overview.core, items: [], lines: [] } })
  })
  await p.route(`**/poe.ninja/${game}/api/economy/exchange/current/details*`, route => {
    const url = new URL(route.request().url())
    const file = url.searchParams.get('type') === 'Currency' ? files[url.searchParams.get('id') ?? ''] : undefined
    return file ? route.fulfill({ json: page(file) }) : route.fulfill({ status: 404, json: {} })
  })
}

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
  await expect(rows.locator('[data-sell-gap]')).toHaveText(['check in game', '+3%', '<1%'])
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
  const tabs = panel.getByRole('tab')
  await expect(tabs).toHaveText(['Sell for'])
  const rows = panel.locator('[data-sell-row]')
  await expect(rows).toHaveCount(2, { timeout: 20_000 })
  await expect(rows.locator('[data-item-tip]')).toHaveText(['Orb of Annulment', 'Orb of Alchemy'])
  await expect(rows.locator('[data-sell-for-cell]')).toHaveText(['exalts', 'exalts'])
  // Annulment's +35% is past 30%; Alchemy is over 100 to a divine, but its +4% shows.
  await expect(rows.locator('[data-sell-gap]')).toHaveText(['check in game', '+4%'])
  await expect(panel.locator('[data-sell-row][data-unsure]')).toHaveCount(0)
  await expect(rows.nth(0).locator('[data-sell-gap]')).toHaveAttribute('title', /Sold for exalts: 20\.8ex each on average/)
  await expect(panel.getByText(/sell it for divines, or for exalts\?/)).toBeVisible()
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
