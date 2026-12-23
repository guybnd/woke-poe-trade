// The Genesis Tree's mod pools in Craft (PoE 2): a rare ring lists the caster
// and minion mods the tree's nodes add to the Rings and Belts it births, as
// folded sections beside the rune pools. PoE 1 has none.
import { test, expect, type Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })
const SLOW = { timeout: 20_000 }

async function open (overlay: Overlay, fixture: string, game?: 'poe2') {
  await overlay.boot(game ? { game } : {})
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem(fixture, 'Alt + C')
  const win = overlay.widget('woke-craft')
  await expect(win.locator('[data-craft]')).toBeVisible(SLOW)
  return win
}

test('Genesis pools, poe2: a rare ring lists the caster and minion mods the tree births', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/RareRingResLife.txt', 'poe2')
  const caster = win.locator('[data-craft-pool="Genesis Caster"]').first()
  await expect(caster).toBeVisible(SLOW)
  await expect(caster).toContainText('birthed by the Genesis Tree')
  await expect(win.locator('[data-craft-pool="Genesis Minion"]').first()).toBeVisible()
  // No rune unlocks them: no "Needs" rune chip.
  await expect(win.locator('[data-craft-pool^="Genesis"] [data-craft-pool-rune]')).toHaveCount(0)
  await expect(win.locator('[data-craft-pool="Genesis Caster"] [data-craft-pool-row]', { hasText: 'Spell Damage' }).first()).toBeAttached()
  await overlay.snap('craft-genesis-poe2')
  // A tier you can add says so, and a click adds it.
  if (!await caster.locator('[data-craft-pool-row]').first().isVisible()) await caster.locator('[data-craft-fold]').first().click()
  const mod = caster.locator('[data-craft-key]', { hasText: 'Spell Damage' }).first()
  await mod.locator('[data-craft-pool-row]').click()
  const tier = mod.locator('[data-craft-tier-add]').first()
  await expect(tier).toHaveAttribute('title', 'Click to add this tier to the item')
  await tier.click()
  await expect(win.locator('[data-craft-last]')).toContainText('Added ')
  // A mod with one tier: its row says so once its side has room.
  const one = win.locator('[data-craft-side="suffix"] [data-craft-pool="Genesis Caster"] [data-craft-pool-row]', { hasText: 'to Level of all Spell Skills' })
  await expect(one).not.toHaveAttribute('title')
  await win.locator('[data-craft-side="suffix"] [data-craft-row="on"] [data-craft-remove]').first().click()
  await expect(one).toHaveAttribute('title', 'Click to add it to the item')
})

test('Genesis pools, poe1: a PoE 1 item has none', async ({ overlay }) => {
  const win = await open(overlay, 'items/rare-body-armour-tiers.txt')
  await expect(win.locator('[data-craft-card]')).toContainText('Doom Shell', SLOW)
  await expect(win.locator('[data-craft-pool^="Genesis"]')).toHaveCount(0)
})
