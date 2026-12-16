// Craft (Alt + V): the hovered item as a game tooltip, every mod its kind of
// gear has (on it, can roll with chances, blocked with why), and pressing a
// currency for one real result, with undo. Real items from each game.
import { test, expect, type Overlay } from './harness'

const SLOW = { timeout: 20_000 }

// Opens big and in the middle, and a row's text has its column (a caret that
// rendered as two nodes once pushed it into the 3.4rem chance column).
async function roomy (overlay: Overlay, win: ReturnType<Overlay['widget']>) {
  const vw = overlay.page.viewportSize()!.width
  const box = (await win.locator('[data-craft]').boundingBox())!
  expect(box.width).toBeGreaterThan(vw * 0.6)
  expect(Math.abs(box.x + box.width / 2 - vw / 2)).toBeLessThan(vw * 0.05)
  const text = (await win.locator('[data-craft-row] > span:nth-child(3)').first().boundingBox())!
  expect(text.width).toBeGreaterThan(200)
}

async function open (overlay: Overlay, fixture: string, game?: 'poe2') {
  await overlay.boot(game ? { game } : {})
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem(fixture, 'Alt + V')
  const win = overlay.widget('woke-craft')
  await expect(win.locator('[data-craft]')).toBeVisible(SLOW)
  return win
}

test('Craft, PoE 1: a rare body armour, the full lists, an Exalted Orb pressed and undone', async ({ overlay }) => {
  const win = await open(overlay, 'items/rare-body-armour-tiers.txt')
  await expect(win.locator('[data-craft-card]')).toContainText('Doom Shell')
  await expect(win.locator('[data-craft-slots]')).toContainText('Prefixes 2/3 · Suffixes 1/3')
  await roomy(overlay, win)

  await win.locator('[data-craft-action="exalt"]').click()
  await expect(win.locator('[data-craft-picked]')).toContainText('Exalted Orb')
  // Prefixes: what's on it, what can roll with its chance, what's blocked and why.
  await expect(win.locator('[data-craft-group="on"] [data-craft-row]').first()).toBeVisible()
  await expect(win.locator('[data-craft-group="can"] [data-craft-row]').first()).toContainText('%')
  // A line opens to its tiers, each with its own chance.
  await win.locator('[data-craft-group="can"] [data-craft-row]').first().click()
  await expect(win.locator('[data-craft-tiers]').first()).toContainText('T1')
  await win.locator('[data-craft-tabs]').getByText('Suffixes').click()
  await expect(win.locator('[data-craft-group="special"]')).toContainText('Only from Essence of')
  await overlay.snap('craft-poe1-lists')

  // Press it: one more mod on the card, a step in the strip; undo takes it back.
  const mods = win.locator('[data-craft-card] [data-craft-mod]')
  await expect(mods).toHaveCount(3)
  await win.locator('[data-craft-use]').click()
  await expect(win.locator('[data-craft-step]')).toHaveCount(2)
  await expect(win.locator('[data-craft-last]')).toContainText('Added ')
  await expect(mods).toHaveCount(4)
  await overlay.snap('craft-poe1-exalted')
  await win.locator('[data-craft-undo]').click()
  await expect(mods).toHaveCount(3)
  await win.locator('[data-craft-redo]').click()
  await expect(mods).toHaveCount(4)

  // An essence: its guaranteed mod.
  await win.locator('[data-craft-essences]').click()
  await win.locator('[data-craft-essence="Screaming Essence of Greed"]').click()
  await expect(win.locator('[data-craft-forced]')).toContainText('maximum Life')
})

test('Craft, PoE 1: a weapon shows its damage and DPS', async ({ overlay }) => {
  const win = await open(overlay, 'items/rare-sword-local-phys.txt')
  await expect(win.locator('[data-craft-weapon]')).toContainText('Physical Damage: 200-400')
  await expect(win.locator('[data-craft-card]')).toContainText('DPS')
})

