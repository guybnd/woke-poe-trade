// Price check (APT) with the toolkit's additions, from the hotkey press in
// game to the panel: the item is copied by the fake game, priced from
// recorded trade site and poe.ninja responses.
import { readFileSync } from 'fs'
import type { Page } from '@playwright/test'
import { test, expect, pickedMod } from './harness'

// Each test boots its own overlay: the file's tests can spread over workers
// and shards (one file alone otherwise sets how short a shard can be).
test.describe.configure({ mode: 'parallel' })

// The full window for currency, not the instant card by the item.
const windowCheck = (config: any) => { // eslint-disable-line @typescript-eslint/no-explicit-any
  config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check').wokeNinjaInstant = false
}

test('currency: Ctrl+D shows the poe.ninja price by the item, and exchange offers on a click', async ({ overlay, fakeApp }) => {
  await overlay.boot()
  await overlay.copyItem('items/currency-divine.txt')
  // The instant check: a small card by the item, no window and no search.
  const card = overlay.page.getByTestId('instant-ninja-card')
  await expect(card).toContainText('Divine Orb')
  // The exchange rate, as the game's Currency Exchange shows it.
  await expect(card.getByTestId('instant-ninja-price')).toHaveText('1⇄180')
  // Its badge says what the price is and which key gets live data.
  const badge = card.getByTestId('instant-ninja-badge')
  await expect(badge).toHaveAttribute('title', /instant pricing without any delay\. For live data, press the price check key again/)
  await expect(badge).toHaveAttribute('data-tip-keys', 'Ctrl + D')
  // The graph box starts on 24h: poe.ninja's last two days, 104% to 105%.
  const graph = card.getByTestId('instant-ninja-graph')
  await expect(graph.getByTestId('instant-ninja-range-24h')).toHaveClass(/on/)
  // The graph box spans the card's width; the graph stretches with the box.
  const [gb, cb, pb] = await Promise.all([graph, card.locator('[data-card]'), card.getByTestId('instant-ninja-plot')].map(l => l.boundingBox()))
  expect(Math.abs(gb!.x - cb!.x)).toBeLessThan(2)
  expect(Math.abs(gb!.width - cb!.width)).toBeLessThan(2)
  expect(pb!.width).toBeGreaterThan(gb!.width * 0.8)
  await expect(card.getByTestId('instant-ninja-change')).toHaveText('▲1%')
  await expect(card.getByTestId('instant-ninja-change')).toHaveAttribute('title', /last 24 hours/)
  // The mouse wheel steps to 3 days, a click on a range picks it.
  await graph.hover()
  await overlay.page.mouse.wheel(0, 100)
  await expect(graph.getByTestId('instant-ninja-range-3d')).toHaveClass(/on/)
  await expect(card.getByTestId('instant-ninja-change')).toHaveAttribute('title', /last 3 days/)
  await graph.getByTestId('instant-ninja-range-24h').click()
  await expect(graph.getByTestId('instant-ninja-range-24h')).toHaveClass(/on/)
  // poe.ninja's price is sure here: no button, Space is the way to live offers.
  await expect(card.getByTestId('instant-ninja-live')).toHaveCount(0)
  await expect(overlay.page.locator('#price-window')).toHaveCount(0)
  await overlay.snap('divine orb instant check')
  // The mouse is tracked into the card, not the window.
  const tracked = await fakeApp.waitForReceived('OVERLAY->MAIN::track-area') as { area: { width: number } }
  // The card (plus the tracking pad), not the window.
  const shown = await card.boundingBox()
  expect(tracked.area.width).toBeLessThan(shown!.width + 60)
  expect(fakeApp.requests.some(r => r.url.includes('/api/trade/exchange/'))).toBe(false)
  await overlay.page.keyboard.press('Space')
  await expect(card).toHaveCount(0)
  const panel = overlay.widget('price-check')
  // The five recorded exchange offers, cheapest first.
  await expect(panel).toContainText('Chaos 5')
  await expect(panel.getByTestId('bulk-each').first()).toHaveText('178')
  // The game copied with Ctrl held (advanced mod text), and nothing else was typed.
  expect(fakeApp.game.keyTaps).toEqual([{ key: 'C', mods: ['Ctrl'] }])
  await overlay.snap('divine orb price check')
  const posted = fakeApp.requests.find(r => r.url.includes('/api/trade/exchange/'))
  expect(posted?.url).toContain('/api/trade/exchange/Testleague')
  expect(JSON.parse(posted!.body).query.want).toEqual(['divine'])
})

// poe.ninja has no row for a Chaos Orb (it prices in chaos): it gets the card
// anyway, at 1c.
test('currency: a Chaos Orb gets the instant card', async ({ overlay, fakeApp }) => {
  await overlay.boot()
  await overlay.copyItem('items/currency-chaos.txt')
  const card = overlay.page.getByTestId('instant-ninja-card')
  // One line: what a divine buys (a chaos against itself says nothing).
  await expect(card.getByTestId('instant-ninja-price')).toHaveText('1⇄180')
  await expect(card.getByTestId('instant-ninja-rate')).toHaveCount(0)
  // Its graph is the Divine Orb's turned over: divine 4% → 5% up means a chaos ~1% down.
  await expect(card.getByTestId('instant-ninja-plot')).toBeVisible()
  await expect(card.getByTestId('instant-ninja-change')).toHaveText('▼1%')
  await overlay.snap('chaos orb instant check')
  expect(fakeApp.requests.some(r => r.url.includes('/api/trade/exchange/'))).toBe(false)
})

