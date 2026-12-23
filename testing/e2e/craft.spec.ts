// Craft (Alt + C): the hovered item as a game tooltip, every mod its kind of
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
  const text = (await win.locator('[data-craft-row] > [class*="rowText"]').first().boundingBox())!
  expect(text.width).toBeGreaterThan(180)
}

async function open (overlay: Overlay, fixture: string, game?: 'poe2') {
  await overlay.boot(game ? { game } : {})
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem(fixture, 'Alt + C')
  const win = overlay.widget('woke-craft')
  await expect(win.locator('[data-craft]')).toBeVisible(SLOW)
  return win
}

test('Craft, PoE 1: a rare body armour, the full lists, an Exalted Orb pressed and undone', async ({ overlay }) => {
  const win = await open(overlay, 'items/rare-body-armour-tiers.txt')
  await expect(win.locator('[data-craft-card]')).toContainText('Doom Shell')
  await expect(win.locator('[data-craft-slots]')).toHaveAttribute('data-craft-slots-text', 'Prefixes 2/3 · Suffixes 1/3')
  await roomy(overlay, win)
  // PoE 1 has no bones and no Well of Souls.
  await expect(win.locator('[data-craft-well]')).toHaveCount(0)
  await expect(win.locator('[data-craft-bones]')).toHaveCount(0)

  await win.locator('[data-craft-action="exalt"]').click()
  await expect(win.locator('[data-craft-picked]')).toContainText('Exalted Orb')
  // Held, what it can't touch fades and keeps its place (Guy, 24 Dec): an Exalted
  // Orb only adds, so the item's own mods and the essence-only lines fade.
  await expect(win.locator('[data-craft-row="can"]').first()).toContainText('%')
  await expect(win.locator('[data-craft-faded] > [data-craft-row="can"]')).toHaveCount(0)
  for (const state of ['on', 'special']) {
    await expect(win.locator(`[data-craft-faded] > [data-craft-row="${state}"]`).first()).toBeAttached()
    await expect(win.locator(`[data-craft-key]:not([data-craft-faded]) > [data-craft-row="${state}"]`)).toHaveCount(0)
  }
  await expect(win.locator('[data-craft-implicits]')).toBeVisible()
  await overlay.snap('craft-poe1-held-focus')
  // Prefixes: what's on it, what can roll with its chance, what's blocked and why.
  await expect(win.locator('[data-craft-row="on"]').first()).toBeVisible()
  // One list per side (Guy, 16 Dec): no group headings, a lock where a mod can't roll now.
  await expect(win.locator('[data-craft-group="on"], [data-craft-group="can"], [data-craft-group="blocked"]')).toHaveCount(0)
  // A group tab lights the mods its mod excludes in red.
  const tab = win.locator('[data-craft-group-tab]').first()
  await tab.hover()
  await expect(win.locator('[data-craft-clash]').first()).toBeVisible()
  await overlay.page.mouse.move(0, 0)
  await expect(win.locator('[data-craft-clash]')).toHaveCount(0)
  // A line opens to its tiers, each with its own chance.
  await win.locator('[data-craft-row="can"]').filter({ has: overlay.page.locator('.w-fold-caret') }).first().click()
  await expect(win.locator('[data-craft-tiers]').first()).toContainText('T1')
  // The Exalted Orb lights the lines it can roll.
  await expect(win.locator('[data-craft-side="prefix"] [data-craft-list]')).toHaveClass(/lit/)
  // Prefixes and suffixes side by side, each with its own groups.
  await expect(win.locator('[data-craft-side="prefix"]')).toBeVisible()
  await expect(win.locator('[data-craft-side="suffix"] [data-craft-row="special"] [data-craft-row-essence]').first()).toBeVisible()
  // Search narrows both columns to the mods with every word.
  await win.locator('[data-craft-mod-search]').fill('cold resistance')
  await expect(win.locator('[data-craft-row]').first()).toContainText('Cold')
  for (const t of await win.locator('[data-craft-row] [class*="rowText"]').allTextContents()) expect(t.toLowerCase()).toContain('cold')
  await win.locator('[data-craft-mod-search]').fill('')
  // Every section folds from its header, and opens again.
  const special = win.locator('[data-craft-side="suffix"]')
  await special.locator('[data-craft-fold]').first().click()
  await expect(special.locator('[data-craft-row]').first()).toBeHidden()
  await special.locator('[data-craft-fold]').first().click()
  await expect(special.locator('[data-craft-row]').first()).toBeVisible()
  const [pre, suf] = [(await win.locator('[data-craft-side="prefix"]').boundingBox())!, (await win.locator('[data-craft-side="suffix"]').boundingBox())!]
  expect(Math.abs(pre.y - suf.y)).toBeLessThan(4)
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
  // Ctrl+Z and the mouse's Back button undo too; Ctrl+Y and Forward redo.
  await overlay.page.keyboard.press('Control+z')
  await expect(mods).toHaveCount(3)
  await overlay.page.keyboard.press('Control+y')
  await expect(mods).toHaveCount(4)
  await overlay.page.evaluate(() => document.body.dispatchEvent(new MouseEvent('mouseup', { button: 3, bubbles: true })))
  await expect(mods).toHaveCount(3)
  await overlay.page.evaluate(() => document.body.dispatchEvent(new MouseEvent('mouseup', { button: 4, bubbles: true })))
  await expect(mods).toHaveCount(4)

  // An essence: its guaranteed mod.
  // The essences sit in a grid under the card, each row with its side (Guy, 17 Dec).
  await win.locator('[data-craft-mod-search]').fill('screaming greed')
  await expect(win.locator('[data-craft-essence-for="prefix"] [data-craft-essence]')).toHaveCount(1)
  await win.locator('[data-craft-essence="Screaming Essence of Greed"]').click()
  await expect(win.locator('[data-craft-forced]')).toContainText('maximum Life')
})

