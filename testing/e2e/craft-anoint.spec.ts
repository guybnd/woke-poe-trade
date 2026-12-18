// Craft's Anoint (PoE 1) / Instil (PoE 2) row on amulets (Guy, 18 Dec, pick A):
// the copy's notable is on the card; search a notable, see its three oils or
// emotions, click it to put it on the amulet as a step.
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

for (const g of [
  { game: undefined, fixture: 'items/rare-onyx-amulet-anointed.txt', had: 'Whispers of Doom', head: 'Anoint', find: 'winter', pick: "Winter's Embrace", oil: null },
  { game: 'poe2' as const, fixture: 'poe2/RareAmuletInstilled.txt', had: 'Efficient Killing', head: 'Instil', find: 'insightful', pick: 'Insightfulness', oil: 'Concentrated Liquid Fear' }
]) {
  test(`Craft, ${g.game ?? 'poe1'}: ${g.head.toLowerCase()} an amulet from the row under its card`, async ({ overlay }) => {
    const win = await open(overlay, g.fixture, g.game)
    await expect(win.locator('[data-craft-card] [data-craft-anoint]')).toHaveText(`Allocates ${g.had}`, SLOW)
    const box = win.locator('[data-craft-anoint-box]')
    await expect(box).toContainText(g.head)
    // The notable on it now, with its three oils.
    await expect(box.locator(`[data-craft-anoint-row="${g.had}"] [data-craft-anoint-oil]`)).toHaveCount(3, SLOW)
    await box.locator('[data-craft-anoint-search]').fill(g.find)
    const row = box.locator(`[data-craft-anoint-row="${g.pick}"]`)
    await expect(row.locator('[data-craft-anoint-oil]')).toHaveCount(3)
    if (g.oil) await expect(row.locator('[data-craft-anoint-oil]').last()).toHaveAttribute('data-craft-anoint-oil', g.oil)
    await overlay.snap(`craft-anoint-${g.game ?? 'poe1'}`)
    await row.click()
    await expect(win.locator('[data-craft-card] [data-craft-anoint]')).toHaveText(`Allocates ${g.pick}`)
    await expect(win.locator('[data-craft-last]')).toContainText(`${g.game ? 'Instilled' : 'Anointed'} ${g.pick} (was ${g.had})`)
  })
}

test('Craft: body armour has no anoint row', async ({ overlay }) => {
  const win = await open(overlay, 'items/rare-body-armour-tiers.txt')
  await expect(win.locator('[data-craft-card]')).toBeVisible(SLOW)
  await expect(win.locator('[data-craft-anoint-box]')).toHaveCount(0)
})