test('currency: in the window, the cached price reads per divine with Divines picked', async ({ overlay, fakeApp }) => {
  await overlay.boot({ patch: windowCheck })
  await overlay.copyItem('items/currency-chaos.txt')
  // The unit pick: right-click the price for the switch.
  const verdictPrice = overlay.widget('price-check').getByTestId('ninja-verdict-price')
  await expect(verdictPrice).toHaveText('1c')
  await verdictPrice.click({ button: 'right' })
  // The menu stays open on a switch, so both picks come from it.
  const menu = overlay.page.getByRole('menu')
  await menu.getByRole('menuitemradio', { name: 'Divines' }).click()
  await expect(verdictPrice).toHaveText('180 per div')
  await menu.getByRole('menuitemradio', { name: 'Chaos' }).click()
  await expect(verdictPrice).toHaveText('1c')
  // Chaos for divines trades in the Currency Exchange, not the trade site: no live
  // button, no Search, and Enter searches nothing.
  const panel = overlay.widget('price-check')
  await expect(panel.getByTestId('ninja-verdict-exchange')).toBeVisible()
  await expect(panel.getByTestId('ninja-verdict-live')).toHaveCount(0)
  await overlay.page.keyboard.press('Enter')
  await overlay.page.waitForTimeout(300)
  expect(fakeApp.requests.some(r => r.url.includes('/api/trade/exchange/'))).toBe(false)
})

test('currency: with the instant card off, the window shows poe.ninja\'s price without a search', async ({ overlay, fakeApp }) => {
  await overlay.boot({ patch: windowCheck })
  await overlay.copyItem('items/currency-divine.txt')
  const panel = overlay.widget('price-check')
  await expect(panel.getByTestId('ninja-verdict')).toContainText('180c')
  expect(fakeApp.requests.some(r => r.url.includes('/api/trade/exchange/'))).toBe(false)
})

test('divination card: the instant card shows the poe.ninja price and no trade search runs', async ({ overlay, fakeApp }) => {
  await overlay.boot()
  await overlay.copyItem('items/card-the-doctor.txt')
  const card = overlay.page.getByTestId('instant-ninja-card')
  await expect(card).toContainText('The Doctor')
  await expect(card.getByTestId('instant-ninja-stack')).toContainText('Your 2 =')
  // What the full set gives, and its price against the reward's.
  const set = card.getByTestId('instant-card-set')
  await expect(set).toContainText('Full set of 8 gives')
  await expect(set).toContainText('Headhunter')
  await expect(set.getByTestId('instant-card-set-sum')).toContainText('8 cards 40 div')
  await expect(set.getByTestId('instant-card-set-sum')).toContainText('reward 50 div')
  await expect(set.getByTestId('instant-card-set-gain')).toHaveText('+25%')
  await overlay.snap('the doctor instant check')
  expect(fakeApp.requests.some(r => r.url.includes('/api/trade/search/'))).toBe(false)
})

test('divination card poe.ninja has no price for: the quick card shows its set, and Space searches', async ({ overlay, fakeApp }) => {
  await overlay.boot()
  await overlay.copyItem('items/card-the-calling.txt')
  const card = overlay.page.getByTestId('instant-ninja-card')
  await expect(card).toContainText('The Calling')
  await expect(card.getByTestId('instant-ninja-price')).toHaveText('No poe.ninja price yet')
  await expect(card.getByTestId('instant-card-set')).toContainText('Full set of 6 gives')
  await expect(card.getByTestId('instant-card-set')).toContainText('Beyond Item')
  await expect(card.getByTestId('instant-card-set-sum')).toHaveCount(0)
  await expect(card.getByTestId('instant-ninja-live')).toBeVisible()
  await overlay.snap('the calling instant check, no price')
  expect(fakeApp.requests.some(r => r.url.includes('/api/trade/search/'))).toBe(false)
  await overlay.page.keyboard.press('Space')
  await expect(card).toHaveCount(0)
  await expect(overlay.page.locator('#price-window')).toBeVisible()
})

test('divination card: the window says a live check uses one trade search, and runs none', async ({ overlay, fakeApp }) => {
  await overlay.boot({ patch: windowCheck })
  await overlay.copyItem('items/card-the-doctor.txt')
  await expect(overlay.widget('price-check').getByTestId('ninja-verdict')).toContainText('uses one trade search')
  expect(fakeApp.requests.some(r => r.url.includes('/api/trade/search/'))).toBe(false)
})

test('currency: the price check hotkey again on the same item opens live offers', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/currency-divine.txt')
  const card = overlay.page.getByTestId('instant-ninja-card')
  await expect(card.getByTestId('instant-ninja-badge')).toHaveAttribute('data-tip-keys', /Ctrl/)
  await overlay.copyItem('items/currency-divine.txt')
  await expect(card).toHaveCount(0)
  await expect(overlay.widget('price-check')).toContainText('Chaos 5')
})