test('Craft, PoE 2: a rare ring, Greater Exalted Orb, an omen, and a bone revealed at the Well of Souls', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/RareRingResLife.txt', 'poe2')
  await expect(win.locator('[data-craft-card]')).toContainText('Glyph Turn')
  await roomy(overlay, win)
  // A rare: no Regal Orb or Augmentation on the rail.
  await expect(win.locator('[data-craft-action="regal"]')).toHaveCount(0)
  await expect(win.locator('[data-craft-action="aug"]')).toHaveCount(0)

  await win.locator('[data-craft-action="exalt"]').click()
  await win.locator('[data-craft-grade="exalt:greater"]').click()
  await expect(win.locator('[data-craft-picked]')).toContainText('Greater Exalted Orb')
  await expect(win.locator('[data-craft-picked]')).toContainText('level 35 or more')
  // Dextral Exaltation: suffixes only, and the ring has no room for one.
  await win.locator('[data-craft-omen="Omen of Dextral Exaltation"]').click()
  await expect(win.locator('[data-craft-why]')).toContainText('No free suffix slot')
  await win.locator('[data-craft-omen="Omen of Dextral Exaltation"]').click()
  await overlay.snap('craft-poe2-greater-exalt')

  // A bone: an unrevealed prefix, then the Well shows three from the real pool.
  await win.locator('[data-craft-action="bone"]').click()
  await win.locator('[data-craft-omen="Omen of the Blackblooded"]').click()
  await expect(win.locator('[data-craft-bones="prefix"] [data-craft-bone]').first()).toBeVisible()
  await win.locator('[data-craft-use]').click()
  await expect(win.locator('[data-craft-card]')).toContainText('Unrevealed Desecrated Prefix (Kurgal)')
  await win.locator('[data-craft-reveal]').click()
  const opts = win.locator('[data-craft-reveal-opt]')
  await expect(opts.first()).toContainText('Kurgal')
  await overlay.snap('craft-poe2-well')
  await opts.first().click()
  await expect(win.locator('[data-craft-step]')).toHaveCount(3)
  await expect(win.locator('[data-craft-card]')).not.toContainText('Unrevealed')
  await expect(win.locator('[data-craft-last]')).toContainText('Revealed ')
})

test('Craft, PoE 2: a dagger takes a rune, shown on the card with its DPS change', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/FracturedCraftedDagger.txt', 'poe2')
  await expect(win.locator('[data-craft-weapon]')).toContainText('Physical Damage')
  await win.locator('[data-craft-tabs]').getByText('Runes').click()
  const rune = win.locator('[data-craft-rune]', { hasText: 'Perfect Iron Rune' })
  await rune.hover()
  await expect(win.locator('[data-craft-preview]').first()).toContainText('Physical Damage')
  await expect(win.locator('[data-craft-dps-preview]')).toBeVisible()
  await overlay.snap('craft-poe2-rune-hover')
  await rune.locator('[data-craft-socket]').click()
  await expect(win.locator('[data-craft-last]')).toContainText('Socketed Perfect Iron Rune')

  // Corruption: what a Vaal Orb can do, the dagger's own enchantments listed.
  await win.locator('[data-craft-tabs]').getByText('Corruption').click()
  await expect(win.locator('[data-craft-corrupt]').first()).toContainText('No change')
  await expect(win.locator('[data-craft-corrupt]', { hasText: 'corrupted enchantment' })).toBeVisible()
})

test('Craft, PoE 2: a waystone has no mod list, and says so', async ({ overlay }) => {
  await overlay.boot({ game: 'poe2' })
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem('poe2/RareMap.txt', 'Alt + V')
  const win = overlay.widget('woke-craft')
  await expect(win).toContainText('No mod list for Waystones yet.', SLOW)
  await expect(win.locator('[data-craft-card]')).toHaveCount(0)
})

test('Craft, PoE 1: a rare map has no mod list, and says so', async ({ overlay }) => {
  await overlay.boot()
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem('items/map-rare-t16.txt', 'Alt + V')
  const win = overlay.widget('woke-craft')
  await expect(win).toContainText('No mod list for Maps yet.', SLOW)
  await expect(win.locator('[data-craft-card]')).toHaveCount(0)
})
