// Search: the palette on its hotkey, prices in the launcher, and the Market
// tracker's search row with the corrupted filter, on recorded poe.ninja prices.
import fs from 'fs'
import { fileURLToPath } from 'url'
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

// Each test boots its own overlay: the file's tests can spread over workers
// and shards (one file alone otherwise sets how short a shard can be).
test.describe.configure({ mode: 'parallel' })

const SEARCH_KEY = 'Ctrl + Space'

// Prices are saved a moment after they load.
async function waitForPrices (overlay: Overlay) {
  const panel = overlay.widget('woke-search')
  const box = panel.getByRole('textbox', { name: 'Search', exact: true })
  await expect(async () => {
    await box.fill('headhunter')
    await expect(panel.getByRole('button', { name: /Headhunter/ }).first()).toBeVisible({ timeout: 500 })
  }).toPass({ timeout: 20_000 })
  return { panel, box }
}

function bootOptions () {
  return {
    widgets: [{ wmType: 'woke-market-tracker', wmTitle: 'Market', anchor: { pos: 'tl', x: 40, y: 30 } }]
  }
}

test('the hotkey opens the palette ready to type, and Esc leaves it', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot(bootOptions())
  await overlay.showScreen('screens/map-real-01.png')
  expect(overlay.app.registeredHotkeys()).toContain('Ctrl+Space')

  await overlay.pressHotkey(SEARCH_KEY)
  const palette = overlay.widget('woke-search')
  const box = palette.getByRole('textbox', { name: 'Search', exact: true })
  await expect(box).toBeVisible()
  await expect(box).toBeFocused()
  await overlay.snap('search-opened')

  // Keys go straight to the box.
  await overlay.page.keyboard.type('headh')
  await expect(box).toHaveValue('headh')

  await box.press('Escape')
  await expect(box).toBeHidden()

  // The same key closes it, since global hotkeys are off while it has the keyboard.
  await overlay.pressHotkey(SEARCH_KEY)
  await expect(box).toBeFocused()
  await overlay.page.keyboard.press('Control+Space')
  await expect(box).toBeHidden()
})

test('the palette drags by its search bar and keeps the spot', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot(bootOptions())
  await overlay.showScreen('screens/map-real-01.png')
  await overlay.pressHotkey(SEARCH_KEY)
  const palette = overlay.widget('woke-search')
  const panel = palette.locator('[data-w-panel]')
  const box = palette.getByRole('textbox', { name: 'Search', exact: true })
  await expect(box).toBeVisible()
  // Measured once it has risen into place (it opens with a short rise).
  await overlay.motionDone()
  const before = (await panel.boundingBox())!
  // The bar's own edge, left of the magnifier: not the input or a button.
  const bar = (await palette.locator('[data-search-palette] [data-widget-drag]').boundingBox())!
  const page = overlay.page
  await page.mouse.move(bar.x + 4, bar.y + bar.height / 2)
  await page.mouse.down()
  await page.mouse.move(bar.x + 4 - 300, bar.y + bar.height / 2 + 150, { steps: 8 })
  await page.mouse.up()
  await overlay.motionDone()
  const after = (await panel.boundingBox())!
  expect(Math.abs(after.x - (before.x - 300))).toBeLessThan(12)
  expect(Math.abs(after.y - (before.y + 150))).toBeLessThan(12)
  await expect(box).toBeFocused()

  // Closed and opened again, it opens where you left it.
  await page.keyboard.press('Escape')
  await expect(panel).toBeHidden()
  await overlay.pressHotkey(SEARCH_KEY)
  await expect(panel).toBeVisible()
  await overlay.motionDone()
  const again = (await panel.boundingBox())!
  expect(Math.abs(again.x - after.x)).toBeLessThan(4)
  expect(Math.abs(again.y - after.y)).toBeLessThan(4)
})