test('currency: the locked price check key shows the card too', async ({ overlay, fakeApp }) => {
  await overlay.boot()
  await overlay.copyItem('items/currency-divine.txt', 'Ctrl + Alt + D')
  const card = overlay.page.getByTestId('instant-ninja-card')
  await expect(card.getByTestId('instant-ninja-price')).toHaveText('1⇄180')
  expect(fakeApp.requests.some(r => r.url.includes('/api/trade/exchange/'))).toBe(false)
  // The game's hotkeys don't reach a focused overlay, so no "again" hint here.
  await expect(card.getByTestId('instant-ninja-badge')).toHaveAttribute('data-tip-keys', 'Space')
  // The overlay has the keyboard here, so Space works straight away.
  await overlay.page.keyboard.press('Space')
  await expect(overlay.widget('price-check')).toContainText('Chaos 5')
})

test('currency: once the card closed, the hotkey on the same item shows the card again', async ({ overlay, fakeApp }) => {
  await overlay.boot()
  await overlay.copyItem('items/currency-divine.txt')
  const card = overlay.page.getByTestId('instant-ninja-card')
  await expect(card).toBeVisible()
  // The mouse moved away: main hides the price check.
  fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::hide-exclusive-widget', payload: undefined })
  await expect(card).toBeHidden()
  await overlay.copyItem('items/currency-divine.txt')
  await expect(card).toBeVisible()
  expect(fakeApp.requests.some(r => r.url.includes('/api/trade/exchange/'))).toBe(false)
})

test('currency: with poe.ninja first off, Ctrl+D searches right away', async ({ overlay }) => {
  await overlay.boot({
    patch: (config: any) => { // eslint-disable-line @typescript-eslint/no-explicit-any
      config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check').wokeNinjaFirst = false
    }
  })
  await overlay.copyItem('items/currency-divine.txt')
  const panel = overlay.widget('price-check')
  await expect(panel).toContainText('Chaos 5')
  await expect(overlay.page.getByTestId('instant-ninja-card')).toHaveCount(0)
  await expect(panel.getByTestId('ninja-verdict')).toHaveCount(0)
})

test('the window can be dragged, resized, saved and put back', async ({ overlay, fakeApp }) => {
  await overlay.boot({ patch: windowCheck })
  await overlay.copyItem('items/currency-divine.txt')
  const panel = overlay.page.locator('#price-window')
  await expect(panel).toContainText('Divine Orb')
  // An exchange item poe.ninja prices waits for a click before searching.
  await panel.getByTestId('ninja-verdict-live').click()
  // Offers arriving later would grow the window between measuring and resizing.
  // "Chaos 5" shows while they are still being read (a slow runner put the grip
  // somewhere else by the time the mouse pressed it): wait for the offers' rows.
  await expect(panel).toContainText('Chaos 5')
  await expect(panel).toContainText('SellerChar0')
  await overlay.motionDone()
  const box = async () => (await panel.boundingBox())!
  const page = overlay.page
  const start = await box()
  const leaguePicker = page.getByText('Testleague')

  // By the title bar, and the drag doesn't open the league picker.
  const title = await leaguePicker.boundingBox()
  await page.mouse.move(title!.x + 5, title!.y + 5)
  await page.mouse.down()
  await page.mouse.move(title!.x + 105, title!.y + 85, { steps: 4 })
  await page.mouse.up()
  const moved = await box()
  expect(Math.abs(moved.x - start.x - 100)).toBeLessThan(10)
  expect(Math.abs(moved.y - start.y - 80)).toBeLessThan(10)
  await expect(page.getByTestId('price-window-dock')).toBeVisible()
  await expect(panel).toBeVisible()
  await expect(overlay.widget('settings')).toBeHidden()

  // From the corner: the top left stays put.
  const grip = (await page.getByTestId('price-window-resize').boundingBox())!
  await page.mouse.move(grip.x + 6, grip.y + 6)
  await page.mouse.down()
  await page.mouse.move(grip.x + 66, grip.y - 44, { steps: 4 })
  await page.mouse.up()
  const resized = await box()
  expect(Math.abs(resized.x - moved.x)).toBeLessThan(2)
  expect(Math.abs(resized.y - moved.y)).toBeLessThan(2)
  expect(Math.abs(resized.width - moved.width - 60)).toBeLessThan(10)
  expect(Math.abs(resized.height - moved.height + 50)).toBeLessThan(10)
  await overlay.snap('moved and resized price check')

  // Saved when the window closes, and still there on the next price check.
  fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::hide-exclusive-widget', payload: undefined })
  await expect(panel).toBeHidden()
  await fakeApp.waitForReceived('CLIENT->MAIN::save-config', (p: { contents: string }) => p.contents.includes('wokeWindow'))
  fakeApp.clearReceived()
  await overlay.copyItem('items/currency-divine.txt')
  await expect(panel).toContainText('Divine Orb')
  const again = await box()
  // The mouse enters the window where it is now, not the docked spot.
  const tracked = await fakeApp.waitForReceived('OVERLAY->MAIN::track-area') as { area: { x: number, y: number, width: number } }
  // The area holds the window, and the related items' column beside it on one side.
  const right = tracked.area.x + tracked.area.width
  expect(Math.abs(tracked.area.y - resized.y)).toBeLessThan(2)
  expect(tracked.area.x).toBeLessThanOrEqual(resized.x + 2)
  expect(right).toBeGreaterThanOrEqual(resized.x + resized.width - 2)
  expect(Math.abs(tracked.area.x - resized.x) < 2 || Math.abs(right - resized.x - resized.width) < 2).toBe(true)
  expect(tracked.area.width).toBeGreaterThan(resized.width)
  expect(Math.abs(again.x - resized.x)).toBeLessThan(2)
  expect(Math.abs(again.y - resized.y)).toBeLessThan(2)
  expect(Math.abs(again.width - resized.width)).toBeLessThan(2)

  // The button puts it back.
  await page.getByTestId('price-window-dock').click()
  const docked = await box()
  expect(Math.abs(docked.y - start.y)).toBeLessThan(2)
  expect(Math.abs(docked.width - start.width)).toBeLessThan(2)
  await expect(page.getByTestId('price-window-dock')).toHaveCount(0)
})

