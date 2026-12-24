// Stacked decks: cards from Client.txt counted into a session on the dock
// card, a big-hit popup, the session saved to Sessions once it goes
// quiet, and the price check's open-or-sell chip.
import type { Page } from '@playwright/test'
import { test, expect, fixtureText, openWindow } from './harness'

const TYPE = 'woke-stacked-decks'
const DENSE = '**/poe.ninja/poe1/api/economy/current/dense/overviews*'
// Each line has its own tick counter, as in the game's log, and the time it was
// written: one that is there before the page reads the log counts by it.
let tick = 3725546
const p2 = (n: number) => String(n).padStart(2, '0')
const stamp = () => { const d = new Date(); return `${d.getFullYear()}/${p2(d.getMonth() + 1)}/${p2(d.getDate())} ${p2(d.getHours())}:${p2(d.getMinutes())}:${p2(d.getSeconds())}` }
const card = (name: string) => `${stamp()} ${tick++} 1186a8a3 [INFO Client 4567] : Card drawn from the deck: <divination>{${name}}`

// The fixture's prices (Divine Orb 180c, The Doctor 900c, Rain of Chaos 0.5c),
// with a Stacked Deck at 3c, The Lover at 1c and a fake Thirst for Knowledge.
async function routePrices (page: Page) {
  const dense = JSON.parse(fixtureText('http/poe.ninja/poe1/api/economy/current/dense/overviews.json'))
  const currency = dense.currencyOverviews.find((o: { type: string }) => o.type === 'Currency')
  currency.lines.push({ name: 'Stacked Deck', chaos: 3, graph: [0, 0, 0, 0, 0, 0, 0] })
  const cards = dense.itemOverviews.find((o: { type: string }) => o.type === 'DivinationCard')
  cards.lines.push({ name: 'The Lover', chaos: 1, graph: [0, 0, 0, 0, 0, 0, 0] })
  // A fake: priced on one day only, at 14,000c (Thirst for Knowledge read 14,139c).
  cards.lines.push({ name: 'Thirst for Knowledge', chaos: 14000, graph: [null, null, null, null, null, null, 0] })
  await page.route(DENSE, route => route.fulfill({ json: dense }))
}

// Every config has the tracker (Config.ts); this sets it up.
function tracker (extra: Record<string, unknown> = {}) {
  return (config: { widgets: Array<{ wmType: string }> }) => {
    const w = config.widgets.find(x => x.wmType === TYPE)
    if (!w) throw new Error('No Stacked decks widget in the default config')
    Object.assign(w, { session: null, seenUntil: 0, hitDiv: 1, hitPopup: true, hitSound: false, ...extra })
  }
}