test('prices are grouped, and the detail shows every variant and its actions', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot(bootOptions())
  await overlay.showScreen('screens/map-real-01.png')
  await overlay.pressHotkey(SEARCH_KEY)
  const { panel, box } = await waitForPrices(overlay)

  await expect(panel.getByRole('button', { name: /^Trade site/ })).toBeVisible()
  await expect(panel.getByRole('button', { name: 'Wiki', exact: true })).toBeVisible()
  await expect(panel.getByRole('button', { name: /^Price check/ })).toBeVisible()
  // Price check leads (Enter), then Trade site (Alt+Enter); Open in Market comes last, as a quiet link.
  const acts = panel.locator('[data-item-actions] button')
  await expect(acts.first()).toContainText('Price check')
  await expect(acts.nth(1)).toContainText('Trade site')
  await expect(acts.last()).toHaveText('Market')
  await expect(panel.getByRole('button', { name: 'Copy name', exact: true })).toBeVisible()
  await overlay.snap('search-unique')

  // Alt+Enter: the trade site, not the Market window.
  await overlay.page.evaluate(() => {
    const w = window as unknown as { open: (url: string) => null, __opened?: string }
    w.open = (url: string) => { w.__opened = url; return null }
  })
  await box.press('Alt+Enter')
  const opened = await overlay.page.evaluate(() => (window as unknown as { __opened?: string }).__opened ?? '')
  expect(opened).toContain('/trade/search/')

  // A gem: the Vaal orb button narrows it to corrupted variants.
  await box.fill('enlighten')
  await expect(panel.getByText('4/20c').first()).toBeVisible()
  await panel.getByRole('button', { name: /Corrupted gems are shown/ }).click()
  // The filter's click leaves the keyboard on the box.
  await expect(box).toBeFocused()
  await expect(panel.getByText('4/20c').first()).toBeVisible()
  await panel.getByRole('button', { name: /Only corrupted gems/ }).click()
  await expect(panel.getByText('4/20c').first()).toBeHidden()
  await panel.getByRole('button', { name: /Corrupted gems are hidden/ }).click()
  await expect(panel.getByText('4/20c').first()).toBeVisible()

  // Tools and settings are found too, and an item with no price gets links.
  // Filtered out isn't the same as having no price.
  await box.fill('headhunter')
  await panel.getByRole('button', { name: /Corrupted gems are shown/ }).click()
  await expect(panel.getByText('No poe.ninja price yet')).toHaveCount(1) // Replica Headhunter only
  await panel.getByRole('button', { name: /Only corrupted gems/ }).click()
  await panel.getByRole('button', { name: /Corrupted gems are hidden/ }).click()

  await box.fill('market')
  await expect(panel.getByRole('button', { name: /Market\s*Tool/ })).toBeVisible()
  await expect(panel.getByRole('button', { name: /Market & flips\s*Settings page/ })).toBeVisible()
  await overlay.snap('search-tools')

  await box.fill('astral plate')
  // Its uniques sit under it (base-uniques.spec.ts): the base's own row first.
  await expect(panel.getByRole('button', { name: /^Astral Plate/ }).first()).toBeVisible()
  await expect(panel.getByText('poe.ninja has no saved price')).toBeVisible()
  await overlay.snap('search-no-price')

  expect(overlay.errors).toEqual([])
})

test('the launcher lists prices, and a click opens the palette on them', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot({ ...bootOptions(), overlayActive: true })
  const rail = overlay.widget('menu')
  await rail.getByRole('button', { name: 'All tools' }).click()
  const box = overlay.page.getByRole('textbox', { name: 'Find a tool or an item, or paste an item' })
  await expect(async () => {
    await box.fill('headhunter')
    await expect(overlay.page.getByRole('button', { name: /Headhunter/ })).toBeVisible({ timeout: 500 })
  }).toPass({ timeout: 20_000 })
  await overlay.snap('search-launcher')

  await overlay.page.getByRole('button', { name: /Headhunter/ }).click()
  const palette = overlay.widget('woke-search')
  await expect(palette.getByRole('textbox', { name: 'Search', exact: true })).toHaveValue('Headhunter')
  await expect(palette.getByRole('button', { name: /^Trade site/ })).toBeVisible()
  expect(overlay.errors).toEqual([])
})

test('Market searches every price, whatever the filters', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot({
    ...bootOptions(),
    overlayActive: true,
    widgets: [{ wmType: 'woke-market-tracker', wmTitle: 'Market', wmWants: 'show', anchor: { pos: 'tl', x: 40, y: 30 } }]
  })
  const panel = overlay.widget('woke-market-tracker')
  // The search over every price is on Movers; the window opens on Prices.
  await panel.getByRole('tab', { name: 'Movers' }).click()
  const box = panel.getByPlaceholder('Search every price')
  await expect(box).toBeVisible()
  await expect(async () => {
    await box.fill('enlighten')
    await expect(panel.getByText('Enlighten Support')).toBeVisible({ timeout: 500 })
  }).toPass({ timeout: 20_000 })
  await expect(panel.getByText(/prices? for "enlighten"/)).toBeVisible()
  await expect(panel.getByRole('combobox')).toBeHidden()
  await overlay.snap('market-search')

  await panel.getByRole('button', { name: /Corrupted gems are shown/ }).click()
  await expect(panel.getByRole('button', { name: /Only corrupted gems/ })).toBeVisible()
  await overlay.snap('market-search-corrupted')

  // Watching from a result.
  await panel.getByTitle('Add to watchlist').first().click()
  await box.fill('')
  await expect(panel.getByRole('combobox')).toBeVisible()
  await panel.getByRole('tab', { name: /Watchlist/ }).click()
  await expect(panel.getByText('Enlighten Support')).toBeVisible()
  expect(overlay.errors).toEqual([])
})