// The chart is drawn again by a check right after the window closed, with real numbers in it.
test('a price check right after closing the window draws no broken chart', async ({ overlay, fakeApp }) => {
  await overlay.boot({ patch: windowCheck })
  await overlay.copyItem('items/currency-divine.txt')
  const panel = overlay.widget('price-check')
  const chart = panel.getByTestId('week-line')
  // An exchange item poe.ninja prices waits for a click before searching.
  await panel.getByTestId('ninja-verdict-live').click()
  // The poe.ninja card starts folded into the title bar; open it to draw the chart.
  await panel.getByTestId('price-trend-mark').click()
  await expect(chart).toBeVisible()
  await overlay.page.waitForTimeout(300)
  fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::hide-exclusive-widget', payload: undefined })
  await expect(panel).toBeHidden()

  await overlay.copyItem('items/currency-divine.txt')
  await panel.getByTestId('ninja-verdict-live').click()
  await expect(chart).toBeVisible()
  await expect(chart.locator('path').first()).toHaveAttribute('d', /^M0,[\d.]+( C[\d., ]+)+ L100,100 L0,100 Z$/)
})

test('rare: roll presets search with the item\'s rolls', async ({ overlay, fakeApp }) => {
  await overlay.boot()
  await overlay.copyItem('items/rare-ring.txt')
  const panel = overlay.widget('price-check')
  await expect(panel.locator('.filter-name-label')).toHaveText('Ring')
  const rollPresets = panel.locator('[data-roll-presets]')
  await expect(rollPresets.getByText('Any', { exact: true })).toBeVisible()
  const lastSearch = () => {
    const r = fakeApp.requests.filter(r => r.url.includes('/api/trade/search/')).pop()
    return r ? JSON.parse(r.body).query.stats[0].filters as Array<{ id: string, value: { min?: number, max?: number }, disabled: boolean }> : []
  }
  const filter = (id: string) => lastSearch().find(f => f.id === id)

  await rollPresets.getByText('Near', { exact: true }).click()
  await expect.poll(() => filter('pseudo.pseudo_total_life')?.value).toEqual({ min: 63, max: 65 })
  expect(filter('pseudo.pseudo_total_life')?.disabled).toBe(false)
  expect(filter('pseudo.pseudo_total_elemental_resistance')?.value).toEqual({ min: 143, max: 147 })

  fakeApp.requests.length = 0
  await rollPresets.getByText('Any', { exact: true }).click()
  // Any roll of the same tier: the bottom of the life roll's range (60-69).
  await expect.poll(() => filter('pseudo.pseudo_total_life')?.value?.min).toBeLessThanOrEqual(60)
  await expect(panel.locator('[data-listing-count]')).toHaveAttribute('data-found', '42')
  await overlay.snap('rare ring with current rolls')
})

test('rare: clicking the title switches Generic / Base, and the search follows', async ({ overlay, fakeApp }) => {
  await overlay.boot()
  await overlay.copyItem('items/rare-ring.txt')
  const panel = overlay.widget('price-check')
  const title = panel.locator('.filter-name-label')
  // The title is the only scope switch now.
  await expect(panel.locator('[data-search-scope]')).toHaveCount(0)
  await expect(title).toHaveText('Ring')
  await overlay.snap('filter header on generic')

  await title.click()
  await expect(title).toHaveText('Two-Stone Ring')
  // Moving from a filter onto Search runs the search and removes the button,
  // so Playwright's click or hover would wait for it forever.
  const search = (await panel.getByRole('button', { name: 'Search', exact: true }).boundingBox())!
  await overlay.page.mouse.move(search.x + search.width / 2, search.y + search.height / 2)
  await expect.poll(() => {
    const r = fakeApp.requests.filter(r => r.url.includes('/api/trade/search/')).pop()
    return r ? JSON.parse(r.body).query.type : undefined
  }).toEqual('Two-Stone Ring')
  await overlay.snap('filter header on base')

  await title.click()
  await expect(title).toHaveText('Ring')
})

