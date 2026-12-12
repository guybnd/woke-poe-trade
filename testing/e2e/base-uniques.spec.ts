// The uniques a gear base can become (Guy, 12 Dec, picks B/B): the price
// check's side list "Uniques on <base>" for a normal, magic or rare base in
// both games, and Ctrl+Space tucking a base's uniques, priced or not, under
// the base's own row. Both games, real items.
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

// The side list's "Uniques on" group: its heading, then its rows.
function sideList (overlay: Overlay, base: string) {
  return overlay.page.getByRole('button', { name: new RegExp(`Uniques on ${base}`) })
}

test('PoE 2: a normal Fierce Greathelm lists Blood Price beside the check', async ({ overlay }) => {
  await routePoe2Ninja(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem(FIERCE_GREATHELM)
  await expect(sideList(overlay, 'Fierce Greathelm')).toBeVisible({ timeout: 15_000 })
  await expect(overlay.page.locator('.w-pc-side').getByText('Blood Price').first()).toBeVisible()
  await overlay.snap('poe2 base uniques normal')
})

test('PoE 2: a magic Temple Maul lists Shyaba at its price', async ({ overlay }) => {
  await routePoe2Ninja(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2' })
  await overlay.copyItem('poe2/MagicItem.txt')
  await expect(sideList(overlay, 'Temple Maul')).toBeVisible({ timeout: 15_000 })
  const row = overlay.page.locator('.w-pc-side').getByText('Shyaba').first()
  await expect(row).toBeVisible()
  await row.hover()
  await expect(overlay.page.getByRole('tooltip')).toContainText('Shyaba')
  await overlay.snap('poe2 base uniques magic')
})

test('PoE 2: Ctrl+Space puts Blood Price under the Fierce Greathelm row', async ({ overlay }) => {
  await routePoe2Ninja(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', widgets: [] })
  const { panel, box } = await palette(overlay)
  await expect(async () => {
    await box.fill('fierce greathelm')
    await expect(panel.locator('[data-under]').filter({ hasText: 'Blood Price' })).toBeVisible({ timeout: 1000 })
  }).toPass({ timeout: 20_000 })
  await overlay.snap('poe2 search base uniques')
})

test('PoE 2: Ctrl+Space puts a priced unique under its base too', async ({ overlay }) => {
  await routePoe2Ninja(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', widgets: [] })
  const { panel, box } = await palette(overlay)
  await expect(async () => {
    await box.fill('temple maul')
    await expect(panel.locator('[data-under]').filter({ hasText: 'Shyaba' })).toBeVisible({ timeout: 1000 })
  }).toPass({ timeout: 20_000 })
})

test('PoE 1: a rare Heavy Belt lists its uniques beside the check', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot()
  await overlay.copyItem('items/rare-belt-catalysed.txt')
  await expect(sideList(overlay, 'Heavy Belt')).toBeVisible({ timeout: 15_000 })
  const side = overlay.page.locator('.w-pc-side')
  await expect(side.getByText('Mageblood').first()).toBeVisible()
  // A rare isn't what an Orb of Chance works on: no Chance line.
  await expect(side.getByText('An Orb of Chance can make one of these')).toHaveCount(0)
  await overlay.snap('poe1 base uniques rare')
})

test('PoE 1: Ctrl+Space puts every unique under its base row', async ({ overlay }) => {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ widgets: [] })
  const { panel, box } = await palette(overlay)
  await expect(async () => {
    await box.fill('rustic sash')
    await expect(panel.locator('[data-under]').first()).toBeVisible({ timeout: 1000 })
  }).toPass({ timeout: 20_000 })
  for (const name of ['Prismweave', 'Feastbind', 'Faminebind', 'The Retch']) {
    await expect(panel.locator('[data-under]').filter({ hasText: name }).first()).toBeVisible()
  }
  await overlay.snap('poe1 search base uniques')
})
