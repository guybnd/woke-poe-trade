// A captured beast's Blood Altar recipes beside its price check (WOKEPOET-485):
// under the instant card, and next to the full window. Craicic Vassal makes a
// map's implicit on its own (3.30: no filler beasts) and corrupts a map twice
// with a Fenumal Scorpion, whose row price checks the Scorpion.
import { readFileSync } from 'fs'
import { test, expect } from './harness'

test('captured beast: the instant card lists its Blood Altar recipes', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/beast-craicic-vassal.txt')
  const card = overlay.page.getByTestId('instant-ninja-card')
  await expect(card.getByTestId('instant-ninja-price')).toHaveText('1⇄38')
  const altar = card.getByTestId('beast-altar')
  await expect(altar).toContainText('2 recipes')
  const rows = altar.getByTestId('beast-altar-recipe')
  await expect(rows.first()).toContainText('Corrupt a map to have an Implicit Modifier')
  await expect(rows.first()).toContainText('This beast alone')
  await expect(rows.nth(1)).toContainText('Fenumal Scorpion')
  await expect(rows.nth(1)).toContainText('22')
  await expect(altar).not.toContainText('any rare')
  // The way to live trade offers shows on every beast card, not only when poe.ninja's
  // price is in doubt: the recipe list read as the whole check (Discord, 2026-12-02).
  await expect(card.getByTestId('instant-ninja-live')).toBeVisible()
  await expect(card.getByTestId('instant-ninja-live')).toContainText('Price check')
  await overlay.snap('craicic vassal instant card with recipes')
  // Another beast's name price checks it.
  await rows.nth(1).getByRole('button', { name: 'Fenumal Scorpion' }).click()
  await expect(overlay.widget('price-check').getByText('Fenumal Scorpion').first()).toBeVisible()
})

test('captured beast: the full price check shows the recipes beside the window', async ({ overlay }) => {
  // The full window for it, not the instant card by the item.
  await overlay.boot({
    patch: (config: any) => { // eslint-disable-line @typescript-eslint/no-explicit-any
      config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check').wokeNinjaInstant = false
    }
  })
  await overlay.copyItem('items/beast-craicic-vassal.txt')
  await expect(overlay.page.locator('#price-window')).toBeVisible()
  const altar = overlay.page.getByTestId('beast-altar')
  await expect(altar).toContainText('Corrupt a map twice')
  await overlay.snap('craicic vassal window with recipes')
})

test('captured beast: Space on the card opens the trade window, the recipes still beside it', async ({ overlay, fakeApp }) => {
  await overlay.boot()
  await overlay.copyItem('items/beast-craicic-vassal.txt')
  const card = overlay.page.getByTestId('instant-ninja-card')
  await expect(card.getByTestId('instant-ninja-live')).toBeVisible()
  expect(fakeApp.requests.some(r => r.url.includes('/api/trade/search/'))).toBe(false)
  await overlay.page.keyboard.press('Space')
  await expect(card).toHaveCount(0)
  await expect(overlay.page.locator('#price-window')).toBeVisible()
  // Space asks for live offers: the trade search runs.
  await expect.poll(() => fakeApp.requests.some(r => r.url.includes('/api/trade/search/'))).toBe(true)
  await expect(overlay.page.getByTestId('beast-altar')).toContainText('Corrupt a map twice')
})

test('captured beast poe.ninja has no price for: the trade window opens at once', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/beast-fenumal-plagued-arachnid.txt')
  await expect(overlay.page.locator('#price-window')).toBeVisible()
  await expect(overlay.page.getByTestId('instant-ninja-card')).toHaveCount(0)
  await expect(overlay.page.getByTestId('beast-altar')).toContainText('Imprint of a Rare Talisman')
  // Beast mods have no trade filter: no mods section, no Add a mod.
  await expect(overlay.widget('price-check').getByText(/^(Mods 0 of|No mods)/)).toBeHidden()
  await expect(overlay.widget('price-check').getByText('Add a mod')).toBeHidden()
  await overlay.snap('fenumal plagued arachnid window')
})

test('unique beast poe.ninja prices: the quick card, like any other priced beast', async ({ overlay }) => {
  // Black Mórrigan opened the trade window while Wild Brambleback got the card (Discord, 2026-12-02).
  await overlay.boot()
  await overlay.copyItem('items/beast-black-morrigan.txt')
  const card = overlay.page.getByTestId('instant-ninja-card')
  await expect(card.getByTestId('instant-ninja-price')).toHaveText('1⇄30')
  await expect(card.getByTestId('instant-ninja-live')).toBeVisible()
  await expect(card.getByTestId('beast-altar')).toBeVisible()
  await expect(overlay.page.locator('#price-window')).toHaveCount(0)
  await overlay.snap('black morrigan instant card')
})