test('unique: the Corrupted chip cycles Any, Corr, Not at one width', async ({ overlay, fakeApp }) => {
  await overlay.boot()
  await overlay.copyItem('items/unique-kaoms-heart-corrupted.txt')
  const panel = overlay.widget('price-check')
  const chip = panel.locator('[data-corrupted-chip]')
  const shown = chip.locator('span.shown')
  await expect(shown).toHaveText('Any')
  // Measured once the fonts are in: under load the first look came before them.
  await overlay.page.evaluate(async () => { await document.fonts.ready })
  const width = (await chip.boundingBox())!.width
  await overlay.snap('corrupted chip on any')

  const lastOption = () => {
    const r = fakeApp.requests.filter(r => r.url.includes('/api/trade/search/')).pop()
    return r ? JSON.parse(r.body).query.filters.misc_filters?.filters.corrupted?.option ?? 'none' : undefined
  }
  await expect.poll(lastOption).toBe('none')

  for (const [label, option] of [['Corr', 'true'], ['Not', 'false']]) {
    await chip.click()
    await expect(shown).toHaveText(label)
    expect((await chip.boundingBox())!.width).toBe(width)
    await overlay.snap(`corrupted chip on ${label}`)
    // Moving from a filter onto Search runs the search and removes the button,
    // so Playwright's click or hover would wait for it forever.
    const search = (await panel.getByRole('button', { name: 'Search', exact: true }).boundingBox())!
    await overlay.page.mouse.move(search.x + search.width / 2, search.y + search.height / 2)
    await expect.poll(lastOption).toBe(option)
  }

  // Back on Any: the search is the first one again, so it answers from the cache.
  await chip.click()
  await expect(shown).toHaveText('Any')
  expect((await chip.boundingBox())!.width).toBe(width)
})

test('number chips change by scrolling or dragging', async ({ overlay, page }) => {
  await overlay.boot()
  await overlay.copyItem('items/rare-ring.txt')
  const panel = overlay.widget('price-check')
  const chip = panel.locator('.filter-name-tiles [data-own-wheel]').first()
  const label = chip.locator('.w-poe-nlab')
  const value = chip.locator('input').first()
  await expect(value).toHaveValue('84')

  await label.hover()
  await page.mouse.wheel(0, -100)
  await expect(value).toHaveValue('85')
  await page.mouse.wheel(0, 100)
  await page.mouse.wheel(0, 100)
  await expect(value).toHaveValue('83')
  await expect(label).toHaveAttribute('aria-pressed', 'true')

  // Only the number drags: pressing the label and moving does nothing to the value.
  const at = (await label.boundingBox())!
  const x = at.x + at.width / 2
  const y = at.y + at.height / 2
  await page.mouse.move(x, y)
  await page.mouse.down()
  await page.mouse.move(x + 40, y, { steps: 5 })
  await expect(value).toHaveValue('83')
  await page.mouse.move(x + 400, y + 200, { steps: 2 }) // let go outside, so it's no click
  await page.mouse.up()
  await expect(label).toHaveAttribute('aria-pressed', 'true')

  // Sideways, 8 px a step.
  const num = (await value.boundingBox())!
  const nx = num.x + num.width / 2
  const ny = num.y + num.height / 2
  await page.mouse.move(nx, ny)
  await page.mouse.down()
  await page.mouse.move(nx + 20, ny, { steps: 5 })
  await expect(value).toHaveValue('85')
  await page.mouse.move(nx + 12, ny, { steps: 3 })
  await expect(value).toHaveValue('84')
  await page.mouse.up()

  // Letting go of a drag, or of a press that began on the number, isn't a click on the label.
  await expect(label).toHaveAttribute('aria-pressed', 'true')
  await page.mouse.move(nx, ny)
  await page.mouse.down()
  await page.mouse.move(x, y, { steps: 2 })
  await page.mouse.up()
  await expect(label).toHaveAttribute('aria-pressed', 'true')
  await value.blur()

  // The label switches it off and on, always item level.
  const kind = panel.locator('[data-level-chip]')
  await label.click()
  await expect(label).toHaveAttribute('aria-pressed', 'false')
  await expect(kind).toHaveAttribute('data-level-kind', 'ilvl')
  await label.click()
  await expect(label).toHaveAttribute('aria-pressed', 'true')
  await expect(kind).toHaveAttribute('data-level-kind', 'ilvl')
  // Its ⇄ swaps to the requirement, still on: the click isn't one on the label.
  await chip.locator('.w-num-swap').click()
  await expect(kind).toHaveAttribute('data-level-kind', 'req')
  await expect(label).toHaveAttribute('aria-pressed', 'true')
})

test('map: price check shows the map mod verdict strip', async ({ overlay }) => {
  await overlay.boot({ widgets: [{ wmType: 'woke-map-mods' }] })
  await overlay.copyItem('items/map-rare-t16-deadly.txt')
  const panel = overlay.widget('price-check')
  // Default profile: max res and no regen are "careful", twin bosses "good".
  await expect(panel.getByText('Risky', { exact: true })).toBeVisible({ timeout: 20_000 })
  await expect(panel.locator('[data-map-tile]').filter({ hasText: 'Quant' })).toContainText('64%')
  await overlay.snap('map verdict strip')
})

test('map check hotkey (Alt+M) opens the verdict card, even before the widget is placed', async ({ overlay }) => {
  await overlay.boot()
  const card = overlay.widget('woke-map-check')
  // A default widget, lazy: a key pressed before its chunk mounts is lost (CI flake).
  await card.waitFor({ state: 'attached', timeout: 15_000 })
  await overlay.copyItem('items/map-rare-t16.txt', 'Alt + M')
  await expect(card).toContainText('Strand')
  await expect(card).toContainText('Safe')
  await overlay.snap('map check card')
})