test('hovering a result shows the item, with its price or its range', async ({ overlay }) => {
  await overlay.boot(bootOptions())
  await overlay.pressHotkey(SEARCH_KEY)
  const { panel, box } = await waitForPrices(overlay)
  const tip = overlay.page.getByRole('tooltip')

  // Not yet selected, so the hover is all that shows it.
  await box.fill('headhunter')
  await panel.getByRole('button', { name: /Headhunter/ }).first().hover()
  await expect(tip).toContainText('Headhunter')
  await expect(tip).toContainText('Leather Belt')
  await overlay.snap('search result tooltip')

  // Several prices: the range, not one of them picked at random.
  await box.fill('enlighten')
  await panel.getByRole('button', { name: /Enlighten Support/ }).first().hover()
  await expect(tip).toContainText(/\d+ prices/)
  await expect(tip).toContainText(' to ')
  await expect(tip).not.toContainText(' 7d')

  // An item with no price is still an item.
  await box.fill('undying flesh talisman')
  await panel.getByRole('button', { name: /Undying Flesh Talisman/ }).hover()
  await expect(tip).toContainText('Undying Flesh Talisman')

  // Tools aren't items.
  await box.fill('market')
  await panel.getByRole('button', { name: /Market/ }).first().hover()
  await expect(tip).toHaveCount(0)
})

test('currency maths and countdowns answer first, and the web is always offered', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot(bootOptions())
  await overlay.showScreen('screens/map-real-01.png')
  await overlay.pressHotkey(SEARCH_KEY)
  const { panel, box } = await waitForPrices(overlay)

  await box.fill('3 div')
  const first = panel.locator('[data-selected]')
  await expect(first).toContainText(/3 Divine Orb = [\d,.]+ c/)
  await expect(panel.getByRole('button', { name: /^Copy / })).toBeVisible()
  await expect(panel.getByText(/Search poewiki for "3 div"/)).toBeVisible()
  await overlay.snap('search-currency-maths')

  await box.fill('lab reset')
  await expect(first).toContainText(/Lab layout resets in/)
  await overlay.snap('search-lab-reset')
})

test('a boss card shows its entry and drops, and an item says where it drops', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot(bootOptions())
  await overlay.showScreen('screens/map-real-01.png')
  await overlay.pressHotkey(SEARCH_KEY)
  const { panel, box } = await waitForPrices(overlay)

  await box.fill('uber maven')
  await expect(panel.locator('[data-selected]')).toContainText('Uber Maven')
  await expect(panel.getByText(/4 × Reality Fragment/)).toBeVisible()
  await overlay.snap('search-boss')

  await box.fill('progenesis')
  await expect(panel.getByText(/Progenesis drops from/)).toBeVisible()
  await panel.getByText(/Progenesis drops from/).click()
  await overlay.snap('search-where-it-drops')
})

test('a div card compares its full set with the reward', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot(bootOptions())
  await overlay.showScreen('screens/map-real-01.png')
  await overlay.pressHotkey(SEARCH_KEY)
  const { panel, box } = await waitForPrices(overlay)

  await box.fill('the doctor')
  const set = panel.getByText(/^The Doctor: /)
  await expect(set).toBeVisible()
  await set.click()
  await expect(panel.getByText('Full set: 8 cards')).toBeVisible()
  await expect(panel.getByText('Reward: Headhunter')).toBeVisible()
  await overlay.snap('search-card-set')
})

test('a vendor recipe shows what to sell and what you get', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot(bootOptions())
  await overlay.showScreen('screens/map-real-01.png')
  await overlay.pressHotkey(SEARCH_KEY)
  const { panel, box } = await waitForPrices(overlay)

  await box.fill('6 link')
  const recipe = panel.getByText('20 × Orb of Fusing').first()
  await expect(recipe).toBeVisible()
  await recipe.click()
  await expect(panel.getByText('An item with 6 linked sockets', { exact: true })).toBeVisible()
  await overlay.snap('search-recipe')
})