test('Craft, PoE 1: carry an orb to the item, open a mod from the card, change one, and what a Divine does', async ({ overlay }) => {
  const win = await open(overlay, 'items/rare-body-armour-tiers.txt')
  await expect(win.locator('[data-craft-art] img')).toBeVisible()
  // The base's own Energy Shield first, then the total (Guy, 17 Dec).
  await expect(win.locator('[data-craft-defence]')).toContainText(/Energy Shield: \d+ → 1050/)
  expect(Number(await win.locator('[data-craft-defence] [data-craft-base]').textContent())).toBeLessThan(1050)

  // Pick an orb up and slam it on the item.
  await win.locator('[data-craft-action="exalt"]').click()
  await expect(overlay.page.locator('[data-craft-held]')).toBeVisible()
  await win.locator('[data-craft-drop]').click()
  await expect(win.locator('[data-craft-step]')).toHaveCount(2)
  // Right-click puts it down.
  await win.locator('[data-craft-tabs]').click({ button: 'right' })
  await expect(overlay.page.locator('[data-craft-held]')).toHaveCount(0)

  // A mod on the card: click opens its line and tiers; right-click changes it.
  await win.locator('[data-craft-card] [data-craft-mod="prefix"]').first().click()
  await expect(win.locator('[data-craft-key]:has([data-craft-row="on"]) [data-craft-tiers]').first()).toBeVisible()
  const mods = win.locator('[data-craft-card] [data-craft-mod]')
  const before = await mods.count()
  // A suffix: the Energy Shield prefix stays for the Divine view below.
  await win.locator('[data-craft-card] [data-craft-mod="suffix"]').last().click({ button: 'right' })
  await expect(overlay.page.locator('[data-craft-menu]')).toBeVisible()
  await overlay.snap('craft-poe1-mod-menu')
  await overlay.page.locator('[data-craft-menu-remove]').click()
  await expect(mods).toHaveCount(before - 1)
  await expect(win.locator('[data-craft-last]')).toContainText('Removed ')

  // The Divine Orb opens the rolls: each number in its range, and the totals.
  await win.locator('[data-craft-action="divine"]').click()
  await expect(win.locator('[data-craft-divine]')).toContainText('Energy Shield')
  await expect(win.locator('[data-craft-roll]').first()).toBeVisible()
  await overlay.snap('craft-poe1-divine')

  // Closing the window takes the held currency with it: nothing left on the mouse.
  await expect(overlay.page.locator('[data-craft-held]')).toBeVisible()
  await win.locator('button[title="Hide"]').first().click()
  // The check runs a few times a second while the mouse moves.
  await overlay.page.mouse.move(300, 300)
  await overlay.page.waitForTimeout(300)
  await overlay.page.mouse.move(310, 310)
  await expect(overlay.page.locator('[data-craft-held]')).toHaveCount(0)
})

