// Ctrl+Space's quick answers, round 2 (search/lookups/dps-xp, price-compare)
// in both games, with their real rows, so the item tooltip gate sees them.
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

async function palette (overlay: Overlay, game: 'poe1' | 'poe2') {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  // PoE 2's prices from real poe.ninja replies (poe2-world.ts), for the history card.
  if (game === 'poe2') await routePoe2(overlay)
  await overlay.boot({ game, widgets: [], ...game === 'poe2' ? { patch: poe2League } : {} })
  const panel = overlay.widget('woke-search')
  const box = panel.getByRole('textbox', { name: 'Search', exact: true })
  await expect(async () => {
    if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
    await expect(box).toBeFocused({ timeout: 1000 })
  }).toPass({ timeout: 15_000 })
  return async (query: string, heading: string | RegExp) => {
    await expect(async () => {
      await box.fill(query)
      await expect(panel.getByText(heading).first()).toBeVisible({ timeout: 1500 })
    }).toPass({ timeout: 20_000 })
    await overlay.snap(`${game} ${query}`)
  }
}

test('PoE 2: dps, xp, history, compare', async ({ overlay }) => {
  const show = await palette(overlay, 'poe2')
  await show('dps 45-87 1.5', '99.0 DPS')
  await show('xp 92 t15', 'Level 92 in tier 15')
  await show('exalted orb history', 'Exalted Orb, this week')
  await show('ab aeterno vs atziri\'s disdain', /^Ab Aeterno vs /)
})

test('PoE 1: dps, xp, history, compare', async ({ overlay }) => {
  const show = await palette(overlay, 'poe1')
  await show('dps 45-87 + 10-20 1.5', '121.5 DPS')
  await show('xp 92 t16', /% experience$/)
  await show('divine orb history', 'Divine Orb, this week')
  await show('mageblood vs headhunter', 'Mageblood vs Headhunter')
})