test('unique: same prices from one seller share a row with a count', async ({ overlay }) => {
  // Only one seller's listings share a row: the default listings' 1 div pair
  // becomes one seller's two instant buyouts.
  const fetched = JSON.parse(readFileSync(new URL('../fixtures/http/www.pathofexile.com/api/trade/fetch/_any.json', import.meta.url), 'utf-8'))
  for (const r of fetched.result.slice(0, 2)) {
    r.listing.account = { ...fetched.result[0].listing.account }
    r.listing.fee = 1
  }
  await overlay.page.route('**/api/trade/fetch/**', route => route.fulfill({
    contentType: 'application/json',
    headers: { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' },
    body: JSON.stringify(fetched)
  }))
  await overlay.boot({ widgets: [{ wmType: 'woke-trade-searches' }] })
  await overlay.copyItem('items/unique-kaoms-heart.txt')
  const panel = overlay.widget('price-check')
  await expect(panel.locator('[data-listing-count][data-settled]')).toBeVisible()
  // Rows without a count keep an empty slot, so the tags after it line up.
  await expect(panel.locator('.w-pc-count-n').filter({ hasText: '×' }).first()).toBeVisible()

  // The toolbar fits: nothing runs past the window, the toggle's labels aren't clipped.
  const edge = (await overlay.page.locator('#price-window').boundingBox())!
  const toolbarButtons = panel.locator('.w-pc-toolbar button')
  for (let i = 0; i < await toolbarButtons.count(); i++) {
    const box = (await toolbarButtons.nth(i).boundingBox())!
    expect(box.x + box.width).toBeLessThanOrEqual(edge.x + edge.width)
  }
  await overlay.snap('unique with merged listings')
})

test('the 3rd price check shows a short tour once, and the mod tip waits for it', async ({ overlay }) => {
  // Tips on, two checks already done.
  await overlay.boot({ tips: true, patch: c => { c.woke.hints = { checks: 2 } } })
  await overlay.copyItem('items/unique-kaoms-heart.txt')
  const panel = overlay.widget('price-check')
  await expect(panel.locator('[data-listing-count][data-settled]')).toBeVisible()
  const tour = overlay.page.locator('[data-pc-tour]')
  await expect(tour).toHaveAttribute('data-step', 'mods')
  await expect(tour).toContainText('1 of 2')
  await expect(tour).toContainText('Ctrl')
  await expect(panel.locator('[data-tip-line]')).toHaveCount(0)
  await overlay.snap('price check tour, mods')
  await tour.locator('[data-tour-next]').click()
  await expect(tour).toHaveAttribute('data-step', 'listing')
  await expect(tour).toBeVisible()
  await expect(tour).toContainText('Highlighted prices')
  // The colour words wear their colours.
  await expect(tour.locator('[data-tone]')).toHaveText(['Highlighted prices', 'Dim rows', 'green', 'red'])
  // Over the list, not on its first row.
  const head = (await panel.locator('.w-pc-table thead').boundingBox())!
  await expect.poll(async () => { const b = (await tour.boundingBox())!; return b.y + b.height }).toBeLessThanOrEqual(head.y + 1)
  await overlay.snap('price check tour, listings')
  await expect(tour.locator('[data-tour-next]')).toHaveCount(0)
  await tour.locator('[data-tour-done]').click()
  await expect(tour).toHaveCount(0)
  await expect(panel.locator('[data-tip-line]')).toBeVisible()
  // Once only.
  await overlay.copyItem('items/unique-kaoms-heart.txt')
  await expect(panel.locator('[data-listing-count][data-settled]')).toBeVisible()
  await overlay.page.waitForTimeout(700)
  await expect(tour).toHaveCount(0)
})

test('the poe.ninja card folds into the title bar and stays as left', async ({ overlay }) => {
  await overlay.boot({ patch: windowCheck })
  await overlay.copyItem('items/currency-divine.txt')
  const panel = overlay.widget('price-check')
  const chip = panel.getByTestId('price-trend-mark')
  const fold = panel.getByTitle('Fold into the title bar')
  // Before a search the poe.ninja verdict shows the price; the mark opens its 7-day card.
  await panel.getByTestId('ninja-verdict-live').click()
  // Folded by default: poe.ninja's mark, icon only, sits in the title bar.
  await expect(chip).toBeVisible()
  await expect(fold).toHaveCount(0)
  await expect(panel.locator('[data-price-title]').getByTestId('price-trend-mark')).toBeVisible()

  await chip.click()
  await expect(fold).toBeVisible()
  await overlay.copyItem('items/currency-divine.txt')
  await panel.getByTestId('ninja-verdict-live').click()
  await expect(fold).toBeVisible()
  expect(await overlay.page.evaluate(() => localStorage.getItem('woke.ninjaCardOpen'))).toBe('1')

  await expect(panel.getByRole('link', { name: 'Open on poe.ninja ↗' })).toBeVisible()
  await fold.click()
  await expect(chip).toBeVisible()
  expect(await overlay.page.evaluate(() => localStorage.getItem('woke.ninjaCardOpen'))).toBe('0')
})

test('a rare shows no poe.ninja chip: poe.ninja only prices its base', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-es.txt')
  const panel = overlay.widget('price-check')
  await expect(panel).toContainText('Body Armour')
  await expect(panel.getByTestId('price-trend-mark')).toHaveCount(0)
})