test('Craft, PoE 1: a weapon shows its damage and DPS', async ({ overlay }) => {
  const win = await open(overlay, 'items/rare-sword-local-phys.txt')
  // The base's own numbers first, then the totals; crit, unchanged, shows once.
  await expect(win.locator('[data-craft-weapon]')).toContainText('Physical Damage: 44-88 → 200-400')
  await expect(win.locator('[data-craft-weapon]')).toContainText('Attacks per Second: 1.50 → 1.89')
  await expect(win.locator('[data-craft-weapon]')).toContainText(/Critical Strike Chance: 5\.00%(?! →)/)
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
  await expect(win.locator('[data-craft-picked]')).toContainText('lvl 35+')
  // Dextral Exaltation: suffixes only, and the ring has no room for one.
  const dextral = win.locator('[data-craft-omen="Omen of Dextral Exaltation"]')
  const others = win.locator('[data-craft-omen]:not([data-craft-omen="Omen of Dextral Exaltation"])')
  await expect(dextral).toHaveCSS('opacity', '0.6')
  await dextral.click()
  // Picked, it's lit with the pointer off it; the others stay dim.
  await overlay.page.mouse.move(5, 5)
  await expect(dextral).toHaveCSS('opacity', '1')
  await expect(others.first()).toHaveCSS('opacity', '0.6')
  // A full side shows as red pips; the reason is the row's tooltip.
  await expect(win.locator('[data-craft-why]')).toHaveAttribute('title', /No free suffix slot/)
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
  // One reroll as the game's Abyssal Echoes, then as many more as you like.
  await win.locator('[data-craft-echo]').click()
  await win.locator('[data-craft-reroll]').click()
  await win.locator('[data-craft-reroll]').click()
  await expect(win.locator('[data-craft-reroll]')).toContainText('(3)')
  // Kurgal has only two prefixes for a ring, so two show.
  await expect(opts.first()).toBeVisible()
  await expect(opts.first()).toContainText('Kurgal')
  await overlay.snap('craft-poe2-well')
  await opts.first().click()
  await expect(win.locator('[data-craft-step]')).toHaveCount(3)
  await expect(win.locator('[data-craft-card]')).not.toContainText('Unrevealed')
  await expect(win.locator('[data-craft-last]')).toContainText('Revealed ')
})

test('Craft, PoE 2: with no lord omen, the Well also offers the item\'s own mods, listed with their chance', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/RareRingResLife.txt', 'poe2')
  await win.locator('[data-craft-action="bone"]').click()
  await win.locator('[data-craft-use]').click()
  await expect(win.locator('[data-craft-card]')).toContainText('Unrevealed Desecrated')
  // The Desecrated list of that side: the lords' mods, then the item's own (Normal), each with the same chance.
  const normal = win.locator('[data-craft-bone]', { hasText: 'Normal' })
  await expect(normal.first()).toBeVisible()
  await expect(normal.first()).toContainText('%')
  await win.locator('[data-craft-reveal]').click()
  const opts = win.locator('[data-craft-reveal-opt]')
  await expect(opts).toHaveCount(3)
  // Reroll until a normal mod shows (most of the pool is normal mods, so this is quick).
  await win.locator('[data-craft-echo]').click()
  for (let k = 0; k < 30 && !(await opts.filter({ hasText: 'Normal' }).count()); k++) await win.locator('[data-craft-reroll]').click()
  await expect(opts.filter({ hasText: 'Normal' }).first()).toBeVisible()
  await overlay.snap('craft-poe2-well-normal')
  await opts.filter({ hasText: 'Normal' }).first().click()
  await expect(win.locator('[data-craft-card]')).not.toContainText('Unrevealed')
  await expect(win.locator('[data-craft-last]')).toContainText('Revealed ')
})