// poe.ninja's oil prices as recorded (Covens), added to the fake overview for
// this test only, so the other specs' prices stay as they were.
const DENSE = fileURLToPath(new URL('../fixtures/http/poe.ninja/poe1/api/economy/current/dense/overviews.json', import.meta.url))
const RECORDED = fileURLToPath(new URL('../fixtures/drops/poe1-prices.json', import.meta.url))
function oilOverview (): string {
  const items = (JSON.parse(fs.readFileSync(RECORDED, 'utf8')) as { items: Array<[string, string, string, number]> }).items
  return JSON.stringify({ type: 'Oil', lines: items.filter(i => i[0] === 'Oil').map(i => ({ name: i[1], chaos: i[3], graph: [0, 0, 0, 0, 0, 0, 0] })) })
}

test('amulet anoints list their oils with prices, cheapest first', async ({ overlay }) => {
  const recorded = fs.readFileSync(DENSE, 'utf8')
  await overlay.page.route('**/dense/overviews*', (route) => route.fulfill({
    contentType: 'application/json',
    body: recorded.replace(/"itemOverviews":\[/, () => `"itemOverviews":[${oilOverview()},`)
  }))
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot(bootOptions())
  await overlay.showScreen('screens/map-real-01.png')
  await overlay.pressHotkey(SEARCH_KEY)
  const { panel, box } = await waitForPrices(overlay)

  // The tree loads when the palette is idle: type until the card comes.
  await expect(async () => {
    await box.fill('anoint maximum life')
    await panel.getByText('Anoints: maximum life').first().click({ timeout: 1000 })
    await expect(panel.locator('table').first()).toBeVisible({ timeout: 1000 })
  }).toPass({ timeout: 20_000 })
  const table = panel.locator('table').first()
  await expect(table.locator('th').nth(2)).toHaveText('Cost')
  // Each oil is its item, with its own price beside it.
  const oil = table.locator('[data-item-tip]').first()
  await expect(oil).toBeVisible()
  await expect(table.locator('tbody tr').first().locator('[data-item-tip]')).toHaveCount(3)
  // Each oil shows its game art before its short name, in recipe order (Guy, Dec 3).
  const oils = table.locator('tbody tr').first().locator('[data-cell-item]')
  await expect(oils.locator('img.w-game-icon')).toHaveCount(3)
  for (let i = 0; i < 3; i++) {
    await expect(oils.nth(i).locator('img')).toHaveAttribute('src', /\S/)
    expect(await oils.nth(i).getAttribute('aria-label')).toMatch(/ Oil$/)
    await expect.poll(() => oils.nth(i).locator('img').evaluate(el => (el as HTMLImageElement).naturalWidth)).toBeGreaterThan(0)
  }
  // The recorded oil prices give the cheapest life anoint a total at the row's end.
  await expect(table.locator('tbody tr').first().locator('td').nth(2)).not.toHaveText('—')
  await overlay.snap('search-anoint-oils')

  // Sort: Cost · Name, Cost first; Name re-runs the search A to Z.
  await expect(panel.getByText('Sort:')).toBeVisible()
  await panel.getByRole('button', { name: 'Sort by Name', exact: true }).click()
  await expect(box).toHaveValue('anoint maximum life by name')
  await expect(panel.getByText(/notables · by name/).first()).toBeVisible()
  await expect(panel.locator('table tbody tr').first()).toContainText('Barbarism')
  await panel.getByText('Sort:').scrollIntoViewIfNeeded()
  await overlay.snap('search-anoint-by-name')

  await box.fill('anoint')
  await panel.getByText('Anoints: cheapest amulet anoints').first().click()
  await expect(panel.getByText('Clear Oil', { exact: true })).toBeVisible()
  await overlay.snap('search-anoint-cheapest')
})

test('a bench mod lists its tiers, and a Harvest craft its lifeforce', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot(bootOptions())
  await overlay.showScreen('screens/map-real-01.png')
  await overlay.pressHotkey(SEARCH_KEY)
  const { panel, box } = await waitForPrices(overlay)

  await box.fill('life ring')
  const bench = panel.getByText('+# to maximum Life', { exact: true }).first()
  await expect(bench).toBeVisible()
  await bench.click()
  await expect(panel.getByRole('cell', { name: '41–55' })).toBeVisible()
  await expect(panel.getByRole('cell', { name: '56–70' })).toHaveCount(0)
  await overlay.snap('search-bench')

  await box.fill('cold to fire')
  const swap = panel.getByText('Cold Damage mod to Fire Damage', { exact: true }).first()
  await expect(swap).toBeVisible()
  await swap.click()
  await expect(panel.getByText('1 × Crystallised Rancour')).toBeVisible()
  await expect(panel.getByText('Total', { exact: true })).toBeVisible()
  await overlay.snap('search-harvest')
})