test('an item price check can\'t read offers its copied text to copy', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem(['Item Class: Woven Things', 'Woven Thread of Testing', '--------', 'Stack Size: 1/10', ''].join('\n'))
  const panel = overlay.widget('price-check')
  await expect(panel).toContainText('Woven Thread of Testing')
  await expect(panel.getByRole('button', { name: 'Copy text' })).toBeVisible()
  // No Rarity line, so there's no name to search by.
  await expect(panel.getByRole('button', { name: 'Search on trade' })).toHaveCount(0)
})

// Sellers asking divines often ask "1 div" for items worth a few chaos. The first
// search (both currencies, sorted by the raw number) then holds the chaos side
// back. The check never spends a second search by itself: it leads with what came
// back, and loads the chaos offers when the player picks them.
const XCHG_LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
const xchgOffer = (id: string, currency: string, amount: number, stock: number, ageDays = 0) => ({
  id,
  item: null,
  listing: {
    indexed: new Date(Date.now() - ageDays * 86400_000).toISOString(),
    account: { name: `${id}#1`, lastCharacterName: `${id}c`, online: { league: 'Testleague' } },
    offers: [{ exchange: { currency, amount, whisper: '' }, item: { currency: 'originators-exalted-orb', amount: 1, stock, id, whisper: '' } }],
    whisper: ''
  }
})

// The exchange for Originator's Exalted Orb as seen live: the first search (both
// currencies) is mostly "1 div" rows, the chaos one is 1-3c. failChaos: the chaos
// search fails `failChaos` times first.
async function fakeOriginatorExchange (page: Page, failChaos = 0) {
  const haves: string[][] = []
  await page.route('**/api/trade/exchange/**', (route) => {
    const have: string[] = JSON.parse(route.request().postData()!).query.have
    haves.push(have)
    if (have.length === 1 && failChaos > 0) {
      failChaos--
      return route.fulfill({ status: 400, contentType: 'application/json', headers: XCHG_LIMITS, body: JSON.stringify({ error: { code: 1, message: 'Test failure' } }) })
    }
    const rows = have.length > 1
      ? [...Array.from({ length: 85 }, (_, i) => xchgOffer(`d${i}`, 'divine', 1, 10 + i)), ...Array.from({ length: 15 }, (_, i) => xchgOffer(`c${i}`, 'chaos', 1, 5 + i))]
      : Array.from({ length: 30 }, (_, i) => xchgOffer(`c${i}`, 'chaos', 1 + Math.floor(i / 10), 5 + i, i % 3 === 1 ? 10 : 0))
    return route.fulfill({
      contentType: 'application/json',
      headers: XCHG_LIMITS,
      body: JSON.stringify({ id: 'xq', total: have.length > 1 ? 1222 : 911, result: Object.fromEntries(rows.map(r => [r.id, r])) })
    })
  })
  return haves
}

test('bulk: a held-back chaos side costs no search until picked, then shows the cheaper chaos offers', async ({ overlay }) => {
  const haves = await fakeOriginatorExchange(overlay.page)
  await overlay.boot()
  await overlay.copyItem('items/currency-originators-exalted.txt')
  const panel = overlay.widget('price-check')
  const each = panel.getByTestId('bulk-each').first()
  const coin = each.locator('img')
  // Only the first search ran: the divine offers lead, and nothing waits on the chaos side.
  await expect(each).toHaveText('1')
  await expect(coin).toHaveAttribute('alt', 'divine')
  await expect(panel.locator('.w-pc-matched button').nth(0)).toContainText('?')
  // The divine count isn't double-reduced: the first search's total less the chaos rows it had.
  await expect(panel.locator('.w-pc-matched button').nth(1)).toContainText('1207')
  await expect(panel.locator('.w-pc-table .w-pc-skel')).toHaveCount(0)
  expect(haves).toEqual([['divine', 'chaos']])
  // Picking chaos loads those offers: one search, from the click.
  await panel.locator('.w-pc-matched button').nth(0).click()
  // Every price in the table carries its currency's icon.
  await expect(coin).toHaveAttribute('alt', 'chaos')
  await expect(each).toHaveText('1')
  expect(haves).toEqual([['divine', 'chaos'], ['chaos']])
  // Once chaos loaded, divine's count is the first search's total less chaos's.
  await expect(panel.locator('.w-pc-matched button').nth(1)).toContainText('311')
  // The listed time is coloured by age, as in the listings table: green for new, red past a week.
  await expect(panel.locator('.w-pc-table td.w-pc-age.w-pc-age-new').first()).toBeVisible()
  await expect(panel.locator('.w-pc-table td.w-pc-age.w-pc-age-old').first()).toBeVisible()
  await overlay.snap('bulk check after picking chaos offers')
  // Picking divine again shows those offers, with no new search.
  await panel.locator('.w-pc-matched button').nth(1).click()
  await expect(coin).toHaveAttribute('alt', 'divine')
  expect(haves).toHaveLength(2)
})

