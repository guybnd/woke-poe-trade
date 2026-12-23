// PoE 1's loot filter running in PoE 2 (WOKEPOET-952): the same editor on our
// own PoE 2 filter, with PoE 2's pages and prices in exalts, and the same
// Alt+F card, which drags by its title bar and opens where you left it. PoE 1
// keeps its own settings (renderer/test/woke/poe2/loot-filter-port.test.ts).
import fs from 'fs'
import path from 'path'
import { test, expect } from './harness'
import { openEditor } from './loot-filter-kit'
import { ANNUL, DIVINE, poe2League, routePoe2 } from './poe2-world'

const widget = () => ({ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F' })

test('PoE 2 editor: PoE 1\'s Loot tab with PoE 2\'s pages, sections and exalt prices', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [widget()] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await expect(page.locator('[data-loot-class="currency"]')).toHaveAttribute('aria-pressed', 'true', { timeout: 20_000 })
  // PoE 2's pages only, with its Waystones, Charms and Life & mana rows, and
  // the Gear tab for PoE 2's rare scores (parity batch, 2026-12-12).
  await expect(page.locator('[data-loot-class="cards"]')).toHaveCount(0)
  await expect(page.locator('[data-loot-class="flasks"]')).toHaveCount(0)
  await expect(page.locator('[data-loot-class="maps"]')).toContainText('Waystones')
  await expect(page.locator('[data-loot-class="charms"]')).toHaveCount(1)
  await expect(page.locator('[data-loot-class="lifemana"]')).toHaveCount(1)
  await expect(page.getByRole('tab', { name: /^Gear/ })).toHaveCount(1)
  // Review price moves runs in PoE 2 too, priced in exalts.
  await page.getByRole('tab', { name: /^Price updates/ }).click()
  await page.locator('[data-price-review-mode="all"]').click()
  await expect(page.locator('[data-price-review]')).toContainText('Nothing is waiting for you')
  await overlay.snap('poe2 prices tab, review price moves')
  await page.locator('[data-price-review-mode="off"]').click()
  await page.getByRole('tab', { name: /^Loot/ }).click()
  // PoE 2's sections, its own currency in them, prices in exalts.
  const orbs = page.locator('[data-currency-cat="orbs2"]')
  await expect(orbs).toBeVisible()
  await expect(page.locator('[data-currency-cat="orbs"]')).toHaveCount(0)
  await orbs.locator('[aria-expanded]').first().click({ position: { x: 12, y: 10 } })
  const divine = orbs.locator('[data-currency-item="Divine Orb"]')
  await expect(divine).toBeVisible()
  await expect(divine).toContainText(/\d ex/)
  await overlay.snap('poe2 loot tab, currency')
  await page.locator('[data-loot-class="fragments"]').click()
  await expect(page.locator('[data-currency-cat="frag2"]')).toBeVisible()
  await overlay.snap('poe2 loot tab, fragments')
  // Levelling: PoE 1's build template on PoE 2's weapon classes.
  await page.locator('[data-loot-class="levelling"]').click()
  const weapons = page.locator('[data-levelling-weapons]')
  await expect(weapons).toBeVisible()
  await expect(weapons).toContainText('Crossbows')
  await expect(weapons).toContainText('Quarterstaves')
  await expect(weapons).not.toContainText('Claws')
  // Grouped by hands with PoE 2's own art: crossbows and traps under Ranged.
  await expect(weapons.locator('[data-weapon-group="ranged"]')).toContainText('Crossbows')
  await expect(weapons.locator('[data-weapon-group="ranged"]')).toContainText('Traps')
  await expect(weapons.locator('[data-weapon-group="two"]').getByRole('button', { name: 'Quarterstaves' })).toBeVisible()
  await expect(weapons.locator('[data-weapon-group="one"] img.w-game-icon').first()).toBeVisible()
  // Off-hands: PoE 2's four kinds, following the weapons (every type kept: all on).
  const off = page.locator('[data-levelling-offhands]')
  await expect(off).toContainText('Foci')
  await expect(off).toContainText('Bucklers')
  await expect(off.locator('[data-offhand="Foci"]')).toHaveAttribute('aria-pressed', 'true')
  // PoE 1's levelling currency and act timeline aren't PoE 2's.
  await expect(page.locator('[data-levelling-timeline]')).toHaveCount(0)
  // Auto with no PoB build keeps every type; a click takes one off.
  const crossbows = weapons.locator('[aria-pressed]', { hasText: /^\s*Crossbows\s*$/ })
  await expect(crossbows).toHaveAttribute('aria-pressed', 'true')
  await crossbows.click()
  await expect(crossbows).toHaveAttribute('aria-pressed', 'false')
  await overlay.snap('poe2 loot tab, levelling')
  // PoE 2's own pages, laid out as PoE 1's: uncut gems, jewels, relics.
  for (const id of ['gems', 'jewels', 'league']) await expect(page.locator(`[data-loot-class="${id}"]`)).toHaveCount(1)
  await expect(page.locator('[data-loot-class="cards"]')).toHaveCount(0)
  await page.locator('[data-loot-class="gems"]').click()
  await expect(page.locator('[data-currency-cat="gemskill2"]')).toBeVisible()
  await expect(page.locator('[data-currency-cat="gemexc"]')).toHaveCount(0)
  await overlay.snap('poe2 loot tab, uncut gems')
  await page.locator('[data-loot-class="currency"]').click()
  for (const id of ['runes2', 'cores2', 'idols2', 'forge2', 'verisium2', 'exped2']) await expect(page.locator(`[data-currency-cat="${id}"]`)).toHaveCount(1)
  // Crafted only (Guy 2026-12-15, WOKEPOET-1005): Legacy runes are made at
  // Expedition, never dropped. Their own section, folded like the rest, and
  // none left among the other augments.
  const legacy = page.locator('[data-currency-cat="legacy2"]')
  const augs = page.locator('[data-currency-cat="augments2"]')
  await expect(legacy).toContainText('crafted')
  await expect(legacy.locator('[data-currency-item]')).toHaveCount(0)
  await augs.locator('[aria-expanded]').first().click({ position: { x: 12, y: 10 } })
  await expect(augs.locator('[data-currency-item="Ire of Aldur"]')).toBeVisible()
  await expect(augs.locator('[data-currency-item^="Legacy of "]')).toHaveCount(0)
  await augs.locator('[aria-expanded]').first().click({ position: { x: 12, y: 10 } })
  await legacy.locator('[aria-expanded]').first().click({ position: { x: 12, y: 10 } })
  await expect(legacy.locator('[data-currency-item="Legacy of Ashrend"]')).toBeVisible()
  await legacy.scrollIntoViewIfNeeded()
  await overlay.snap('poe2 loot tab, legacy runes apart')
  await legacy.locator('[aria-expanded]').first().click({ position: { x: 12, y: 10 } })
  // Nor do they lie in the Drops preview's pile: a few new piles, none with one.
  const pile = page.locator('[data-currency-pile]')
  for (let i = 0; i < 4; i++) {
    await expect(pile).toContainText(/\w/)
    expect(await pile.innerText()).not.toMatch(/Legacy of /i)
    await page.getByRole('button', { name: 'Drop a new pile' }).click()
  }
  // Uniques on Runeforged and Runemastered bases: their own section too.
  await page.locator('[data-loot-class="uniques"]').click()
  const crafted = page.locator('[data-currency-cat="uniqcraft2"]')
  await expect(crafted).toContainText('crafted')
  await crafted.locator('[aria-expanded]').first().click({ position: { x: 12, y: 10 } })
  await expect(crafted.locator('[data-currency-item^="Rune"]').first()).toBeVisible()
  await expect(page.locator('[data-currency-cat]:not([data-currency-cat="uniqcraft2"]) [data-currency-item^="Runeforged "], [data-currency-cat]:not([data-currency-cat="uniqcraft2"]) [data-currency-item^="Runemastered "]')).toHaveCount(0)
  for (let i = 0; i < 4; i++) {
    await expect(pile).toContainText(/\w/)
    expect(await pile.innerText()).not.toMatch(/Rune(forged|mastered) /i)
    await page.getByRole('button', { name: 'Drop a new pile' }).click()
  }
  await crafted.scrollIntoViewIfNeeded()
  await overlay.snap('poe2 loot tab, runeforged uniques apart')
  await page.locator('[data-loot-class="currency"]').click()
  // Charms: the game's own tooltip on hover (Guy 2026-12-12, "no tooltip
  // why"), Cleansing Charm (game-only, new in 1.0) with its row and art.
  await page.locator('[data-loot-class="charms"]').click()
  const dousing = page.locator('[data-equip-flask="Dousing Charm"] [data-item-tip]').first()
  await expect(page.locator('[data-equip-flask="Cleansing Charm"]')).toBeVisible()
  await dousing.hover()
  const tip = page.getByRole('tooltip').filter({ hasText: 'Charges on use' }).first()
  await expect(tip).toContainText('Consumes 30 of 40 Charges on use')
  await expect(tip).toContainText('Immune to Ignite')
  await expect(tip).toContainText('Used when you become Ignited')
  await overlay.snap('poe2 loot tab, charm tooltip')
  await page.locator('[data-equip-flask="Cleansing Charm"] [data-item-tip]').first().hover()
  await expect(tip).toContainText('Immune to Curses')
  await overlay.snap('poe2 loot tab, cleansing charm tooltip')
  await page.mouse.move(5, 5)
  // Sanctum relics: their own colour on the default palette, not league grey.
  await page.locator('[data-loot-class="league"]').click()
  const relics = page.locator('[data-currency-cat="relics2"]')
  await expect(relics).toBeVisible()
  await relics.locator('[aria-expanded]').first().click({ position: { x: 12, y: 10 } })
  await overlay.snap('poe2 loot tab, relics')
})

test('PoE 2 editor: opening the Loot tab for the first time puts nothing in History', async ({ overlay, fakeApp }) => {
  // Another test's changes on the same fake app are in its saved list.
  fs.rmSync(path.join(fakeApp.opts.userData, 'woke-docs'), { recursive: true, force: true })
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ ...widget(), presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^Loot/ }).click()
  await expect(page.locator('[data-currency-cat="orbs2"]')).toBeVisible({ timeout: 20_000 })
  await page.waitForTimeout(1000)
  await page.getByRole('tab', { name: /^History/ }).click()
  await expect(page.locator('[data-filter-steps]')).toContainText('Nothing to undo')
  await overlay.snap('poe2 history')
})

