// The uniques a gear base can become (Guy, 12 Dec, picks A/A): the price
// check's "Can be" line on a normal, magic or rare base, the side list's
// "Uniques on" in PoE 2, and Ctrl+Space listing a base's uniques with or
// without a price. Both games, real items.
import { test, expect } from './harness'
import type { Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })

// Guy's own check: a normal Fierce Greathelm, whose one unique (Blood Price)
// has no poe.ninja price on a new league's first day.
const FIERCE_GREATHELM = [
  'Item Class: Helmets',
  'Rarity: Normal',
  'Superior Fierce Greathelm',
  '--------',
  'Quality: +20% (augmented)',
  'Armour: 154 (augmented)',
  '--------',
  'Requires: Level 33, 46 (augmented) Str',
  '--------',
  'Item Level: 62'
].join('\n')

// 1 div = 400 ex. Shyaba (Temple Maul) at 2 div; Blood Price unpriced.
const CORE = { items: [], rates: { exalted: 400, chaos: 50 }, primary: 'divine', secondary: 'chaos' }
async function routePoe2Ninja (overlay: Overlay) {
  await overlay.page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  await overlay.page.route('**/poe.ninja/poe2/api/economy/exchange/current/overview*', route => route.fulfill({ json: { core: CORE, items: [], lines: [] } }))
  await overlay.page.route('**/poe.ninja/poe2/api/economy/stash/current/item/overview*', route => {
    const type = new URL(route.request().url()).searchParams.get('type')
    return route.fulfill({
      json: type === 'UniqueWeapons'
        ? { core: CORE, lines: [{ name: 'Shyaba', baseType: 'Temple Maul', primaryValue: 2, listingCount: 40 }] }
        : { core: CORE, lines: [] }
    })
  })
}

async function palette (overlay: Overlay) {
  const panel = overlay.widget('woke-search')
  const box = panel.getByRole('textbox', { name: 'Search', exact: true })
  await expect(async () => {
    if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
    await expect(box).toBeFocused({ timeout: 1000 })
  }).toPass({ timeout: 15_000 })
  return { panel, box }
}

test('PoE 2: a normal Fierce Greathelm can be Blood Price, with no price yet', async ({ overlay }) => {
  await routePoe2Ninja(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem(FIERCE_GREATHELM)
  const panel = overlay.widget('price-check')
  const line = panel.locator('[data-base-uniques]')
  await expect(line).toBeVisible({ timeout: 15_000 })
  await expect(line.locator('[data-base-unique]')).toHaveCount(1)
  await expect(line.locator('[data-unique="Blood Price"]')).toContainText('no price yet')
  await expect(line.locator('[data-base-uniques-more]')).toHaveCount(0)
  // The side list, which PoE 2 never loaded before.
  await expect(overlay.page.getByRole('button', { name: /Uniques on Fierce Greathelm/ })).toBeVisible()
  await overlay.snap('poe2 base uniques normal')
})

test('PoE 2: a magic Temple Maul can be Shyaba at its price', async ({ overlay }) => {
  await routePoe2Ninja(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem('poe2/MagicItem.txt')
  const chip = overlay.widget('price-check').locator('[data-base-unique][data-unique="Shyaba"]')
  await expect(chip).toBeVisible({ timeout: 15_000 })
  await expect(chip).not.toContainText('no price yet', { timeout: 15_000 })
  await chip.hover()
  await expect(overlay.page.getByRole('tooltip')).toContainText('Shyaba')
  await overlay.snap('poe2 base uniques magic')
})

test('PoE 2: Ctrl+Space for a base lists its unpriced unique', async ({ overlay }) => {
  await routePoe2Ninja(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', widgets: [] })
  const { panel, box } = await palette(overlay)
  await expect(async () => {
    await box.fill('fierce greathelm')
    await expect(panel.getByText('Uniques on Fierce Greathelm')).toBeVisible({ timeout: 1000 })
  }).toPass({ timeout: 20_000 })
  // The results' own row (it says its base), not the base card's list.
  await expect(panel.getByRole('button', { name: /Blood Price.*Fierce Greathelm ·/ }).first()).toBeVisible()
  await overlay.snap('poe2 search base uniques')
})

test('PoE 2: Ctrl+Space lists a priced unique on the base too', async ({ overlay }) => {
  await routePoe2Ninja(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', widgets: [] })
  const { panel, box } = await palette(overlay)
  await expect(async () => {
    await box.fill('temple maul')
    await expect(panel.getByText('Uniques on Temple Maul')).toBeVisible({ timeout: 1000 })
  }).toPass({ timeout: 20_000 })
  await expect(panel.getByRole('button', { name: /Shyaba.*Temple Maul ·/ }).first()).toBeVisible()
})

test('PoE 1: a rare Heavy Belt names its priciest uniques, the rest on hover', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot()
  await overlay.copyItem('items/rare-belt-catalysed.txt')
  const line = overlay.widget('price-check').locator('[data-base-uniques]')
  await expect(line).toBeVisible({ timeout: 15_000 })
  await expect(line.locator('[data-base-unique]')).toHaveCount(2)
  await expect(line.locator('[data-base-unique]').first()).toHaveAttribute('data-unique', 'Mageblood', { timeout: 15_000 })
  await expect(line.locator('[data-base-uniques-more]')).toHaveText(/^\+\d+ more$/)
  await line.locator('[data-base-uniques-more]').hover()
  await expect(overlay.page.getByRole('tooltip')).toContainText("Kaom's Binding")
  await overlay.snap('poe1 base uniques rare')
})

test('PoE 1: Ctrl+Space for a base lists every unique on it', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ widgets: [] })
  const { panel, box } = await palette(overlay)
  await expect(async () => {
    await box.fill('rustic sash')
    await expect(panel.getByText('Uniques on Rustic Sash')).toBeVisible({ timeout: 1000 })
  }).toPass({ timeout: 20_000 })
  for (const name of ['Prismweave', 'Feastbind', 'Faminebind', 'The Retch']) {
    await expect(panel.getByRole('button', { name: new RegExp(name) }).first()).toBeVisible()
  }
  await overlay.snap('poe1 search base uniques')
})
