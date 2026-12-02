// A captured beast's Blood Altar recipes beside its price check (WOKEPOET-485):
// under the instant card, and next to the full window. Craicic Vassal makes a
// map's implicit on its own (3.30: no filler beasts) and corrupts a map twice
// with a Fenumal Scorpion, whose row price checks the Scorpion.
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
