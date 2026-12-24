// The flips panel on recorded poe.ninja prices: the verdict, each view, the
// Threads, Delirium and Oils tabs, and Settings weights.
import type { Page } from '@playwright/test'
import { test, expect, fixtureText } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

// Each test boots its own overlay: the file's tests can spread over workers
// and shards (one file alone otherwise sets how short a shard can be).
test.describe.configure({ mode: 'parallel' })

const DENSE = '**/poe.ninja/poe1/api/economy/current/dense/overviews*'
const EXCHANGE = '**/poe.ninja/poe1/api/economy/exchange/current/overview*'
// Allflame prices, 5 Nov 2026: chaos, and chaos traded in the last day.
const ORBS: Array<[string, number, number]> = [
  ["Armoursmith's Delirium Orb", 12.3, 812],
  ["Jeweller's Delirium Orb", 16.89, 1866],
  ["Blacksmith's Delirium Orb", 17.1, 1607],
  ['Whispering Delirium Orb', 7, 70],
  ['Fine Delirium Orb', 37.55, 5701],
  ["Diviner's Delirium Orb", 34.6, 496]
]
// Covens prices, 22 Nov 2026.
const THREADS: Array<[string, number, number]> = [
  ['Legion Thread', 4, 414436],
  ['Abyss Thread', 3.6, 325490],
  ['Bestiary Thread', 2.7, 215574],
  ['Ultimatum Thread', 2.1, 218292],
  ['Blight Thread', 0.7, 45841],
  ['Breach Thread', 0.4, 18055],
  ['Ritual Thread', 0.4, 19891],
  ['Betrayal Thread', 0.3, 12489],
  ['Incursion Thread', 0.3, 10958],
  ['Expedition Thread', 0.2, 10978]
]
const OILS: Array<[string, number, number]> = [
  ['Violet Oil', 1.46, 124],
  ['Crimson Oil', 6.11, 437],
  ['Black Oil', 13.38, 1111],
  ['Opalescent Oil', 43.82, 402]
]

function exchangeFeed (rows: Array<[string, number, number]>) {
  return {
    core: { primary: 'chaos', items: [], rates: {} },
    items: rows.map(([name]) => ({ id: name, name })),
    lines: rows.map(([name, primaryValue, volumePrimaryValue]) => ({ id: name, primaryValue, volumePrimaryValue }))
  }
}

async function routePrices (overlay: { page: Page }) {
  const dense = JSON.parse(fixtureText('http/poe.ninja/poe1/api/economy/current/dense/overviews.json'))
  dense.itemOverviews.push(
    { type: 'DeliriumOrb', lines: ORBS.map(([name, chaos]) => ({ name, chaos, graph: [] })) },
    { type: 'Oil', lines: OILS.map(([name, chaos]) => ({ name, chaos, graph: [] })) },
    { type: 'Thread', lines: THREADS.map(([name, chaos]) => ({ name, chaos, graph: [] })) }
  )
  dense.currencyOverviews[0].lines.push({ name: 'Primal Crystallised Lifeforce', chaos: 0.033, graph: [] })
  await overlay.page.route(DENSE, route => route.fulfill({ json: dense }))
  await overlay.page.route(EXCHANGE, route => {
    const type = new URL(route.request().url()).searchParams.get('type')
    const rows = type === 'DeliriumOrb' ? ORBS : type === 'Oil' ? OILS : type === 'Thread' ? THREADS : []
    return route.fulfill({ json: exchangeFeed(rows) })
  })
}