test('Craft, PoE 2: a dagger takes a rune, shown on the card with its DPS change', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/FracturedCraftedDagger.txt', 'poe2')
  await expect(win.locator('[data-craft-weapon]')).toContainText('Physical Damage')
  // Runes sit under Socketed, below the two boxes, folded at first.
  await win.locator('[data-craft-socketed] [data-craft-fold]').first().click()
  const rune = win.locator('[data-craft-rune]', { hasText: 'Perfect Iron Rune' })
  await rune.hover()
  await expect(win.locator('[data-craft-preview]').first()).toContainText('Physical Damage')
  await expect(win.locator('[data-craft-dps-preview]')).toBeVisible()
  await overlay.snap('craft-poe2-rune-hover')
  await rune.locator('[data-craft-socket]').click()
  await expect(win.locator('[data-craft-last]')).toContainText('Socketed Perfect Iron Rune')

  // The Divine Orb: the dagger's DPS at the worst, typical and best rolls.
  await win.locator('[data-craft-action="divine"]').click()
  await expect(win.locator('[data-craft-divine]')).toContainText('Total DPS')
  await overlay.snap('craft-poe2-divine')
  await overlay.page.keyboard.press('Escape')

  // The Vaal Orb shows its outcomes on the right, the dagger's enchantments beside them.
  await win.locator('[data-craft-action="vaal"]').click()
  await expect(win.locator('[data-craft-corrupt]').first()).toContainText('No change')
  await expect(win.locator('[data-craft-vaal-list]')).toBeVisible()
  // Each enchantment has the list's whole width, not a column a few letters wide.
  const lines = await win.locator('[data-craft-vaal-list]').evaluate(el => [...el.querySelectorAll('[data-craft-enchant]')].map(c => {
    const words = document.createRange()
    words.selectNodeContents(c)
    return { height: words.getBoundingClientRect().height, font: parseFloat(getComputedStyle(c).fontSize) }
  }))
  expect(lines.length).toBeGreaterThan(5)
  for (const l of lines) expect(l.height).toBeLessThan(l.font * 4)
  await overlay.snap('craft-poe2-vaal')
  await expect(win.locator('[data-craft-corrupt]', { hasText: 'corrupted enchantment' })).toBeVisible()
})

test('Craft, PoE 2: a unique opens, a Divine and a Vaal Orb work on it, then an Architect\'s Orb', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/UniqueItem.txt', 'poe2')
  const card = win.locator('[data-craft-card]')
  await expect(card).toContainText('The Eternal Spark')
  await expect(card).toContainText('Crystal Focus')
  await expect(win.locator('[data-craft-art] img')).toBeVisible()
  await expect(card.locator('[data-craft-mod]')).toHaveCount(5)
  await expect(card).toContainText('increased Energy Shield')
  // Only what takes a unique is on the rail; no Architect's Orb before corruption.
  await expect(win.locator('[data-craft-action="divine"]')).toBeVisible()
  await expect(win.locator('[data-craft-action="exalt"]')).toHaveCount(0)
  await expect(win.locator('[data-craft-action="architect"]')).toHaveCount(0)

  // The Divine Orb: each ranged number on the unique, and the totals it moves.
  await win.locator('[data-craft-action="divine"]').click()
  await expect(win.locator('[data-craft-roll]').first()).toBeVisible()
  await expect(win.locator('[data-craft-divine]')).toContainText('Elemental resistance')
  await overlay.page.keyboard.press('Escape')

  // The Vaal Orb on a unique: its values multiplied, not mods rerolled.
  await win.locator('[data-craft-action="vaal"]').click()
  await expect(win.locator('[data-craft-corrupt]', { hasText: '×0.78' })).toBeVisible()
  await expect(win.locator('[data-craft-corrupt]', { hasText: 'rerolled' })).toHaveCount(0)
  await overlay.snap('craft-poe2-unique-vaal')
  // Clicking a modifier on the card while holding the orb uses it.
  await card.locator('[data-craft-mod]').first().click()
  await expect(card).toContainText('Corrupted')
  // Corrupted: the Architect's Orb, with its two outcomes listed.
  await win.locator('[data-craft-action="architect"]').click()
  await expect(win.locator('[data-craft-corrupt]', { hasText: 'second corruption enchantment' })).toBeVisible()
  await expect(win.locator('[data-craft-corrupt]', { hasText: 'destroyed' })).toBeVisible()
  await overlay.snap('craft-poe2-unique-architect')
  // Pressed until it survives: the card then says Twice Corrupted.
  for (let i = 0; i < 12 && !(await card.textContent())?.includes('Twice Corrupted'); i++) {
    await win.locator('[data-craft-use]').click()
    if (await card.locator('[data-craft-destroyed]').count()) await overlay.page.keyboard.press('Control+z')
  }
  await expect(card.locator('[data-craft-corrupted]')).toHaveText('Twice Corrupted')
})

test('Craft, PoE 2: a corrupted unique takes a Vaal Cultivation Orb; one that is no Vaal unique is replaced', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/UniqueItem.txt', 'poe2')
  const card = win.locator('[data-craft-card]')
  await expect(win.locator('[data-craft-action="cultivate"]')).toHaveCount(0)
  await win.locator('[data-craft-action="vaal"]').click()
  await win.locator('[data-craft-use]').click()
  await expect(card).toContainText('Corrupted')
  await win.locator('[data-craft-action="cultivate"]').click()
  await expect(win.locator('[data-craft-corrupt]', { hasText: 'Not a Vaal unique' })).toBeVisible()
  await win.locator('[data-craft-use]').click()
  await expect(card.locator('[data-craft-destroyed]')).toHaveText('Replaced')
  // The Orbs of Sacrifice take rares only: none on a unique.
  await expect(win.locator('[data-craft-action^="sacrifice-"]')).toHaveCount(0)
})