test('Alt+F card drags by its title bar and opens where you left it, in PoE 2', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [widget()] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  const page = overlay.page
  await overlay.copyItem(DIVINE, 'Alt + F')
  const card = page.locator('[data-altf-card="Divine Orb"]')
  await expect(card).toBeVisible({ timeout: 30_000 })
  const panel = page.locator('[data-w-panel]').filter({ has: card }).first()
  const head = panel.locator('[data-widget-drag]').first()
  const before = (await panel.boundingBox())!
  const grab = (await head.boundingBox())!
  const x = grab.x + 60
  const y = grab.y + grab.height / 2
  await page.mouse.move(x, y)
  await page.mouse.down()
  await page.mouse.move(x + 200, y + 120, { steps: 8 })
  await page.mouse.up()
  await expect.poll(async () => Math.round((await panel.boundingBox())!.x - before.x)).toBeGreaterThan(150)
  const moved = (await panel.boundingBox())!
  await overlay.snap('poe2 alt f card moved')
  // Back in the game, Alt+F on another item: the card opens where you
  // dropped it, not beside the stash or inventory.
  fakeApp.focusGame(true)
  await overlay.copyItem(ANNUL, 'Alt + F')
  const next = page.locator('[data-altf-card="Orb of Annulment"]')
  await expect(next).toBeVisible({ timeout: 30_000 })
  const again = page.locator('[data-w-panel]').filter({ has: next }).first()
  await expect.poll(async () => Math.abs((await again.boundingBox())!.x - moved.x)).toBeLessThan(4)
})

// Guy 2026-12-15: Alt+F on a 1.0 magic waystone ("Puncturing Waystone (Tier
// 2) of Smothering") fell to the catch-all, "can't tell WaystoneTier from the
// copy", and Go to rule did little. 1.0's copy names the tier only in the name.
test('Alt+F on a PoE 2 magic waystone reads its tier and Go to rule opens Waystones', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [widget()] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  const page = overlay.page
  await overlay.copyItem('poe2/WaystoneMagic10.txt', 'Alt + F')
  const goTo = page.getByRole('button', { name: 'Go to rule ›' })
  await expect(goTo).toBeVisible({ timeout: 30_000 })
  const panel = page.locator('[data-w-panel]').filter({ has: goTo }).first()
  await expect(panel).not.toContainText("can't tell")
  await expect(panel).not.toContainText('Unknown')
  await expect(panel).not.toContainText('Woke ›')
  await overlay.snap('poe2 alt f magic waystone')
  await goTo.click()
  await expect(page.locator('[data-loot-class="maps"]')).toHaveAttribute('aria-pressed', 'true', { timeout: 20_000 })
  await overlay.snap('poe2 alt f waystone go to rule')
})