// Beast mods have no trade filter, so the window doesn't list them or offer Add a
// mod. The one that matters for price, the chance not to be consumed at the Blood
// Altar, shows for this copy and as a tag on the listings that have it (real
// Wild Hellion Alpha listings, 2026-12-02: none, 20%, none, 10%).
const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
const BEASTS: unknown[] = JSON.parse(readFileSync(new URL('../fixtures/trade/listing-beasts.json', import.meta.url), 'utf-8'))

async function fakeBeastTrade (page: import('@playwright/test').Page, oneSeller = false) {
  await page.route('**/api/trade/search/**', (route) => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({ id: 'q', total: BEASTS.length, result: BEASTS.map((_, i) => `r${i}`) })
  }))
  await page.route('**/api/trade/fetch/**', (route) => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({
      result: BEASTS.map((item, i) => ({
        id: `r${i}`,
        item,
        listing: oneSeller
          ? { indexed: new Date().toISOString(), fee: 1, price: { amount: 100, currency: 'chaos' }, account: { name: 'seller', lastCharacterName: 'char' } }
          : { indexed: new Date().toISOString(), fee: 1, price: { amount: 100 + i * 50, currency: 'chaos' }, account: { name: `seller${i}`, lastCharacterName: `char${i}` } }
      }))
    })
  }))
}

test('captured beast: no unsearchable mods, its keep chance on the check and the listings', async ({ overlay }) => {
  const page = overlay.page
  await fakeBeastTrade(page)
  await overlay.boot()
  await overlay.copyItem('items/beast-wild-hellion-alpha-keep.txt')
  const panel = overlay.widget('price-check')
  await expect(page.locator('#price-window')).toBeVisible()
  await expect(page.getByTestId('beast-keep')).toHaveText(/20% chance this beast isn't used up/)
  await expect(panel.getByText(/^(Mods 0 of|No mods)/)).toBeHidden()
  await expect(panel.getByText('Add a mod')).toBeHidden()
  await expect(panel.getByText('Farric Presence')).toBeHidden()
  const rows = panel.locator('.w-pc-table tbody tr')
  await expect(rows).toHaveCount(4)
  await expect(panel.locator('[data-beast-keep]')).toHaveText(['20% keep', '10% keep'])
  await overlay.snap('wild hellion alpha keep chance')
})

test('a beast without the keep mod shows no keep line', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/beast-craicic-vassal.txt')
  const card = overlay.page.getByTestId('instant-ninja-card')
  await expect(card.getByTestId('beast-altar')).toBeVisible()
  await expect(card.getByTestId('beast-keep')).toHaveCount(0)
})

test('Keep only: shows the loaded beast listings with the keep mod, and says it filters what loaded', async ({ overlay }) => {
  const page = overlay.page
  await fakeBeastTrade(page)
  await overlay.boot()
  await overlay.copyItem('items/beast-wild-hellion-alpha-keep.txt')
  const panel = overlay.widget('price-check')
  const listingRows = panel.locator('.w-pc-table tbody tr:not(.w-pc-local-hint)')
  await expect(listingRows).toHaveCount(4)
  const chip = panel.locator('[data-keep-only]')
  await expect(chip).toBeVisible()
  await expect(chip).toHaveAttribute('aria-pressed', 'false')
  await expect(panel.locator('[data-keep-only-hint]')).toHaveCount(0)
  await chip.click()
  await expect(chip).toHaveAttribute('aria-pressed', 'true')
  await expect(listingRows).toHaveCount(2)
  await expect(panel.locator('[data-beast-keep]')).toHaveText(['20% keep', '10% keep'])
  await expect(panel.locator('[data-keep-only-hint]')).toHaveText(/can't search for this mod.*2 of the 4 listings the search found have it/)
  await overlay.snap('beast keep only')
  await chip.click()
  await expect(listingRows).toHaveCount(4)
  await expect(panel.locator('[data-keep-only-hint]')).toHaveCount(0)
})

test('one seller: keep and plain beasts at one price stay apart, so Keep only shows just the keep ones', async ({ overlay }) => {
  await fakeBeastTrade(overlay.page, true)
  await overlay.boot()
  await overlay.copyItem('items/beast-wild-hellion-alpha-keep.txt')
  const panel = overlay.widget('price-check')
  const listingRows = panel.locator('.w-pc-table tbody tr:not(.w-pc-local-hint)')
  // none, 20, none, 10: the two plain ones fold into one row, each keep copy keeps its own.
  await expect(listingRows).toHaveCount(3)
  await panel.locator('[data-keep-only]').click()
  await expect(listingRows).toHaveCount(2)
  await expect(panel.locator('[data-beast-keep]')).toHaveText(['20% keep', '10% keep'])
  await expect(panel.locator('.w-pc-foot')).toContainText('2 without the keep mod hidden')
})