test('a gem says where to get it in the campaign', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot(bootOptions())
  await overlay.showScreen('screens/map-real-01.png')
  await overlay.pressHotkey(SEARCH_KEY)
  const { panel, box } = await waitForPrices(overlay)

  await box.fill('leap slam')
  const card = panel.getByText('Where to get Leap Slam', { exact: true })
  await expect(card).toBeVisible()
  await card.click()
  await expect(panel.getByText('Quest reward (free)')).toBeVisible()
  await overlay.snap('search-gem')
})

test('a keystone says what it does, and a Betrayal member lists their rewards', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot(bootOptions())
  await overlay.showScreen('screens/map-real-01.png')
  await overlay.pressHotkey(SEARCH_KEY)
  const { panel, box } = await waitForPrices(overlay)

  await box.fill('resolute tech')
  const key = panel.getByText('Resolute Technique', { exact: true }).first()
  await expect(key).toBeVisible()
  await key.click()
  await expect(panel.getByText('Never deal Critical Strikes')).toBeVisible()
  await overlay.snap('search-keystone')

  await box.fill('aisling')
  await expect(panel.getByText('Research: Crafting bench: veiled chaos', { exact: true })).toBeVisible()
  await overlay.snap('search-betrayal')
})

test('the ? button lists things to try, and picking one searches it', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot(bootOptions())
  await overlay.showScreen('screens/map-real-01.png')
  await overlay.pressHotkey(SEARCH_KEY)
  const { panel, box } = await waitForPrices(overlay)

  await box.fill('')
  await panel.getByRole('button', { name: 'What can I search for?' }).click()
  await expect(box).toHaveValue('?')
  await expect(panel.getByText('Things to try', { exact: true })).toBeVisible()
  await overlay.snap('search-help')
  await panel.getByText('rustic sash', { exact: true }).dblclick()
  await expect(box).toHaveValue('rustic sash')
  await expect(panel.locator('[data-selected]')).toContainText('physical damage')
})

test('an empty search box shows things to try', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot(bootOptions())
  await overlay.showScreen('screens/map-real-01.png')
  await overlay.pressHotkey(SEARCH_KEY)
  const { panel, box } = await waitForPrices(overlay)

  await box.fill('')
  await expect(panel.getByText('Things to try', { exact: true })).toBeVisible()
  await expect(panel.getByText('the doctor', { exact: true })).toBeVisible()
  await expect(panel.getByText(/^1 Mirror of Kalandra = /)).toBeVisible()
  await overlay.snap('search-empty')
})

test('a base lists its uniques with their prices', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot(bootOptions())
  await overlay.showScreen('screens/map-real-01.png')
  await overlay.pressHotkey(SEARCH_KEY)
  const { panel, box } = await waitForPrices(overlay)

  // "shagreen" names three bases: their uniques sit under each base's row.
  await box.fill('shagreen')
  const list = panel.locator('button').filter({ hasText: 'Temptation Step' }).first()
  await expect(list).toHaveAttribute('data-under', 'true')
  await expect(panel.getByRole('button', { name: /Three-step Assault/ }).first()).toBeVisible()
  await overlay.snap('search-base-uniques')

  // The base's own pane lists them too, and a click opens one.
  await box.fill('shagreen boots')
  await expect(panel.locator('[data-under]').first()).toBeVisible()
  // Its tooltip: the item level for its best tiers, its uniques, and a
  // Replica marked as one a Chance Orb can't make (tooltip audit I7).
  await panel.getByRole('button', { name: /^Shagreen Boots/ }).first().hover()
  const tip = overlay.page.getByRole('tooltip')
  await expect(tip).toContainText('Top tier needs')
  await expect(tip).toContainText('Movement Speed: item level 86')
  await expect(tip).toContainText('Three-step Assault')
  await expect(tip.locator('[data-no-chance]')).toContainText("Chance Orb can't make them")
  await panel.getByRole('button', { name: /^Shagreen Boots/ }).first().click()
  await expect(panel.getByText('Uniques on this base')).toBeVisible()
  await expect(panel.getByText('Replica Three-step Assault').last()).toBeVisible()
  await overlay.snap('search-base-pane')
  await panel.getByRole('button', { name: /Temptation Step.*40/ }).last().click()
  // The tucked rows under the base say it too: the detail pane's is last.
  await expect(panel.getByText('Unique Armour').last()).toBeVisible()

  // Uniques with no price still show, named in the game's language.
  await box.fill('spine bow')
  await panel.getByRole('button', { name: /^Spine Bow/ }).first().click()
  await expect(panel.getByText('Uniques on this base')).toBeVisible()
  await expect(panel.getByText('Voltaxic Rift').last()).toBeVisible()
  await overlay.snap('search-priced-base')
})

