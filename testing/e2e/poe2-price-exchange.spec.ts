// PoE 2's instant price card for an exchange currency: poe.ninja's price, then
// what it trades at in each Currency Exchange pair (its detail page), and the
// flip when the pairs disagree. poe.ninja's PoE 2 replies are stubbed here.
import { test, expect } from './harness'
import type { Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })

const ANNUL = `Item Class: Stackable Currency
Rarity: Currency
Orb of Annulment
--------
Stack Size: 3/20
--------
Removes a random modifier from an item
--------
Right click this item then left click a magic or rare item to apply it.
`

// 1 div = 400 ex = 50 c; an annul at 0.03 div.
const CORE = { items: [], rates: { exalted: 400, chaos: 50 }, primary: 'divine', secondary: 'chaos' }

async function routeNinja (overlay: Overlay, details: unknown | null) {
  await overlay.page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  await overlay.page.route('**/poe.ninja/poe2/api/economy/exchange/current/overview*', route => {
    const type = new URL(route.request().url()).searchParams.get('type')
    return route.fulfill({
      json: type === 'Currency'
        ? { core: CORE, items: [{ id: 'annul', name: 'Orb of Annulment', category: 'Currency', detailsId: 'orb-of-annulment' }], lines: [{ id: 'annul', primaryValue: 0.03, volumePrimaryValue: 80 }] }
        : { core: CORE, items: [], lines: [] }
    })
  })
  await overlay.page.route('**/poe.ninja/poe2/api/economy/stash/current/item/overview*', route => route.fulfill({ json: { core: CORE, lines: [] } }))
  await overlay.page.route('**/poe.ninja/poe2/api/economy/exchange/current/details*', route => {
    const url = new URL(route.request().url())
    if (!details || url.searchParams.get('id') !== 'orb-of-annulment' || url.searchParams.get('type') !== 'Currency') return route.fulfill({ status: 404, json: {} })
    return route.fulfill({ json: details })
  })
}

// Pressed before the prices are in, the check opens the window: again until the card shows.
async function checkAnnul (overlay: Overlay) {
  const card = overlay.page.getByTestId('instant-ninja-card')
  await expect(async () => {
    await overlay.copyItem(ANNUL)
    // Long enough for a slow page: a second press on the item opens the window.
    await expect(card).toBeVisible({ timeout: 4000 })
  }).toPass({ timeout: 30_000 })
  return card
}

test('PoE 2 price card: an exchange currency shows its pairs and the flip', async ({ overlay }) => {
  await routeNinja(overlay, {
    pairs: [
      // Bought at 10 ex (0.025 div), sold for 0.03 div: +20%.
      { id: 'exalted', rate: 10, volumePrimaryValue: 30 },
      { id: 'divine', rate: 0.03, volumePrimaryValue: 50 },
      { id: 'chaos', rate: 1.3, volumePrimaryValue: 0.2 }
    ]
  })
  await overlay.boot({ game: 'poe2' })
  const card = await checkAnnul(overlay)
  const block = card.getByTestId('instant-ninja-exchange')
  await expect(block).toBeVisible({ timeout: 10_000 })
  const pairs = block.getByTestId('instant-ninja-pair')
  await expect(pairs).toHaveText(['10 ex each', '33 per div', '1.3 c eachthin'])
  await expect(block.getByTestId('instant-ninja-flip')).toHaveText('Flip +20%: buy with ex, sell for div')
  // Not a beast and poe.ninja's price is sure: no Price check button (the beast-only button stays PoE 1).
  await expect(card.getByTestId('instant-ninja-live')).toHaveCount(0)
  await overlay.snap('poe2 instant card exchange pairs')
})

test('PoE 2 price card: no pairs from poe.ninja, no Exchange block', async ({ overlay }) => {
  await routeNinja(overlay, null)
  // The annul's detail page, answered (with no pairs) before the block is looked for.
  const answered = overlay.page.waitForResponse(r => r.url().includes('/exchange/current/details') && r.url().includes('id=orb-of-annulment'))
  await overlay.boot({ game: 'poe2' })
  const card = await checkAnnul(overlay)
  await expect(card.getByTestId('instant-ninja-price')).toBeVisible()
  await answered
  // Two frames for the reply to be read and the card drawn.
  await overlay.page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))))
  await expect(card.getByTestId('instant-ninja-exchange')).toHaveCount(0)
})