test('Craft, PoE 2: a waystone has no mod list, and says so', async ({ overlay }) => {
  await overlay.boot({ game: 'poe2' })
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem('poe2/RareMap.txt', 'Alt + C')
  const win = overlay.widget('woke-craft')
  await expect(win).toContainText('No mod list for Waystones yet.', SLOW)
  await expect(win.locator('[data-craft-card]')).toHaveCount(0)
})

test('Craft, PoE 1: a rare map has no mod list, and says so', async ({ overlay }) => {
  await overlay.boot()
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem('items/map-rare-t16.txt', 'Alt + C')
  const win = overlay.widget('woke-craft')
  await expect(win).toContainText('No mod list for Maps yet.', SLOW)
  await expect(win.locator('[data-craft-card]')).toHaveCount(0)
})

test('Craft, PoE 2: a Forgemark on a clicked mod, and the Reforging Bench fractures what it becomes', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/RareRingResLife.txt', 'poe2')
  const card = win.locator('[data-craft-card]')
  // A ring: the golds and the jewellery Bloodvials; no iron or hide.
  await expect(win.locator('[data-craft-action="forge-iron"]')).toHaveCount(0)
  await expect(win.locator('[data-craft-action="blood-rithva"]')).toHaveCount(1)
  await win.locator('[data-craft-action="forge-gold"]').click()
  await expect(win.locator('[data-craft-use-hint]')).toHaveText('Click a modifier on the item')
  await card.locator('[data-craft-mod="prefix"]').first().click()
  await expect(card.locator('[data-craft-marked="forge"]')).toHaveText(/Forgemark/)
  await expect(win.locator('[data-craft-bench]')).toContainText('1 mark')
  await win.locator('[data-craft-reforge]').click()
  await expect(card.locator('[data-craft-marked]')).toHaveCount(0)
  await expect(card.locator('[data-craft-fractured]')).toHaveCount(1)
  await expect(card).toContainText('Fractured Item')
  // A fractured item takes no more marks.
  await expect(win.locator('[data-craft-why]')).toContainText('fractured')
})

test('Craft, PoE 2: a held Forgemark lists what it can become, with chances, and the mods it can go on', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/RareRingResLife.txt', 'poe2')
  await win.locator('[data-craft-action="forge-gold"]').click()
  for (const side of ['prefix', 'suffix']) {
    const list = win.locator(`[data-craft-group="${side}"]`)
    await expect(list.locator('[data-craft-row="can"]').first()).toBeVisible(SLOW)
    await expect(list.locator('[data-craft-faded] > [data-craft-row="can"]')).toHaveCount(0)
    await expect(list.locator('[data-craft-faded] > [data-craft-row="on"]')).toHaveCount(0)
    await expect(list.locator('[data-craft-faded] > [data-craft-row="special"], [data-craft-faded] > [data-craft-row="blocked"]').first()).toBeAttached()
    await expect(win.locator(`[data-craft-side="${side}"] [data-craft-list-note]`)).toContainText('chance per')
  }
})

test('Craft, PoE 2: an essence picked from the list goes on the mouse; a click on the item uses it', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/RareRingResLife.txt', 'poe2')
  await win.locator('[data-craft-essence-for="prefix"] [data-craft-essence^="Perfect "]:not([data-craft-essence-dim])').first().click()
  await expect(win.locator('[data-craft-drop][class*="armed"]')).toHaveCount(1)
  await win.locator('[data-craft-drop]').click()
  await expect(win.locator('[data-craft-step]')).toHaveCount(2)
  await expect(win.locator('[data-craft-last]')).toContainText(/added /)
})

test('Craft, PoE 1: an essence picked from the list goes on the mouse; a click on the item uses it', async ({ overlay }) => {
  const win = await open(overlay, 'items/rare-body-armour-tiers.txt')
  await win.locator('[data-craft-mod-search]').fill('screaming greed')
  await win.locator('[data-craft-essence="Screaming Essence of Greed"]').click()
  await expect(win.locator('[data-craft-drop][class*="armed"]')).toHaveCount(1)
  await win.locator('[data-craft-drop]').click()
  await expect(win.locator('[data-craft-step]')).toHaveCount(2)
  await expect(win.locator('[data-craft-last]')).toContainText('Reforged with')
})