test('a mod lists the uniques that have it, priced, with the matched words lit', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot(bootOptions())
  await overlay.showScreen('screens/map-real-01.png')
  await overlay.pressHotkey(SEARCH_KEY)
  const { panel, box } = await waitForPrices(overlay)

  await box.fill('onslaught')
  await expect(panel.getByText('Uniques with this mod', { exact: true }).first()).toBeVisible()
  // Priced ones first: Three-step Assault by its Evasion line.
  const row = panel.getByRole('button', { name: /Three-step Assault/ }).first()
  await expect(row).toBeVisible()
  await expect(row.locator('[data-search-mod-hit]')).toHaveText('100% increased Evasion Rating during Onslaught')
  await expect(row.locator('mark')).toHaveText('Onslaught')
  await overlay.snap('search-unique-mods')

  // Its item tooltip on hover, and picked, the details light the same line.
  await row.hover()
  await expect(overlay.page.getByRole('tooltip')).toContainText('Three-step Assault')
  await row.click()
  await expect(panel.getByText('100% increased Evasion Rating during Onslaught').last()).toBeVisible()

  // The whole group, unpriced uniques after the priced.
  await panel.locator('[data-search-more="Uniques with this mod"]').click()
  await expect(panel.getByRole('button', { name: /Circle of Ambition/ }).first()).toBeVisible()
  await overlay.snap('search-unique-mods-all')

  // A number is the least roll: Watcher's Eye's "4 seconds" goes, Three-step Assault's 100% stays.
  await box.fill('onslaught 100')
  await expect(panel.getByRole('button', { name: /Three-step Assault/ }).first()).toBeVisible()
  await expect(panel.locator('[data-search-mod-hit]').filter({ hasText: 'for 4 seconds' })).toHaveCount(0)

  // The passive tree finds notables by what they do.
  await box.fill('onslaught')
  await expect(panel.getByRole('button', { name: /Dance of Blades/ })).toBeVisible({ timeout: 15_000 })

  // Kind and slot words filter, and the heading says how it read them.
  await box.fill('rarity vestig')
  await expect(panel.locator('[data-search-mod-note]')).toHaveText('· Vestigial')
  await expect(panel.locator('[data-search-mod-hit]').first()).toContainText('Item Rarity')
  await overlay.snap('search-unique-mods-vestigial')
  await box.fill('iir boots')
  await expect(panel.locator('[data-search-mod-note]')).toHaveText('· Item Rarity · Boots')
  await expect(panel.getByRole('button', { name: /Goldwyrm/ }).first()).toBeVisible()

  // Under 4 letters there are no mod hits, short names aside.
  await box.fill('ons')
  await expect(panel.getByText('Uniques with this mod', { exact: true })).toHaveCount(0)
})

