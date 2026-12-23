// Coloured words in tooltips (Guy's tooltip colour picks, 2026-12-19,
// WOKEPOET-1076): damage types, Life/Mana/ES and ailments in full colour,
// buff keywords in gold, and an essence's gear groups as tags with art. PoE 2
// with the Perfect Essence of Flames (Guy's screenshot), PoE 1 with
// Dawnbreaker, a PoE 1 essence and Kongor's Onslaught.
import { test, expect } from './harness'
import type { Overlay } from './harness'
import type { Locator } from '@playwright/test'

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
  if (game === 'poe1') await overlay.searchPrices()
  return { panel, box }
}

// The item's tooltip: drawn in place for the picked row, else on hover.
async function tipFor (overlay: Overlay, panel: Locator, box: Locator, query: string, name: string, has: string): Promise<Locator> {
  const inline = panel.locator('[data-tip-game]').filter({ hasText: has }).first()
  const hover = overlay.page.locator('[role="tooltip"]:not([data-keyword-tip])').filter({ hasText: has }).first()
  let tip = inline
  await expect(async () => {
    await box.fill(query)
    if (await inline.isVisible()) { tip = inline; return }
    // A result row (as tooltip-inspect.spec.ts hovers Kongor's), not the picked item's heading.
    await panel.getByRole('button', { name: new RegExp(`^${name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}`) }).first().hover({ timeout: 1000 })
    await expect(hover).toBeVisible({ timeout: 2000 })
    tip = hover
  }).toPass({ timeout: 20_000 })
  return tip
}

const colour = (l: Locator) => l.evaluate(el => getComputedStyle(el).color)

test('PoE 2: the Perfect Essence of Flames shows a line per gear group with tags, and Fire in its colour', async ({ overlay }) => {
  const { panel, box } = await palette(overlay, 'poe2')
  const tip = await tipFor(overlay, panel, box, 'perfect essence of flames', 'Perfect Essence of Flames', 'Gain (25-33)%')
  const tags = tip.locator('[data-tip-tags]')
  await expect(tags).toHaveCount(2)
  await expect(tags.nth(0)).toHaveText(/One Handed Melee Weapon\s*Bow/)
  await expect(tags.nth(1)).toHaveText(/Two Handed Melee Weapon\s*Crossbow/)
  // Each tag has its base's art.
  await expect.poll(() => tags.locator('img').evaluateAll(imgs => imgs.filter(i => (i as HTMLImageElement).naturalWidth > 0).length)).toBe(4)
  const fire = tip.locator('.w-ele[data-ele="fire"]').first()
  await expect(fire).toHaveText('Fire')
  expect(await colour(fire)).toBe('rgb(224, 90, 58)')
  await test.info().attach('poe2 perfect essence of flames', { body: await tip.screenshot(), contentType: 'image/png' })
  expect(overlay.errors).toEqual([])
})

test('PoE 1: Dawnbreaker colours Cold, Lightning, Physical, Fire and Scorch; an essence gets gear tags', async ({ overlay }) => {
  const { panel, box } = await palette(overlay, 'poe1')
  const dawn = await tipFor(overlay, panel, box, 'dawnbreaker', 'Dawnbreaker', 'Scorch Enemies')
  for (const [word, ele] of [['Cold', 'cold'], ['Lightning', 'lightning'], ['Physical', 'physical'], ['Fire', 'fire'], ['Scorch', 'fire']]) {
    await expect(dawn.locator(`.w-ele[data-ele="${ele}"]`, { hasText: new RegExp(`^${word}$`) }).first()).toBeVisible()
  }
  expect(await colour(dawn.locator('.w-ele[data-ele="cold"]').first())).toBe('rgb(90, 168, 232)')
  await test.info().attach('poe1 dawnbreaker', { body: await dawn.screenshot(), contentType: 'image/png' })

  const essence = await tipFor(overlay, panel, box, 'deafening essence of greed', 'Deafening Essence of Greed', 'Forces one of these')
  await expect(essence.locator('[data-tip-tags]').filter({ hasText: 'Body Armour' })).toHaveCount(1)
  await expect(essence.locator('.w-ele[data-ele="life"]').first()).toBeVisible()
  await test.info().attach('poe1 deafening essence of greed', { body: await essence.screenshot(), contentType: 'image/png' })
  expect(overlay.errors).toEqual([])
})

test('PoE 1: a buff keyword (Onslaught) is gold and still opens its tooltip', async ({ overlay }) => {
  const { panel, box } = await palette(overlay, 'poe1')
  const tip = await tipFor(overlay, panel, box, "kongor's undying rage", "Kongor's Undying Rage", 'Onslaught')
  const word = tip.locator('[data-keyword][data-ele="buff"]', { hasText: /^Onslaught$/ }).first()
  await expect(word).toBeVisible()
  expect(await colour(word)).toBe('rgb(226, 199, 126)')
  await test.info().attach('poe1 onslaught gold', { body: await tip.screenshot(), contentType: 'image/png' })
  expect(overlay.errors).toEqual([])
})