test('Craft, PoE 1: no Forgemarks', async ({ overlay }) => {
  const win = await open(overlay, 'items/rare-body-armour-tiers.txt')
  await expect(win.locator('[data-craft-card]')).toContainText('Doom Shell')
  await expect(win.locator('[data-craft-action^="forge-"], [data-craft-action^="blood-"]')).toHaveCount(0)
})

test('Craft, PoE 2: clicking an essence-only mod on a rare picks the essence that adds it', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/RareRingResLife.txt', 'poe2')
  const row = win.locator('[data-craft-row="special"]').first()
  await expect(row).toBeVisible(SLOW)
  // Its suffixes are full: no lock, the rows fade and keep their odds, the reason on hover (Guy, 19 Dec).
  await expect(win.locator('[data-craft-side="suffix"] [data-craft-row="blocked"] [data-craft-full-odds]').first()).toHaveAttribute('title', /Suffixes full/)
  await expect(win.locator('[data-craft-side="suffix"] [data-craft-lock-kind="full"]')).toHaveCount(0)
  await row.click()
  // The essence grid under the card lights up.
  await expect(win.locator('[data-craft-essence-grid][class*="lit"] [data-craft-essence]').first()).toBeVisible()
  await expect(win.locator('[data-craft-picked]')).toContainText(/Perfect Essence|Essence of the Abyss|Essence of (Delirium|Horror|Hysteria|Insanity)/)
})

test('Craft, PoE 2: the essence grid under the card: a row per type, its ranks in columns', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/RareRingResLife.txt', 'poe2')
  const grid = win.locator('[data-craft-essence-grid]')
  const rows = grid.locator('[data-craft-essence-group]')
  await expect(rows.first()).toBeVisible(SLOW)
  // More essences than rows: the ranks sit side by side.
  expect(await grid.locator('[data-craft-essence]').count()).toBeGreaterThan(await rows.count())
  // A rare takes the Perfect rank; the lower ones are dim.
  await expect(grid.locator('[data-craft-essence^="Perfect "]:not([data-craft-essence-dim])').first()).toBeVisible()
  await expect(grid.locator('[data-craft-essence^="Lesser "][data-craft-essence-dim]').first()).toBeVisible()
  // The rail's Essence button folds it.
  await win.locator('[data-craft-essences]').click()
  await expect(rows).toHaveCount(0)
  await win.locator('[data-craft-essences]').click()
  await expect(rows.first()).toBeVisible()
})

test('Craft, PoE 2: a new item drops the Architect\'s Orb kept from a corrupted one; a Vaal Orb then shows its own outcomes', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/UniqueItem.txt', 'poe2')
  const card = win.locator('[data-craft-card]')
  await win.locator('[data-craft-action="vaal"]').click()
  await card.locator('[data-craft-mod]').first().click()
  await expect(card).toContainText('Corrupted')
  await win.locator('[data-craft-action="architect"]').click()
  await expect(win.locator('[data-craft-corrupt]', { hasText: 'second corruption enchantment' })).toBeVisible()
  await overlay.page.keyboard.press('Escape')
  // Guy, 16 Dec: a new item opened on the Architect's outcomes until a Vaal Orb was pressed.
  // Back in game, as closing the window would leave it.
  overlay.app.focusGame(true)
  await overlay.copyItem('poe2/RareRingResLife.txt', 'Alt + C')
  await expect(card).toContainText('Glyph Turn', SLOW)
  await expect(win.locator('[data-craft-picked]')).toHaveCount(0)
  await expect(win.locator('[data-craft-outcomes]')).toHaveCount(0)
  await win.locator('[data-craft-action="vaal"]').click()
  await expect(win.locator('[data-craft-corrupt]').first()).toBeVisible()
  await expect(win.locator('[data-craft-corrupt]', { hasText: 'second corruption enchantment' })).toHaveCount(0)
  await expect(win.locator('[data-craft-corrupt]', { hasText: 'destroyed' })).toHaveCount(0)
})

test('Craft, PoE 1: a new item drops a currency it doesn\'t take', async ({ overlay }) => {
  const win = await open(overlay, 'items/rare-body-armour-tiers.txt')
  await win.locator('[data-craft-action="exalt"]').click()
  await expect(win.locator('[data-craft-picked]')).toContainText('Exalted Orb')
  await overlay.page.keyboard.press('Escape')
  // Back in game, as closing the window would leave it.
  overlay.app.focusGame(true)
  await overlay.copyItem('items/magic-ring.txt', 'Alt + C')
  await expect(win.locator('[data-craft-card]')).toContainText('Ring', SLOW)
  await expect(win.locator('[data-craft-action="exalt"]')).toHaveCount(0)
  await expect(win.locator('[data-craft-picked]')).toHaveCount(0)
})