test('flips: the Threads tab shows each recipe as a range, not an average', async ({ overlay }) => {
  await routePrices(overlay)
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-scarab-flip', wmWants: 'show' }] })
  const panel = overlay.widget('woke-scarab-flip')

  // No scarab tab in 3.30; Threads comes first.
  await expect(panel.getByRole('tab', { name: 'Scarabs' })).toHaveCount(0)
  const verdict = panel.locator('[data-flip-range]')
  await expect(verdict).toContainText('No odds measured')
  await expect(verdict).toContainText(/from Expedition at 0\.2 ?c to Legion at 4 ?c/)
  // The range note is an amber chip in the verdict; its sentence is the hover.
  await expect(verdict.locator('[data-flip-note="range"] > span[title]')).toHaveAttribute('title', /worst and best result, not an average/)
  await expect(panel.locator('[data-flip-recipe]')).toHaveCount(0)
  await expect(panel.getByText('Cost of 3')).toBeVisible()
  await expect(panel.getByText('Gives back')).toBeVisible()
  // A Thread can't give itself back: Expedition's worst is the next cheapest.
  const expedition = panel.locator('.w-row').filter({ hasText: 'Expedition' })
  await expect(expedition.locator('> :nth-child(3)')).toHaveText('0.6')
  await expect(expedition.locator('> :nth-child(3) img[alt="c"]')).toHaveCount(1)
  await expect(expedition.getByText(/^0\.3–4 ?c$/)).toBeVisible()
  // Frayed Thread has no price: it opens to any Thread, so its range, as a chip
  // with its art (the item tooltip) and the sentence in the hover.
  const opener = verdict.locator('[data-flip-note="opener"]')
  await expect(opener).toContainText(/opens 0\.2–4 ?c/)
  await expect(opener.locator('> span[title]')).toHaveAttribute('title', /^Frayed Thread opens to any thread, worth 0\.2 ?c to 4 ?c\./)
  await expect(opener.locator('img[data-item-tip]')).toHaveCount(1)
  await expect(panel.getByText(/on average/)).toHaveCount(0)
  // Footer: the weights' source as a chip, a Weights button and the freshness dot.
  const foot = panel.locator('[data-flip-source]')
  await expect(foot).toContainText('None measured')
  await expect(foot).toHaveAttribute('title', /every Thread counts as equally likely/)
  await expect(panel.getByRole('button', { name: 'Weights', exact: true })).toBeVisible()
  await expect(panel.locator('[data-age-dot]')).toBeVisible()
  // No odds to show.
  await expect(panel.getByRole('button', { name: 'Odds', exact: true })).toHaveCount(0)
  await overlay.snap('flips-threads-range')
})

test('flips: a Harvest reroll tab and a known-result tab', async ({ overlay }) => {
  await routePrices(overlay)

  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-scarab-flip', wmWants: 'show' }] })
  const panel = overlay.widget('woke-scarab-flip')

  await panel.getByRole('tab', { name: 'Delirium', exact: true }).click()
  // The verdict is a recipe strip: an orb plus Primal lifeforce in, the average
  // out, and the count worth it as a chip; the sentence is its hover.
  const recipe = panel.locator('[data-flip-recipe]')
  await expect(recipe).toHaveAttribute('title', /\d+ orbs? worth rerolling\. A reroll returns .* on average, for 1 ?c of Primal lifeforce\./)
  await expect(recipe.locator('[data-recipe-in] img[data-item-tip]')).toHaveCount(2)
  await expect(recipe.locator('[data-recipe-in]')).toContainText('×1')
  await expect(recipe.locator('[data-recipe-out]')).toContainText('avg')
  // A pool gives a random item: a die, not one item's art.
  await expect(recipe.locator('[data-recipe-out] .fa-dice')).toHaveAttribute('title', 'A random item from the pool')
  await expect(recipe.locator('[data-recipe-out] img[data-item-tip]')).toHaveCount(0)
  await expect(recipe.locator('[data-flip-worth]')).toContainText(/^\d+ worth it$/)
  // Supply is three signal bars, the word in the hover and the label.
  const bars = panel.locator('.w-row:not(.w-row--head) [data-supply]')
  expect(await bars.count()).toBeGreaterThan(1)
  await expect(bars.first()).toHaveAttribute('aria-label', /^Supply: (High|Medium|Low|None)$/)
  await expect(bars.first()).toHaveAttribute('title', /^Supply: (High|Medium|Low|None)/)
  // The Odds view opens with a stat strip: the average first, half under it.
  await panel.getByRole('button', { name: 'Odds', exact: true }).click()
  const strip = panel.locator('[data-flip-odds] [data-stat-strip]')
  await expect(strip.locator('[data-stat="Average"]')).toHaveAttribute('title', /^Average sale before rerolls: /)
  await expect(strip.locator('[data-stat="Half under"]')).toBeVisible()
  await expect(panel.getByText(/Half return/)).toHaveCount(0)
  await panel.getByRole('button', { name: 'Buy list', exact: true }).click()
  // The cost lives in settings, not on the panel.
  await expect(panel.getByText('Primal / item')).toHaveCount(0)
  await expect(panel.getByText("Armoursmith's", { exact: true })).toBeVisible()
  await overlay.snap('flips-delirium-harvest')

  // A known result has no odds to show.
  await panel.getByRole('tab', { name: 'Oils', exact: true }).click()
  await expect(panel.locator('[data-flip-recipe]')).toHaveAttribute('title', /\d+ oils? worth upgrading\./)
  // 3 of a tier in, 1 of the next out.
  await expect(panel.locator('[data-flip-recipe] [data-recipe-in]')).toContainText('×3')
  await expect(panel.locator('[data-flip-recipe] [data-recipe-out] img[data-item-tip]')).toHaveCount(1)
  await expect(panel.getByText('Black to Opalescent Oil', { exact: true })).toBeVisible()
  // (43.82 - 3 x 13.38) / 3, per oil put in.
  await expect(panel.locator('.w-row').filter({ hasText: 'Black to Opalescent Oil' }).getByText(/^\+1\.2 ?c$/)).toBeVisible()
  await expect(panel.getByRole('button', { name: 'Odds', exact: true })).toHaveCount(0)
  await overlay.snap('flips-oils-upgrade')
})