test('cards from the log add up on the dock card, and a big hit pops up', async ({ overlay, page }) => {
  await routePrices(page)
  await overlay.boot({ patch: tracker() })
  const icon = overlay.dockIcon('stacked-decks')
  // Nothing on screen until the first card.
  await expect(icon).toHaveCount(0)

  await overlay.log([card('Rain of Chaos'), card('The Lover')])
  await expect(icon).toBeVisible()
  await overlay.hoverDockIcon('stacked-decks')
  const stats = icon.locator('[data-deck="stats"]')
  await expect(stats.locator('[data-stat="opened"]')).toHaveText('2')
  // 2 decks at 3c, cards worth 1.5c.
  await expect(stats.locator('[data-stat="spent"]')).toHaveText('6 c', { timeout: 15_000 })
  await expect(stats.locator('[data-stat="got"]')).toHaveText('1.5 c')
  await expect(stats.locator('[data-stat="result"]')).toHaveText('−4.5 c')
  // Both are under 2c: folded into one line, still counted.
  await expect(icon.locator('[data-deck="card"]')).toHaveCount(0)
  await expect(icon.locator('[data-deck="cheap"]')).toContainText('2 cards under 2 c')

  await overlay.log([card('The Doctor')])
  const hit = page.locator('[data-deck="big-hit"]')
  await expect(hit).toContainText('The Doctor')
  await expect(hit).toContainText('5 div')
  await expect(hit).toContainText('Deck 3')
  await overlay.snap('stacked decks big hit')

  await overlay.hoverDockIcon('stacked-decks')
  await expect(stats.locator('[data-stat="opened"]')).toHaveText('3')
  // 901.5c of cards for 9c: +892.5c, about 5 div; without the Doctor, -7.5c.
  await expect(stats.locator('[data-stat="result"]')).toHaveText('+5 div')
  await expect(stats.locator('[data-stat="without-top"]')).toHaveText('−7.5 c')
  // Round-2 polish (sd-strip): a stat strip, Result first and big; "without top
  // card" is a small line with the card's art (its item tooltip on the art).
  await expect(stats.locator('[data-stat-strip] > *').first()).toHaveAttribute('data-stat', 'Result')
  await expect(stats.locator('[data-deck="without-top"] [data-item-tip]')).toHaveCount(1)
  await expect(stats.locator('[data-stat="without-top"]')).toHaveAttribute('title', 'The result without one The Doctor')
  await expect(icon.locator('[data-deck="card"]').first()).toContainText('The Doctor')
  // Each card is the shared line item: leave The Doctor out (it stays,
  // struck) and Result drops it; count it again.
  const doctor = icon.locator('[data-deck="card"]').filter({ hasText: 'The Doctor' })
  await doctor.hover()
  await doctor.locator('[data-line-out]').click()
  await expect(doctor).toContainText('left out')
  await expect(stats.locator('[data-stat="result"]')).toHaveText('−7.5 c')
  await doctor.locator('[data-line-out]').click()
  await expect(doctor).not.toContainText('left out')
  await expect(stats.locator('[data-stat="result"]')).toHaveText('+5 div')
  await overlay.snap('stacked decks dock card')

  // Saved a moment after the last card.
  await expect.poll(() => overlay.savedWidget(TYPE)?.session?.draws, { timeout: 10_000 }).toEqual(['Rain of Chaos', 'The Lover', 'The Doctor'])

  // New session saves this one and takes the icon away until the next card.
  const newSession = icon.getByRole('button', { name: 'New session' })
  const box = await newSession.boundingBox()
  await overlay.moveMouse(Math.round(box!.x + box!.width / 2), Math.round(box!.y + box!.height / 2))
  await newSession.click()
  await expect(icon).toHaveCount(0)
  await overlay.log([card('Rain of Chaos')])
  await expect(icon).toBeVisible()
  await overlay.hoverDockIcon('stacked-decks')
  await expect(stats.locator('[data-stat="opened"]')).toHaveText('1')
})