test('bulk: when the picked chaos offers fail to load, it says so and Retry gets them', async ({ overlay }) => {
  const haves = await fakeOriginatorExchange(overlay.page, 1)
  await overlay.boot()
  await overlay.copyItem('items/currency-originators-exalted.txt')
  const panel = overlay.widget('price-check')
  const coin = panel.getByTestId('bulk-each').first().locator('img')
  await expect(coin).toHaveAttribute('alt', 'divine')
  await panel.locator('.w-pc-matched button').nth(0).click()
  await expect(panel).toContainText('Test failure')
  await panel.getByRole('button', { name: 'Retry' }).click()
  await expect(coin).toHaveAttribute('alt', 'divine')
  await panel.locator('.w-pc-matched button').nth(0).click()
  await expect(coin).toHaveAttribute('alt', 'chaos')
  // Each chaos search came from a click.
  expect(haves.filter(have => have.length === 1)).toHaveLength(2)
})

test('clicking into a mod number peeks that the wheel steps it, with a wheel icon', async ({ overlay }) => {
  await overlay.boot({ tips: true })
  await overlay.copyItem('items/unique-kaoms-heart.txt')
  const panel = overlay.widget('price-check')
  const row = await pickedMod(panel, /Fire Damage/)
  await row.locator('input[type="number"]').first().click()
  const peek = overlay.page.locator('.w-wheel-peek')
  await expect(peek).toContainText('Wheel')
  await expect(peek.locator('svg.w-mouse-glyph')).toHaveCount(1)
  await overlay.snap('wheel peek')
})

// An Expedition Logbook (PoE 1; PoE 2's has no areas) lists its areas in separate
// searches: the switch over the mods picks which one.
test('an Expedition Logbook switches between its areas', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem([
    'Item Class: Expedition Logbooks', 'Rarity: Normal', 'Expedition Logbook', '--------', 'Area Level: 81', '--------', 'Item Level: 81', '--------',
    'Forest Ruins', 'Black Scythe Mercenaries', 'Area contains 20% increased number of Runic Monster Markers (implicit)', '--------',
    'Cemetery', 'Knights of the Sun', 'Area contains 25% increased number of Runic Monster Markers (implicit)', '--------',
    'Take this item to Dannig in your Hideout to open portals to an expedition.', ''
  ].join('\n'))
  const panel = overlay.widget('price-check')
  const areas = panel.locator('[data-trade-presets]')
  await expect(areas).toBeVisible()
  await expect(panel.locator('[data-stat-row]').filter({ hasText: 'Black Scythe Mercenaries' })).toBeVisible()
  await overlay.snap('logbook areas')
  await areas.getByText('II', { exact: true }).click()
  await expect(panel.locator('[data-stat-row]').filter({ hasText: 'Knights of the Sun' })).toBeVisible()
  await expect(panel.locator('[data-stat-row]').filter({ hasText: 'Black Scythe Mercenaries' })).toHaveCount(0)
})

// Gear to craft on (item level 82 and up, not finished) can be searched as a base.
test('a rare ring switches to Base item and back', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/rare-ring.txt')
  const panel = overlay.widget('price-check')
  const tabs = panel.locator('[data-trade-presets]')
  const life = panel.locator('[data-stat-row]').filter({ hasText: /to maximum Life/i })
  await expect(tabs.getByRole('button')).toHaveText(['Pseudo', 'Base item'])
  await expect(life.first()).toBeVisible()
  await expect(panel.locator('[data-base-preset]')).toBeVisible()
  await overlay.snap('preset switch, pseudo')
  await tabs.getByText('Base item', { exact: true }).click()
  await expect(tabs.getByRole('button', { name: 'Base item' })).toHaveAttribute('aria-pressed', 'true')
  await expect(life).toHaveCount(0)
  // The Base step does the same to the Pseudo search: not offered twice.
  await expect(panel.locator('[data-base-preset]')).toHaveCount(0)
  await overlay.snap('preset switch, base item')
  await tabs.getByText('Pseudo', { exact: true }).click()
  await expect(life.first()).toBeVisible()
  expect(overlay.errors).toEqual([])
})

test('a rare map switches to Bulk and back', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/map-rare-t16.txt')
  const panel = overlay.widget('price-check')
  const tabs = panel.locator('[data-trade-presets]')
  await expect(tabs.getByRole('button')).toHaveText(['Pseudo', 'Bulk'])
  await overlay.snap('preset switch, map')
  await tabs.getByText('Bulk', { exact: true }).click()
  await expect(tabs.getByRole('button', { name: 'Bulk' })).toHaveAttribute('aria-pressed', 'true')
  await overlay.snap('preset switch, map bulk')
  await tabs.getByText('Pseudo', { exact: true }).click()
  await expect(tabs.getByRole('button', { name: 'Pseudo' })).toHaveAttribute('aria-pressed', 'true')
  expect(overlay.errors).toEqual([])
})

test('a finished item offers no preset switch', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem(`${readFileSync(new URL('../fixtures/items/rare-ring.txt', import.meta.url), 'utf-8').trimEnd()}\n--------\nCorrupted\n`)
  const panel = overlay.widget('price-check')
  await expect(panel.locator('[data-stat-row]').first()).toBeVisible()
  await expect(panel.locator('[data-trade-presets]')).toHaveCount(0)
})