test('flips: headers sort the buy list, profit each first', async ({ overlay }) => {
  await routePrices(overlay)
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-scarab-flip', wmWants: 'show' }] })
  const panel = overlay.widget('woke-scarab-flip')
  await panel.getByRole('tab', { name: 'Delirium', exact: true }).click()
  await expect(panel.locator('[data-flip-worth]')).toBeVisible()

  const body = panel.locator('.w-row:not(.w-row--head)')
  const column = async (n: number) => await body.locator(`> :nth-child(${n})`).allInnerTexts()
  const numbers = (cells: string[]) => cells.map(c => Number.parseFloat(c.replace(/[^\d.]/g, '')))
  const descending = (list: number[]) => list.every((v, i) => i === 0 || list[i - 1] >= v)

  const profit = numbers(await column(3))
  expect(profit.length).toBeGreaterThan(1)
  expect(descending(profit)).toBe(true)
  await overlay.snap('flips-sorted-profit')

  await panel.getByRole('button', { name: 'Profit each, sorted descending' }).click()
  await expect(panel.getByRole('button', { name: 'Profit each, sorted ascending' })).toBeVisible()
  expect(descending(numbers(await column(3)).reverse())).toBe(true)

  await panel.getByRole('button', { name: 'Sort by Orb' }).click()
  const names = await column(1)
  expect(names).toEqual([...names].sort((a, b) => a.localeCompare(b, 'en')))

  await panel.getByRole('button', { name: 'Sort by Supply' }).click()
  const rank = { High: 4, Medium: 3, Low: 2, None: 1 }
  const supply = (await body.locator('> :nth-child(4) [data-supply]').evaluateAll(els => els.map(e => e.getAttribute('data-supply') ?? ''))).map(c => rank[c as keyof typeof rank])
  expect(supply.every(Boolean)).toBe(true)
  expect(descending(supply)).toBe(true)
  await overlay.snap('flips-sorted-supply')
})

test('flips: the lifeforce cost set in settings changes the panel, and blank goes back to the default', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await routePrices(overlay)
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-scarab-flip', wmWants: 'show' }] })
  const panel = overlay.widget('woke-scarab-flip')
  await panel.getByRole('tab', { name: 'Delirium', exact: true }).click()
  // 30 Primal at 0.033c: in the recipe strip and its hover.
  const recipe = panel.locator('[data-flip-recipe]')
  await expect(recipe).toHaveAttribute('title', /for 1 ?c of Primal lifeforce/)
  await expect(recipe.locator('[data-recipe-cost]')).toHaveText(/^1 ?c$/)

  await overlay.widget('menu').locator('.fa-cog').click()
  const settings = overlay.widget('settings')
  await settings.getByText('Market & flips', { exact: true }).first().click()
  const input = settings.locator('[data-setting="Lifeforce per item for Harvest rerolls"] input')
  // The panel stays mounted but hidden while settings are open.
  await input.fill('100')
  await overlay.snap('flips-settings-lifeforce')
  await expect(recipe).toHaveAttribute('title', /for 3\.3 ?c of Primal lifeforce/)

  await input.fill('')
  await expect(recipe).toHaveAttribute('title', /for 1 ?c of Primal lifeforce/)
  await expect(input).toHaveValue('')
})

test('flips: Settings sets your own Thread weight', async ({ overlay }) => {
  await routePrices(overlay)
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-scarab-flip', wmWants: 'show' }] })

  const panel = overlay.widget('woke-scarab-flip')
  // No odds measured: a range until you set a weight of your own.
  await expect(panel.locator('[data-flip-range]')).toBeVisible()

  await panel.getByRole('button', { name: 'Weights', exact: true }).click()
  const weights = overlay.page.locator('[data-flip-weights]')
  await expect(weights).toBeInViewport()
  const legion = weights.getByLabel('Legion', { exact: true })
  const line = legion.locator('xpath=..')
  await expect(line.getByText('Estimated')).toBeVisible()
  await legion.fill('25')
  await legion.blur()
  await expect(legion).toHaveValue('25')
  await expect(line.getByText('Yours')).toBeVisible()
  await expect(panel.locator('[data-flip-source]')).toContainText(/9 estimated, 1 yours/)
  await overlay.snap('flips-weights')

  await line.getByRole('button', { name: 'Reset' }).click()
  await expect(line.getByText('Estimated')).toBeVisible()
  await expect(panel.locator('[data-flip-range]')).toBeAttached()
})

