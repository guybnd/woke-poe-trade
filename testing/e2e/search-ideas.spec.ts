// Ctrl+Space's new lists (search/lookups/unique-lists, gear-lists, skill-lists,
// passive-lists, quality, regex-words, trade-words) in both games, with their
// real rows, so the item tooltip gate sees them.
import { test, expect } from './harness'
import type { Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })

async function palette (overlay: Overlay, game: 'poe1' | 'poe2') {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game, widgets: [] })
  const panel = overlay.widget('woke-search')
  const box = panel.getByRole('textbox', { name: 'Search', exact: true })
  await expect(async () => {
    if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
    await expect(box).toBeFocused({ timeout: 1000 })
  }).toPass({ timeout: 15_000 })
  return async (query: string, heading: string) => {
    await expect(async () => {
      await box.fill(query)
      await expect(panel.getByText(heading, { exact: true }).first()).toBeVisible({ timeout: 1500 })
    }).toPass({ timeout: 20_000 })
    await overlay.snap(`${game} ${query}`)
  }
}

const SHARED: Array<[string, string]> = [
  ['quality ring', 'Quality for rings'],
  ['regex movement speed 25', 'Regex: movement speed 25+'],
  ['trade ring 70 life', 'Search trade: Rings'],
  ['keystones', 'Keystones']
]

test('PoE 2: the new lists', async ({ overlay }) => {
  const show = await palette(overlay, 'poe2')
  await show('unique crossbow', 'Unique crossbows')
  await show('crossbow bases', 'Bases: crossbows')
  await show('ring mods', 'Mods: rings')
  await show('crossbow skills', 'Crossbow skills')
  await show('spirit', 'Where to get spirit')
  await show('charms', 'Charms')
  for (const [q, h] of SHARED) await show(q, h)
})

test('PoE 1: the new lists', async ({ overlay }) => {
  const show = await palette(overlay, 'poe1')
  await show('unique bow', 'Unique bows')
  await show('boots bases', 'Bases: boots')
  await show('ring mods', 'Mods: rings')
  await show('bow skills', 'Bow skills')
  await show('necromancer', 'Necromancer')
  for (const [q, h] of SHARED) await show(q, h)
})
