// PoE 2's Ctrl+Space parity answers (WOKEPOET-865): map cards, essences by
// mod and slot, Vaal Orb outcomes and the things to try, each shown with its
// real rows so the item tooltip gate sees them. PoE 1's palette is checked
// beside them: its examples stay its own.
import { test, expect } from './harness'
import type { Overlay } from './harness'
import type { Locator } from '@playwright/test'

test.describe.configure({ mode: 'parallel' })

async function palette (overlay: Overlay, game: 'poe1' | 'poe2' = 'poe2') {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot(game === 'poe2' ? { game: 'poe2', widgets: [] } : { widgets: [] })
  const panel = overlay.widget('woke-search')
  const box = panel.getByRole('textbox', { name: 'Search', exact: true })
  // The palette mounts lazily: a key pressed before it's there opens nothing.
  await expect(async () => {
    if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
    await expect(box).toBeFocused({ timeout: 1000 })
  }).toPass({ timeout: 15_000 })
  return { panel, box }
}

async function ask (panel: Locator, box: Locator, query: string, see: string | RegExp) {
  await expect(async () => {
    await box.fill(query)
    await expect(panel.getByText(see).first()).toBeVisible({ timeout: 1000 })
  }).toPass({ timeout: 20_000 })
}

test('map card: a map by its name and by its boss, and the unique maps', async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  await ask(panel, box, 'burial bog', 'Grudgelash, Vile Thorn')
  await expect(panel.getByText('Maps', { exact: true }).first()).toBeVisible()
  await overlay.snap('poe2 map card')
  await ask(panel, box, 'grudgelash', 'Burial Bog')
  await ask(panel, box, 'unique maps', 'All items dropped are converted to Gold')
  await overlay.snap('poe2 unique maps')
})

test('essences: life on boots, each tier priced', async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  await ask(panel, box, 'life boots', 'Essence of the Body on Boots')
  await panel.getByText('Essence of the Body on Boots').first().click()
  await expect(panel.getByText('Greater Essence of the Body').first()).toBeVisible({ timeout: 10_000 })
  await expect(panel.getByText('+(85-99) to maximum Life').first()).toBeVisible()
  await overlay.snap('poe2 essences life boots')
})

test('Vaal Orb: a slot\'s enchantments, and the slots for a mod', async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  await ask(panel, box, 'vaal boots', 'Vaal Orb on Boots')
  await panel.getByText('Vaal Orb on Boots').first().click()
  await expect(panel.getByText('(3-5)% increased Movement Speed').first()).toBeVisible({ timeout: 10_000 })
  await overlay.snap('poe2 vaal boots')
  await ask(panel, box, 'vaal max res', '+1% to all Maximum Elemental Resistances')
})

test('things to try: PoE 2\'s own examples on "?"', async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  await ask(panel, box, '?', 'Things to try')
  await expect(panel.getByText('life boots', { exact: true }).first()).toBeVisible()
  await expect(panel.getByText('vaal boots', { exact: true }).first()).toBeVisible()
  // None of PoE 1's.
  await expect(panel.getByText('valdo headhunter')).toHaveCount(0)
  await overlay.snap('poe2 things to try')
})

test('PoE 1 keeps its own examples and has none of the PoE 2 answers', async ({ overlay }) => {
  const { panel, box } = await palette(overlay, 'poe1')
  await ask(panel, box, '?', 'valdo headhunter')
  await expect(panel.getByText('vaal boots', { exact: true })).toHaveCount(0)
  await box.fill('vaal boots')
  await expect(panel.getByText('Vaal Orb on Boots')).toHaveCount(0)
})