test('cheap cards can be left out of Got and Result', async ({ overlay, page }) => {
  await routePrices(page)
  await overlay.boot({ patch: tracker({ countCheap: false }) })
  // Her Mask isn't on poe.ninja (too few trades): a common card, so it folds too.
  await overlay.log([card('Rain of Chaos'), card('The Lover'), card('Her Mask')])
  const icon = overlay.dockIcon('stacked-decks')
  await expect(icon).toBeVisible()
  await overlay.hoverDockIcon('stacked-decks')
  const stats = icon.locator('[data-deck="stats"]')
  await expect(stats.locator('[data-stat="spent"]')).toHaveText('9 c', { timeout: 15_000 })
  await expect(stats.locator('[data-stat="got"]')).toHaveText('0 c')
  await expect(stats.locator('[data-stat="result"]')).toHaveText('−9 c')
  await expect(icon.locator('[data-deck="card"]')).toHaveCount(0)
  // Round-2 polish (sd-notes): the note is a chip, its sentence in the hover.
  const unlisted = icon.locator('[data-deck="unlisted-note"]')
  await expect(unlisted).toContainText('1 unlisted = 0')
  await expect(unlisted).toHaveAttribute('title', /^1 card isn't on poe\.ninja \(too few trades\) and count as 0\./)
  const fold = icon.locator('[data-deck="cheap"]')
  await expect(fold).toContainText('3 cards under 2 c')
  await expect(fold).toContainText('not counted')
  const box = await fold.boundingBox()
  await overlay.moveMouse(Math.round(box!.x + box!.width / 2), Math.round(box!.y + box!.height / 2))
  await fold.click()
  await expect(icon.locator('[data-deck="cheap-card"]')).toHaveCount(3)
  await expect(icon.locator('[data-deck="cheap-card"]').filter({ hasText: 'Her Mask' })).toContainText('—')
})

test("a card poe.ninja priced on one day only doesn't count, or pop up as a big hit", async ({ overlay, page }) => {
  await routePrices(page)
  await overlay.boot({ patch: tracker() })
  await overlay.log([card('Rain of Chaos')])
  const icon = overlay.dockIcon('stacked-decks')
  await expect(icon).toBeVisible()
  await overlay.hoverDockIcon('stacked-decks')
  const stats = icon.locator('[data-deck="stats"]')
  // Prices are in before the fake card comes, so a popup would show at once.
  await expect(stats.locator('[data-stat="spent"]')).toHaveText('3 c', { timeout: 15_000 })
  await overlay.log([card('Thirst for Knowledge')])
  await overlay.hoverDockIcon('stacked-decks')
  await expect(stats.locator('[data-stat="spent"]')).toHaveText('6 c')
  await expect(page.locator('[data-deck="big-hit"]')).toHaveCount(0)
  await expect(stats.locator('[data-stat="got"]')).toHaveText('0.5 c')
  const heldNote = icon.locator('[data-deck="held-note"]')
  await expect(heldNote).toContainText('1 held')
  await expect(heldNote).toHaveAttribute('title', /^1 card has a poe\.ninja price that looks fake/)
  const row = icon.locator('[data-deck="card"]').filter({ hasText: 'Thirst for Knowledge' })
  await expect(row).toContainText('—')
  await expect(row.locator('[data-held]')).toHaveAttribute('title', /poe\.ninja: .* on the one day it had a price/)
  // Its item tooltip shows poe.ninja's price, and says it looks fake.
  await row.getByText('Thirst for Knowledge').hover()
  await expect(page.locator('[data-tip="doubt"]')).toContainText('on the one day it had a price')
  await expect(page.locator('[data-deck="big-hit"]')).toHaveCount(0)
})

test('a quiet session is saved and shows in Sessions', async ({ overlay, page }) => {
  await routePrices(page)
  const longAgo = Date.now() - 20 * 60_000
  await overlay.boot({
    overlayActive: true,
    // Sessions reads in the app's unit (its own orb toggle went): Divines here.
    patch: (config: any) => {
      config.woke = { ...(config.woke ?? {}), priceUnit: { poe1: 'div' } }
      openWindow('woke-session-analytics')(config)
      return tracker({
        seenUntil: longAgo,
        session: { id: 'deck-e2e', league: 'Testleague', startedAt: longAgo - 60_000, lastAt: longAgo, draws: ['The Apothecary', 'Rain of Chaos', 'Rain of Chaos'], deckChaos: 3, divine: 180 }
      })(config)
    }
  })
  // Over 15 minutes since its last card: saved, and the session is cleared.
  await expect.poll(() => overlay.savedWidget(TYPE)?.session, { timeout: 15_000 }).toBeNull()

  const panel = overlay.widget('woke-session-analytics')
  await panel.getByRole('tab', { name: 'Stacked decks' }).click()
  const history = panel.locator('[data-deck="history"]')
  // Saved sessions stay between tests: find this one by its best card.
  const row = history.locator('.w-row').filter({ hasText: 'The Apothecary' })
  // 1801c for 9c: +1792c, about 10 div.
  await expect(row).toContainText('+10 div', { timeout: 15_000 })
  await expect(row).toContainText('3')
  // Round-2 polish (sd-past): the best card's art in its item tooltip, a green bar behind a win.
  await expect(row.locator('[data-item-tip] img, [data-item-tip] i').first()).toBeVisible()
  await expect(row.locator('[data-deck="result-bar"]')).toHaveCSS('right', '0px')
  await overlay.snap('stacked decks history')
  await row.click()
  await expect(history.locator('[data-stat="opened"]')).toHaveText('3')
  await expect(history.locator('[data-deck="luck"]')).toContainText('a deck')
  // Round-2 polish (sd-luck): a gauge with the got mark, a top/bottom tag, the sentence in its hover.
  const gauge = history.locator('[data-deck="luck-gauge"]')
  await expect(gauge.locator('[data-deck="luck-got"]')).toHaveCount(1)
  await expect(gauge.locator('[data-deck="luck-rank"]')).toHaveText(/^(top|bottom) \d+%$/)
  await expect(gauge).toHaveAttribute('title', /(Luckier|Unluckier) than \d+% of sessions like it/)
  await overlay.snap('stacked decks history session')
})

test('price check of a Stacked Deck says whether to open or sell', async ({ overlay, page }) => {
  await routePrices(page)
  await overlay.boot()
  await overlay.copyItem('items/currency-stacked-deck.txt')
  const chip = overlay.widget('price-check').locator('[data-deck="verdict"]')
  await expect(chip).toBeVisible({ timeout: 15_000 })
  // What your opens were worth, or the drop rates' guess before you have 100.
  await expect(chip).toContainText(/(Your opens: |Drop rates: ~).+ avg/)
})
