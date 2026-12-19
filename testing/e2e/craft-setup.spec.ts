// Craft's item setup (Guy, 16 Dec): start from a base with no hovered item,
// then change the item level, rarity and base and go back to white. Both games.
import { test, expect } from './harness'

test.describe.configure({ mode: 'parallel' })
const SLOW = { timeout: 20_000 }
const CRAFT = { wmType: 'woke-craft', wmWants: 'show' as const }

for (const [game, type, sub, base, other, only] of [
  ['poe1', 'Body Armour', ['es'], 'Vaal Regalia', 'Astral Plate', /% increased Energy Shield/],
  ['poe2', 'Body Armour', ['ev', 'es'], 'Anchorite Garb', 'Soldier Cuirass', /Energy Shield/]
] as const) {
  test(`Craft from scratch, ${game}: pick a type, a base and an item level, then set it up`, async ({ overlay }) => {
    await overlay.boot(game === 'poe2' ? { game, widgets: [CRAFT], overlayActive: true } : { widgets: [CRAFT], overlayActive: true })
    // The config has its own (hidden) Craft window too: take the one shown.
    const shown = overlay.page.locator('[id^="widget-"]').filter({ has: overlay.page.locator('[data-craft-scratch]') })
    await expect(shown).toHaveCount(1, SLOW)
    const craft = overlay.page.locator(`#${await shown.getAttribute('id')}`)
    const start = craft.locator('[data-craft-scratch]')
    await expect(start).toBeVisible()
    // Type menu (grouped), then its bases as long rows; defence toggles narrow them.
    await start.locator('[data-craft-type]').click()
    await start.locator(`[data-craft-type-opt="${type}"]`).click()
    const menu = start.locator('[data-craft-base-menu]')
    await expect(menu.locator('[data-craft-base]').first()).toBeVisible()
    for (const d of sub) await menu.locator(`[data-craft-def="${d}"]`).click()
    // Each row shows its level and defences; Level sorts by drop level.
    const row = menu.locator(`[data-craft-base="${base}"]`)
    await expect(row).toContainText(/lvl \d+/)
    await menu.locator('[data-craft-base-sort="level"]').click()
    await overlay.snap(`craft-scratch-bases-${game}`)
    await row.click()
    await expect(menu).toHaveCount(0)
    await start.locator('[data-craft-scratch-ilvl]').fill('75')
    // The white item Start makes, as a card (Guy, 19 Dec, pick A).
    await expect(start.locator('[data-craft-scratch-card]')).toContainText(base)
    await expect(start.locator('[data-craft-scratch-card]')).toContainText('item level 75')
    await overlay.snap(`craft-scratch-${game}`)
    await start.locator('[data-craft-scratch-go]').click()

    const card = craft.locator('[data-craft-card]')
    const mods = card.locator('[data-craft-mod]')
    const steps = craft.locator('[data-craft-steps]')
    await expect(card).toContainText(base, SLOW)
    const setup = craft.locator('[data-craft-setup]')
    await expect(setup.locator('[data-craft-ilvl]')).toHaveValue('75')
    await expect(setup.locator('[data-craft-rarity="normal"]')).toHaveAttribute('aria-pressed', 'true')

    // Item level 86: one undoable step.
    await setup.locator('[data-craft-ilvl-set="86"]').click()
    await expect(setup.locator('[data-craft-ilvl]')).toHaveValue('86')
    await expect(steps).toContainText('ilvl 86')

    // Rare, then add a mod only this kind of base rolls, from its row (in PoE 1 an
    // essence puts flat Energy Shield on any body armour, so % increased it is).
    await setup.locator('[data-craft-rarity="rare"]').click()
    await expect(setup.locator('[data-craft-rarity="rare"]')).toHaveAttribute('aria-pressed', 'true')
    const wrap = craft.locator('[data-craft-side="prefix"] [data-craft-key]:has([data-craft-row="can"])').filter({ hasText: only }).first()
    await expect(wrap, 'an Energy Shield prefix this base rolls').toBeVisible(SLOW)
    await wrap.locator('[data-craft-row]').click()
    const tier = wrap.locator('[data-craft-tier-add]').first()
    if (await tier.count()) await tier.click()
    await expect(mods).toHaveCount(1, SLOW)

    // Another base of the type: it can't roll that mod, so it comes off.
    await setup.locator('[data-craft-base-open]').click()
    await setup.locator(`[data-craft-base-menu] [data-craft-base="${other}"]`).click()
    await expect(card).toContainText(other, SLOW)
    await expect(mods).toHaveCount(0)
    await expect(steps).toContainText('Base')
    await overlay.snap(`craft-setup-base-${game}`)
    // Undo brings the base and its mod back.
    await craft.locator('[data-craft-undo]').click()
    await expect(card).toContainText(base)
    await expect(mods).toHaveCount(1)

    // Back to white.
    await setup.locator('[data-craft-white]').click()
    await expect(mods).toHaveCount(0)
    await expect(setup.locator('[data-craft-rarity="normal"]')).toHaveAttribute('aria-pressed', 'true')
  })
}

test('Craft setup on a hovered PoE 1 rare: Magic drops mods, Back to my item undoes it', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-tiers.txt', 'Alt + C')
  const craft = overlay.widget('woke-craft')
  const card = craft.locator('[data-craft-card]')
  await expect(card).toContainText('Doom Shell', SLOW)
  const before = await card.locator('[data-craft-mod]').count()
  await craft.locator('[data-craft-setup] [data-craft-rarity="magic"]').click()
  await expect(card).not.toContainText('Doom Shell')
  expect(await card.locator('[data-craft-mod]').count()).toBeLessThan(before)
  await craft.locator('[data-craft-reset]').click()
  await expect(card).toContainText('Doom Shell')
  await expect(card.locator('[data-craft-mod]')).toHaveCount(before)
})

for (const [game, weapon, weaponBase, dps] of [
  ['poe1', 'Claw', 'Imperial Claw', '72 pDPS'],
  ['poe2', 'Crossbow', 'Flexed Crossbow', '108 pDPS']
] as const) {
  test(`Base rows, ${game}: weapons show their damage and DPS, rings their implicit`, async ({ overlay }) => {
    await overlay.boot(game === 'poe2' ? { game, widgets: [CRAFT], overlayActive: true } : { widgets: [CRAFT], overlayActive: true })
    const shown = overlay.page.locator('[id^="widget-"]').filter({ has: overlay.page.locator('[data-craft-scratch]') })
    await expect(shown).toHaveCount(1, SLOW)
    const start = overlay.page.locator(`#${await shown.getAttribute('id')} [data-craft-scratch]`)
    await start.locator('[data-craft-type]').click()
    await start.locator(`[data-craft-type-opt="${weapon}"]`).click()
    await expect(start.locator(`[data-craft-base-menu] [data-craft-base="${weaponBase}"]`)).toContainText(dps)
    await overlay.snap(`craft-bases-weapons-${game}`)
    await start.locator('[data-craft-type]').click()
    await start.locator('[data-craft-type-opt="Ring"]').click()
    await expect(start.locator('[data-craft-base-menu] [data-craft-base="Ruby Ring"]')).toContainText('Fire Resistance')
  })
}