test('flips: Ctrl+Space says whether a Thread is worth flipping', async ({ overlay }) => {
  await routePrices(overlay)
  await overlay.boot({ widgets: [{ wmType: 'woke-scarab-flip' }] })
  await overlay.pressHotkey('Ctrl + Space')
  const search = overlay.widget('woke-search')
  const box = search.getByRole('textbox', { name: 'Search', exact: true })
  const result = search.getByRole('button', { name: /Flip Expedition Thread/ }).first()
  await expect(async () => {
    await box.fill('expedition thread')
    await expect(result).toBeVisible({ timeout: 500 })
  }).toPass({ timeout: 20_000 })
  await result.click()
  await expect(search.getByText('One recipe')).toBeVisible()
  await expect(search.getByText('costs 0.6 c, gives back 0.3 c to 4 c', { exact: true })).toBeVisible()
  await overlay.snap('search flips thread')
})

test('flips: a panel left on the old Sell for tab opens on the first one', async ({ overlay }) => {
  await routePrices(overlay)
  await overlay.boot({ overlayActive: true, widgets: [{ wmType: 'woke-scarab-flip', wmWants: 'show', family: 'sell-for', sellSort: { key: 'gap', dir: 'asc' } } as never] })
  const panel = overlay.widget('woke-scarab-flip')
  await expect(panel.getByRole('tab').first()).toHaveAttribute('aria-selected', 'true')
  await expect(panel.getByRole('tab', { name: 'Sell for' })).toHaveCount(0)
  await expect(panel.locator('[data-flip-source]')).toBeVisible()
  expect(overlay.errors).toEqual([])
})

// Flips is PoE 1's: a PoE 1 player's open panel is nowhere in PoE 2.
test('flips: PoE 2 has no Flips anywhere, and the PoE 1 setup is kept', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({
    game: 'poe2',
    overlayActive: true,
    patch: poe2League,
    widgets: [{ wmType: 'woke-scarab-flip', wmWants: 'show', family: 'oils' } as never, { wmType: 'woke-market-tracker' }, { wmType: 'woke-essence-scan' }, { wmType: 'woke-map-mods' }]
  })
  const menu = overlay.widget('menu')
  await menu.getByRole('button', { name: 'All tools', exact: true }).click()
  const launcher = overlay.page.locator('[class*="launcher"]')
  await expect(launcher.locator('[class*="_row_"]').filter({ hasText: 'Market' }).first()).toBeVisible()
  await expect(launcher.locator('[class*="_row_"]').filter({ hasText: 'Flips' })).toHaveCount(0)
  await overlay.snap('poe2 all tools without flips')
  await overlay.page.mouse.click(1700, 900)
  await expect(launcher).toHaveCount(0)
  await expect(overlay.widget('woke-scarab-flip')).toHaveCount(0)
  await expect(overlay.dockIcon('scarab-flip')).toHaveCount(0)

  if (!await menu.locator('.fa-cog').isVisible()) await overlay.pressHotkey('Shift + Space')
  await menu.locator('.fa-cog').click()
  const settings = overlay.widget('settings')
  await settings.getByText('Market', { exact: true }).first().click()
  await expect(settings.getByText('Lowest price in Movers')).toBeVisible()
  await expect(settings.getByText(/flips|lifeforce|sell discount|not on your overlay/i)).toHaveCount(0)
  await overlay.snap('poe2 settings market page')
  await settings.getByText('Hotkeys', { exact: true }).first().click()
  await expect(settings.locator('[data-hotkey-label]').first()).toBeVisible()
  await expect(settings.locator('[data-hotkey-label^="Flips"]')).toHaveCount(0)
  // A PoE 1 tool's keys stay listed, with no arrow to a page this game lacks.
  const arrow = (key: string) => settings.locator(`[data-hotkey-label="${key}"]`).getByTitle(/^Open .* settings$/)
  await expect(arrow('Price check')).toBeVisible()
  await expect(settings.locator('[data-hotkey-label="Essence scan on / off"]')).toBeVisible()
  await expect(arrow('Essence scan on / off')).toHaveCount(0)
  // Search has no module of its own: its page is in both games.
  await settings.getByText('Search', { exact: true }).first().click()
  await expect(settings.getByText('What search shows')).toBeVisible()
  await settings.getByText('Map mods', { exact: true }).first().click()
  await expect(settings.getByText('Hotkey: check hovered map')).toBeVisible()
  await expect(settings.getByText(/How profiles work|Juice weights/)).toHaveCount(0)
  await settings.getByText('Price check', { exact: true }).first().click()
  await expect(settings.getByText('Mods ticked on rares')).toBeVisible()
  await overlay.snap('poe2 settings price check page')
  await expect(settings.getByText('Disenchant or sell')).toHaveCount(0)
  expect(overlay.savedWidget('woke-scarab-flip')).toMatchObject({ family: 'oils' })
  expect(overlay.errors).toEqual([])
})