// Guy, 16 Dec: one stacked list, each source of mods folds, the held currency
// lights what it touches, a click adds a line while the item has room.
test('Craft, PoE 1: Implicits on top, a Vaal Orb lights them, a tier click adds the mod', async ({ overlay }) => {
  const win = await open(overlay, 'items/rare-body-armour-tiers.txt')
  await expect(win.locator('[data-craft-implicits]')).toBeVisible()
  await win.locator('[data-craft-action="vaal"]').click()
  await expect(win.locator('[data-craft-implicits]')).toHaveClass(/lit/)
  await expect(win.locator('[data-craft-outcomes] [data-craft-corrupt]').first()).toBeVisible()
  // Let go: the mods again.
  await win.locator('[data-craft-tabs]').click({ button: 'right' })
  const row = win.locator('[data-craft-side="suffix"] [data-craft-row="can"]').filter({ has: overlay.page.locator('.w-fold-caret') }).first()
  await row.click()
  const tier = win.locator('[data-craft-side="suffix"] [data-craft-tier][class*="addTier"]').first()
  await tier.click()
  await expect(win.locator('[data-craft-step]')).toHaveCount(2)
  await expect(win.locator('[data-craft-last]')).toContainText('Added ')
  await expect(win.locator('[data-craft-slots]')).toHaveAttribute('data-craft-slots-text', /Suffixes 2\/3/)
})

test('Craft, PoE 2: a body armour\'s Soul modifiers, each naming Medved\'s Tending; Bloodforged and Desecrated fold under Suffixes', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/ArmourHighValueRareItem.txt', 'poe2')
  const soul = win.locator('[data-craft-side="prefix"] [data-craft-pool="Soul"]')
  await expect(soul).toBeVisible(SLOW)
  await soul.locator('[data-craft-fold]').click()
  await expect(soul.locator('[data-craft-pool-row]').first()).toBeVisible()
  await expect(soul.locator('[data-craft-pool-rune]').first()).toContainText("Medved's Tending")
  await expect(soul).toContainText('increased maximum Life')
  // Hovering the rune under Socketed lights its pool.
  await win.locator('[data-craft-socketed] [data-craft-fold]').first().click()
  await win.locator('[data-craft-rune]', { hasText: "Medved's Tending" }).hover()
  await expect(soul).toHaveClass(/lit/)
  await expect(win.locator('[data-craft-side="suffix"] [data-craft-bones="suffix"]')).toBeVisible()
  await overlay.snap('craft-poe2-soul')
  // A Chaos Orb held: the item's mods (one goes) and what can roll, on both sides; Soul and Desecrated fade, and stay where they are.
  await win.locator('[data-craft-action="chaos"]').click()
  for (const side of ['prefix', 'suffix']) {
    for (const state of ['on', 'can']) await expect(win.locator(`[data-craft-side="${side}"] [data-craft-key]:not([data-craft-faded]) > [data-craft-row="${state}"]`).first()).toBeAttached()
  }
  await expect(soul).toHaveClass(/fade/)
  await expect(win.locator('[data-craft-bones="suffix"]')).toHaveClass(/fade/)
  await expect(win.locator('[data-craft-implicits]')).toBeVisible()
  await expect(win.locator('[data-craft-socketed]')).toBeVisible()
  await overlay.snap('craft-poe2-held-focus')
  // A Vaal Orb: its outcomes beside the corruption enchantments.
  await win.locator('[data-craft-action="vaal"]').click()
  await expect(win.locator('[data-craft-outcomes]')).toContainText('No change')
  await overlay.snap('craft-poe2-vaal-implicits')
})