// Every PoE 2 example answers with more than a web search. The currency sums
// ("1 div in ex") need poe.ninja's prices, which the fake game has none of.
const EXAMPLE_QUERIES = ['headhunter', 'burial bog', 'waystone mods more rarity', 'exalted', 'life boots', 'vaal boots', 'dangerous waystone mods', 'unid gold ring', 'item rarity', 'breach', 'atlas', 'death', 'league', 'keys']
test('every PoE 2 example gives an answer', async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  const answered: string[] = []
  for (const q of EXAMPLE_QUERIES) {
    try {
      await expect(async () => {
        await box.fill(q)
        await expect(panel.locator('[data-search-chips] button').filter({ hasNotText: /^(All|Web)\s*\d*$/ }).first()).toBeVisible({ timeout: 1500 })
      }).toPass({ timeout: 15_000 })
      answered.push(q)
    } catch {}
  }
  expect(answered).toEqual(EXAMPLE_QUERIES)
})

test('a gem\'s card: its tooltip, the wheel moves its level, numbers by level to 40', async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  await ask(panel, box, 'fireball', 'Fireball')
  await panel.getByText('Fireball', { exact: true }).first().click()
  await expect(panel.getByText('By level').first()).toBeVisible({ timeout: 10_000 })
  // Level 20's numbers in the table (1.0's game files), the column named for
  // what it is (Guy, 13 Dec); 21 to 40 behind a fold until opened.
  await expect(panel.getByText('266–399', { exact: true }).first()).toBeVisible()
  await expect(panel.locator('th[title^="Deals # to # Fire Damage"]').first()).toHaveText('Deals # to # Fire Damage')
  await expect(panel.getByText('3561–5342', { exact: true })).toHaveCount(0)
  await panel.getByRole('button', { name: /Levels 21 to 40/ }).click()
  await expect(panel.getByText('3561–5342', { exact: true }).first()).toBeAttached()
  // The tooltip starts at the gem's lowest level, its "Level: 3" line as the
  // game words it (no bar in PoE 2). Guy (17 Dec): the wheel moves the level
  // only in the box by that line, not anywhere over the tooltip.
  const tip = panel.locator('[data-tip-frame^="gem-"]').first()
  await expect(tip).toContainText('Level: 3')
  await tip.locator('header').hover()
  await overlay.page.mouse.wheel(0, -100)
  await overlay.page.waitForTimeout(150)
  await expect(tip).toContainText('Level: 3')
  const wheelBox = tip.locator('[data-level-wheel]')
  await wheelBox.hover()
  await expect(wheelBox).toContainText('Scroll: level')
  await overlay.page.mouse.wheel(0, -100)
  await expect(tip).toContainText('Level: 4')
  // The game's skill tooltip header: the skill's own icon, not the gem's orb.
  await expect(tip.locator('[data-skill-head] [data-skill-icon]')).toHaveAttribute('src', /poe2-skill-icons\/Fireball\.webp$/)
  await expect(tip.locator('[data-tip="gem-level"]')).toHaveCount(0)
  // The table lights the row of the level the tooltip shows.
  await expect(panel.locator('tbody tr').filter({ has: overlay.page.locator('td:first-child', { hasText: /^4$/ }) }).first()).toHaveAttribute('data-at-level', '')
  // GGG's recommended supports are left out (Guy: redundant).
  await expect(panel.getByText('Recommended supports')).toHaveCount(0)
  await overlay.snap('poe2 gem levels fireball')
})