test("Trade site opens the price check's listings: Instant buyout, no Foulborn copies for a plain unique, a unique map on its Map base", async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot(bootOptions())
  await overlay.showScreen('screens/map-real-01.png')
  await overlay.pressHotkey(SEARCH_KEY)
  const { panel, box } = await waitForPrices(overlay)
  await overlay.page.evaluate(() => {
    const w = window as unknown as { open: (url: string) => null, __opened?: string }
    w.open = (url: string) => { w.__opened = url; return null }
  })
  const opened = async () => {
    await panel.getByRole('button', { name: /^Trade site/ }).click()
    const url = await overlay.page.evaluate(() => (window as unknown as { __opened?: string }).__opened ?? '')
    return JSON.parse(new URL(url).searchParams.get('q') ?? '{}') as { query: Record<string, unknown> }
  }

  // A plain unique: Instant buyout (price check's default), Foulborn copies left out.
  await box.fill('mageblood')
  await panel.getByRole('button', { name: /^Mageblood/ }).first().click()
  const plain = (await opened()).query
  expect(plain.status).toEqual({ option: 'securable' })
  expect(plain.filters).toEqual({ misc_filters: { filters: { foulborn_item: { option: 'false' } } } })

  // A unique map: by name on the Map base, each with the "map" discriminator.
  await box.fill('cortex')
  await panel.getByRole('button', { name: /^Cortex/ }).first().click()
  const map = (await opened()).query
  expect(map.name).toEqual({ option: 'Cortex', discriminator: 'map' })
  expect(map.type).toEqual({ option: 'Map', discriminator: 'map' })
  expect(map.status).toEqual({ option: 'securable' })
})

test("a unique's details: variants, Foulborn kinds with what they replace, and its Vestigial mod", async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 2560, height: 1440 })
  await overlay.boot(bootOptions())
  await overlay.showScreen('screens/map-real-01.png')
  await overlay.pressHotkey(SEARCH_KEY)
  const { panel, box } = await waitForPrices(overlay)

  // Priced, several variants and Foulborn copies.
  await box.fill('mageblood')
  await panel.getByRole('button', { name: /^Mageblood/ }).first().click()
  const mods = panel.getByText('Mods', { exact: true })
  await expect(mods).toBeVisible()
  await expect(panel.getByRole('button', { name: '3 Flasks', exact: true })).toBeVisible()
  await expect(panel.getByText('Foulborn', { exact: true })).toBeVisible()
  await overlay.snap('search-unique-details-variants')

  // A Foulborn kind picked: Trade site searches Foulborn copies only.
  await overlay.page.evaluate(() => {
    const w = window as unknown as { open: (url: string) => null, __opened?: string }
    w.open = (url: string) => { w.__opened = url; return null }
  })
  await panel.getByRole('button', { name: /^4 Flasks Rightmost/ }).click()
  await panel.getByRole('button', { name: /^Trade site/ }).click()
  const url = await overlay.page.evaluate(() => (window as unknown as { __opened?: string }).__opened ?? '')
  expect(decodeURIComponent(url)).toContain('"foulborn_item":{"option":"true"}')

  // Unpriced: still its mods, the Foulborn swap and the Vestigial mod.
  await box.fill("utula's hunger")
  await panel.getByRole('button', { name: /^Utula's Hunger/ }).first().click()
  await expect(panel.getByText('+250 to maximum Life if there are no Life Modifiers on other Equipped Items')).toBeVisible()
  await expect(panel.getByText('+(1200-1800) to maximum Energy Shield if there are no Defence Modifiers on other Equipped Items')).toBeVisible()
  await expect(panel.getByText('Majestic Plate · Level 53', { exact: false })).toBeVisible()
  await overlay.snap('search-unique-details-utula')
})

test('the palette resizes from its corner, adding room, and keeps its size', async ({ overlay }) => {
  await overlay.boot(bootOptions())
  await overlay.pressHotkey(SEARCH_KEY)
  const palette = overlay.widget('woke-search')
  const panel = palette.locator('[data-w-panel]')
  await expect(palette.getByRole('textbox', { name: 'Search', exact: true })).toBeVisible()
  const before = (await panel.boundingBox())!
  const font = await palette.locator('[data-search-palette]').evaluate(el => getComputedStyle(el).fontSize)
  const grip = panel.locator('[title="Resize"]').last()
  const g = (await grip.boundingBox())!
  const page = overlay.page
  await page.mouse.move(g.x + g.width / 2, g.y + g.height / 2)
  await page.mouse.down()
  await page.mouse.move(g.x + 120, g.y + 80, { steps: 6 })
  await page.mouse.up()
  const after = (await panel.boundingBox())!
  // The corner stays under the mouse; the palette moves now, so the far edge stays put.
  expect(Math.abs((after.x + after.width) - (before.x + before.width + 120))).toBeLessThan(12)
  expect(Math.abs(after.x - before.x)).toBeLessThan(12)
  expect(after.width).toBeGreaterThan(before.width + 100)
  expect(after.height).toBeGreaterThan(before.height + 40)
  // More room, not bigger text.
  expect(await palette.locator('[data-search-palette]').evaluate(el => getComputedStyle(el).fontSize)).toBe(font)
  await overlay.snap('search-resized')

  // Closed and opened again, it keeps the size.
  await page.keyboard.press('Escape')
  await expect(panel).toBeHidden()
  await overlay.pressHotkey(SEARCH_KEY)
  await expect(panel).toBeVisible()
  const again = (await panel.boundingBox())!
  expect(Math.abs(again.width - after.width)).toBeLessThan(2)
  expect(Math.abs(again.height - after.height)).toBeLessThan(2)

  // It can't be shrunk past where it still works.
  const g2 = (await grip.boundingBox())!
  await page.mouse.move(g2.x + g2.width / 2, g2.y + g2.height / 2)
  await page.mouse.down()
  await page.mouse.move(g2.x - 1200, g2.y - 800, { steps: 6 })
  await page.mouse.up()
  const small = (await panel.boundingBox())!
  expect(small.width).toBeGreaterThanOrEqual(570)
  expect(small.height).toBeGreaterThanOrEqual(280)

  // Right-click, Reset size: back to where it started.
  await palette.locator('[data-search-palette] [class*="detail"]').first().click({ button: 'right' })
  await page.getByRole('menuitem', { name: 'Reset size' }).click()
  await expect.poll(async () => Math.round((await panel.boundingBox())!.width)).toBe(Math.round(before.width))
})