// The card as the game draws an item (Guy, 17 Dec): the rarity's header bar
// with name and base and a small art beside them, sections between separators.
for (const [game, fixture, dir] of [['poe1', 'items/rare-body-armour-tiers.txt', '/images/item-frame/'], ['poe2', 'poe2/RareRingResLife.txt', '/images/item-frame/poe2/']] as const) {
  test(`Craft, ${game === 'poe2' ? 'PoE 2' : 'PoE 1'}: the card has the game's header bar with a small art beside the name`, async ({ overlay }) => {
    const win = await open(overlay, fixture, game === 'poe2' ? 'poe2' : undefined)
    const card = win.locator('[data-craft-card]')
    const head = card.locator('[data-craft-head]')
    await expect(head).toHaveAttribute('style', new RegExp(`${dir.replace(/\//g, '\\/')}header-double-rare-left\\.png`))
    await expect(card).toHaveAttribute('style', new RegExp(`separator-rare\\.png`))
    // The art: a small icon on the header bar, left of the name (Guy's pick B).
    const h = (await head.boundingBox())!
    const art = (await head.locator('[data-craft-art] img').boundingBox())!
    expect(art.height).toBeLessThanOrEqual(h.height)
    expect(art.x + art.width).toBeLessThanOrEqual((await head.getByText(game === 'poe2' ? 'Glyph Turn' : 'Doom Shell').boundingBox())!.x)
    // Mod lines centred: a line's middle is the card's.
    const c = (await card.boundingBox())!
    const line = (await card.locator('[data-craft-mod] > span:nth-child(2)').first().boundingBox())!
    expect(Math.abs(line.x + line.width / 2 - (c.x + c.width / 2))).toBeLessThan(4)
    await test.info().attach(`craft-card-${game}.png`, { body: await card.screenshot(), contentType: 'image/png' })
  })
}

test('Craft, PoE 2: a body armour shows its base Energy Shield before the total', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/FracturedFireResBody.txt', 'poe2')
  await expect(win.locator('[data-craft-defence]')).toContainText(/Energy Shield: \d+ → 312/)
  expect(Number(await win.locator('[data-craft-defence] [data-craft-base]').first().textContent())).toBeLessThan(312)
})

// A mod on the item comes off from its row (Guy, 18 Dec): hovering the row
// turns "on item" into "✕ remove" in the same spot; a click takes it off as a
// step, undone like any other. A fractured mod has no remove.
for (const [game, fixture] of [['poe1', 'items/rare-body-armour-tiers.txt'], ['poe2', 'poe2/FracturedFireResBody.txt']] as const) {
  test(`Craft, ${game === 'poe2' ? 'PoE 2' : 'PoE 1'}: hovering a mod on the item offers remove; a click takes it off`, async ({ overlay }) => {
    const win = await open(overlay, fixture, game === 'poe2' ? 'poe2' : undefined)
    const mods = win.locator('[data-craft-card] [data-craft-mod]')
    await expect(mods.first()).toBeVisible()
    const before = await mods.count()
    const row = win.locator('[data-craft-side="prefix"] [data-craft-row="on"]').first()
    const note = row.locator('[data-craft-on-note]')
    const box = (await note.boundingBox())!
    await expect(note.getByText('remove')).toBeHidden()
    await row.hover()
    await expect(note.getByText('remove')).toBeVisible()
    await expect(note.getByText('on item')).toBeHidden()
    // The swap never moves the row.
    expect((await note.boundingBox())!.x + (await note.boundingBox())!.width).toBeCloseTo(box.x + box.width, 0)
    await overlay.snap(`craft-${game}-row-remove-hover`)
    // Open, its tier on the item offers the same, unclipped in its chip.
    const wrap = win.locator('[data-craft-side="prefix"] [data-craft-key]').filter({ has: overlay.page.locator('[data-craft-row="on"] .w-fold-caret') }).first()
    await wrap.locator('[data-craft-row="on"]').click({ position: { x: 4, y: 4 } })
    const chip = wrap.locator('[data-craft-tiers] [data-craft-remove]')
    await chip.hover()
    await expect(chip.getByText('remove')).toBeVisible()
    expect(await chip.evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true)
    await test.info().attach(`craft-${game}-tier-remove-hover.png`, { body: await wrap.screenshot(), contentType: 'image/png' })
    await wrap.locator('[data-craft-row="on"]').click({ position: { x: 4, y: 4 } })
    await row.hover()
    await note.click()
    await expect(mods).toHaveCount(before - 1)
    await expect(win.locator('[data-craft-last]')).toContainText('Removed ')
    await expect(win.locator('[data-craft-step]')).toHaveCount(2)
    if (game === 'poe2') {
      // The fractured Fire Resistance stays: its note has no remove.
      const frac = win.locator('[data-craft-side="suffix"] [data-craft-row="on"]').filter({ hasText: 'Fire Resistance' })
      await expect(frac.locator('[data-craft-on-note]')).toHaveAttribute('title', /Fractured/)
      await expect(frac.locator('[data-craft-remove]')).toHaveCount(0)
    }
  })
}