// Guy (13 Dec): Entangle's fissure limit steps 4, 4, 4, 4, 5: lit only where
// it steps, its header naming the levels; the Gemling quality heading is short.
test("a gem's level table heads its columns with the game's words and lights the levels a stat steps at", async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  await ask(panel, box, 'entangle', 'Entangle')
  await panel.getByText('Entangle', { exact: true }).first().click()
  await expect(panel.getByText('By level').first()).toBeVisible({ timeout: 10_000 })
  const head = panel.locator('th[title="Limit # Fissures"]').first()
  await expect(head).toContainText('Limit # Fissures')
  await expect(head).toContainText('steps at 5 9 13 17')
  await expect(panel.locator('th', { hasText: /^#\d*$/ })).toHaveCount(0)
  // Str and Int by level (half each), and the part a line is about over its wording.
  await expect(panel.locator('th', { hasText: /^Str$/ })).toHaveCount(1)
  await expect(panel.locator('th', { hasText: /^Int$/ })).toHaveCount(1)
  await expect(panel.locator('th[title^="Vines: Deals"]').first()).toContainText('Vines')
  await expect(panel.getByText('Gemling (Advanced Thaumaturgy):', { exact: true }).first()).toBeVisible()
  await expect(panel.getByText('With Advanced Thaumaturgy', { exact: false })).toHaveCount(0)
  // The widget's own box has no height (its window is placed inside it), so
  // the card shot is the screen and the table shot is the table.
  await test.info().attach('poe2 entangle card', { body: await overlay.page.screenshot(), contentType: 'image/png' })
  // The table with its header row in view, as the screen shows it.
  await head.evaluate(el => el.scrollIntoView({ block: 'start' }))
  await test.info().attach('poe2 entangle level table', { body: await overlay.page.screenshot(), contentType: 'image/png' })
})

// Guy (13 Dec): the uncut gem a gem is cut from was a grey line at the tooltip's foot.
test("a gem's tooltip shows the uncut gem that cuts it as a badge in its corner", async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  await ask(panel, box, 'magnified', 'Magnified Area I')
  await panel.getByText('Magnified Area I', { exact: true }).first().click()
  const chip = panel.locator('header [data-tip="gem-source"]').first()
  await expect(chip).toHaveText('I', { timeout: 10_000 })
  await expect(chip).toHaveAttribute('title', 'Cut from an Uncut Support Gem of level 1 or higher')
  await expect(chip.locator('img.w-game-icon')).toBeVisible()
  // And the same sentence as a dim line in the tooltip body (Guy, 13 Dec, pick A).
  await expect(panel.getByText('Cut from an Uncut Support Gem of level 1 or higher', { exact: true }).first()).toBeVisible()
  // Inline on the result rows too (Guy, 13 Dec): Magnified Area I is cut from level I, II from III.
  const rows = panel.locator('button:has([data-tip="gem-source-inline"])')
  await expect(rows.filter({ hasText: 'Magnified Area I' }).first().locator('[data-tip="gem-source-inline"]')).toHaveText('I')
  await expect(rows.filter({ hasText: 'Magnified Area II' }).first().locator('[data-tip="gem-source-inline"]')).toHaveText('III')
  // The selected row draws its tooltip beside the list, so hovering it opens no second copy.
  const sel = panel.locator('button[data-selected]').first()
  await expect(sel).toHaveAttribute('data-no-item-tip', /drawn beside/)
  await sel.hover()
  await overlay.page.waitForTimeout(600)
  await expect(overlay.page.getByRole('tooltip')).toHaveCount(0)
  await overlay.snap('poe2 gem uncut chip magnified')
})

// Guy (12 Dec): "where we show affixes we should allow dropdown to see tiers".
test("a base's affix row opens to every tier, from PoE 2's 1.0 mod tiers", async ({ overlay }) => {
  const { panel, box } = await palette(overlay)
  await ask(panel, box, 'viper cap', 'Viper Cap')
  await panel.getByText('Viper Cap', { exact: true }).first().click()
  await expect(panel.getByText('Prefixes').first()).toBeVisible({ timeout: 10_000 })
  const row = panel.locator('[data-ladder-row]').filter({ hasText: 'maximum Life' }).first()
  await expect(row).toHaveAttribute('aria-expanded', 'false')
  await row.click()
  await expect(row).toHaveAttribute('aria-expanded', 'true')
  const ladder = panel.locator('[data-mod-ladder]').first()
  await expect(ladder).toContainText('T1')
  await expect(ladder).toContainText('ilvl')
  await overlay.snap('poe2 base affix tiers')
  await row.click()
  await expect(panel.locator('[data-mod-ladder]')).toHaveCount(0)
})
