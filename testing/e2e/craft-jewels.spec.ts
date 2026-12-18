// Jewels in Craft (Guy, 18 Dec, pick A): Alt + C on a PoE 1 rare jewel or abyss
// jewel opens it with its own mods and chances; the type menu has a Jewels
// group in both games (PoE 2's Ruby, Emerald ... join it).
import { test, expect, type Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })
const SLOW = { timeout: 20_000 }
const CRAFT = { wmType: 'woke-craft', wmWants: 'show' as const }

async function open (overlay: Overlay, fixture: string, game?: 'poe2') {
  await overlay.boot(game ? { game } : {})
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem(fixture, 'Alt + C')
  const win = overlay.widget('woke-craft')
  await expect(win.locator('[data-craft]')).toBeVisible(SLOW)
  return win
}

for (const [fixture, name, line] of [
  ['items/rare-viridian-jewel.txt', 'Corpse Eye', 'increased Attack Speed'],
  ['items/rare-murderous-eye-jewel.txt', 'Grim Glance', 'to maximum Life']
] as const) {
  test(`Jewels, poe1: Alt + C on ${name} opens it with its mods and chances`, async ({ overlay }) => {
    const win = await open(overlay, fixture)
    const card = win.locator('[data-craft-card]')
    await expect(card).toContainText(name, SLOW)
    await expect(card).toContainText(line)
    // Two prefixes and two suffixes when rare.
    await expect(win.locator('[data-craft-side="prefix"] [data-craft-side-use]')).toHaveAttribute('data-craft-side-use', /\/2$/)
    await expect(win.locator('[data-craft-side="prefix"] [data-craft-list-note]')).toContainText('share of the pool')
    await overlay.snap(`craft-jewel-${name.replace(/ /g, '-').toLowerCase()}`)
  })
}

for (const [game, type, base] of [
  ['poe1', 'Abyss Jewel', 'Searching Eye Jewel'],
  ['poe2', 'Jewel', 'Sapphire']
] as const) {
  test(`Jewels, ${game}: the type menu's Jewels group starts a ${base}`, async ({ overlay }) => {
    await overlay.boot(game === 'poe2' ? { game, widgets: [CRAFT], overlayActive: true } : { widgets: [CRAFT], overlayActive: true })
    const shown = overlay.page.locator('[id^="widget-"]').filter({ has: overlay.page.locator('[data-craft-scratch]') })
    await expect(shown).toHaveCount(1, SLOW)
    const craft = overlay.page.locator(`#${await shown.getAttribute('id')}`)
    const start = craft.locator('[data-craft-scratch]')
    await start.locator('[data-craft-type]').click()
    await expect(start.locator('[data-craft-type-menu]')).toContainText('Jewels')
    await start.locator(`[data-craft-type-opt="${type}"]`).click()
    await start.locator(`[data-craft-base-menu] [data-craft-base="${base}"]`).click()
    await start.locator('[data-craft-scratch-go]').click()
    await expect(craft.locator('[data-craft-card]')).toContainText(base, SLOW)
    await expect(craft.locator('[data-craft-side="prefix"] [data-craft-row="can"]').first()).toBeVisible(SLOW)
  })
}