// Keys that land before or while the first one opens the box, as on a busy PC:
// each used to take the place of the one before, so "mage" searched "e".
for (const game of ['poe1', 'poe2'] as const) {
  for (const when of ['at once', 'while it opens'] as const) test(`${game}: letters typed ${when} all reach search, in order`, async ({ overlay }) => {
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({ ...bootOptions(), ...(game === 'poe2' ? { game, patch: poe2League } : {}), overlayActive: true })
    await overlay.page.evaluate((opening) => {
      (document.activeElement as HTMLElement | null)?.blur()
      // A made-up key doesn't type into a focused box by itself, as a real one does.
      const press = (key: string) => {
        const at = document.activeElement ?? document.body
        const goes = at.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }))
        if (goes && at instanceof HTMLInputElement) document.execCommand('insertText', false, key)
      }
      press('m')
      if (opening) setTimeout(() => press('g'))
      press('a')
      if (opening) setTimeout(() => press('e'))
      else { press('g'); press('e') }
    }, when === 'while it opens')
    await expect(overlay.widget('woke-search').getByRole('textbox', { name: 'Search', exact: true })).toHaveValue('mage')
  })
}

test('typing in the overlay opens search with it, and says the key for next time', async ({ overlay }) => {
  await overlay.boot({ ...bootOptions(), overlayActive: true, tips: true })
  const page = overlay.page
  const palette = overlay.widget('woke-search')
  const box = palette.getByRole('textbox', { name: 'Search', exact: true })
  // Nothing in focus: the keys reach the page itself.
  await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur())
  await page.keyboard.type('mage', { delay: 60 })
  await expect(box).toBeVisible()
  await expect(box).toHaveValue('mage')
  const hint = palette.locator('[data-hint="search-from-game"]')
  await expect(hint).toContainText('Next time')
  await overlay.snap('search next time hint')
  await page.keyboard.press('Escape')
  await expect(box).toBeHidden()
  // It doesn't run out: back every time, until ×.
  for (let i = 0; i < 4; i++) {
    await overlay.pressHotkey(overlay.config.overlayKey) // Esc went back to the game
    await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur())
    await page.keyboard.type('mage', { delay: 60 })
    await expect(hint).toBeVisible()
    if (i < 3) { await page.keyboard.press('Escape'); await expect(box).toBeHidden() }
  }
  await hint.getByRole('button', { name: 'Close tip' }).click()
  await expect(hint).toHaveCount(0)
  await page.keyboard.press('Escape')
  await expect(box).toBeHidden()
  await overlay.pressHotkey(overlay.config.overlayKey)
  await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur())
  await page.keyboard.type('mage', { delay: 60 })
  await expect(box).toHaveValue('mage')
  await expect(hint).toHaveCount(0)
})

test('"keys" lists the hotkeys you have set and the mouse tricks', async ({ overlay }) => {
  await overlay.boot(bootOptions())
  await overlay.pressHotkey(SEARCH_KEY)
  const palette = overlay.widget('woke-search')
  await palette.getByRole('textbox', { name: 'Search', exact: true }).fill('keys')
  await expect(palette).toContainText('Keys and mouse')
  await expect(palette).toContainText('Right-click an item')
})
