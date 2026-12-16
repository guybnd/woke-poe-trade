// The tooltip's Alt "Inspect", as the game's (Guy, 17 Dec: "make the various
// tooltips look exactly like in game, with the tabs, alt to pin, keywords"):
// Alt pins the tooltip, its underlined keywords then open their own tooltip,
// a skill's stat sets are tabs, and Esc lets it go. PoE 2 with Earthshatter
// (Guy's screenshot), PoE 1 with a unique that gives Onslaught.
import { test, expect } from './harness'
import type { Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })

async function palette (overlay: Overlay, game: 'poe1' | 'poe2') {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game, widgets: [] })
  const panel = overlay.widget('woke-search')
  const box = panel.getByRole('textbox', { name: 'Search', exact: true })
  // The palette mounts lazily: a key pressed before it's there opens nothing.
  await expect(async () => {
    if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
    await expect(box).toBeFocused({ timeout: 1000 })
  }).toPass({ timeout: 15_000 })
  return { panel, box }
}

test('PoE 2: Alt pins a gem tooltip, its keywords open and its tabs switch', async ({ overlay }) => {
  const { panel, box } = await palette(overlay, 'poe2')
  const tip = overlay.page.locator('[role="tooltip"]:not([data-keyword-tip])')
  await expect(async () => {
    await box.fill('earthshatter')
    await panel.getByRole('button', { name: /^Earthshatter/ }).first().hover({ timeout: 1000 })
    await expect(tip).toContainText('Earthen Pillar duration', { timeout: 2000 })
  }).toPass({ timeout: 20_000 })

  // The game's look: tabs for its stat sets, keywords underlined, the Alt hint.
  const tabs = tip.locator('[data-tip-tabs] [role="tab"]')
  await expect(tabs).toHaveText(['Slam', 'Explosion'])
  await expect(tip.locator('[data-keyword]', { hasText: /^Slam$/ }).first()).toBeVisible()
  await expect(tip.locator('[data-tip="pin-hint"]')).toContainText('Inspect')
  expect(await tip.evaluate(el => getComputedStyle(el).pointerEvents)).toBe('none')
  await overlay.snap('poe2 gem tooltip, before Alt')

  // Alt: pinned. It takes the mouse and stays when the pointer leaves the row.
  await overlay.page.keyboard.press('Alt')
  await expect(tip).toHaveAttribute('data-tip-pinned', 'true')
  expect(await tip.evaluate(el => getComputedStyle(el).pointerEvents)).toBe('auto')
  await expect(tip.locator('[data-tip="pin-hint"]')).toContainText('Let go')

  // A keyword opens its own tooltip, with the game's definition.
  await tip.locator('[data-keyword]', { hasText: /^Slam$/ }).first().hover()
  const kw = overlay.page.locator('[data-keyword-tip]')
  await expect(kw).toHaveCount(1)
  await expect(kw.locator('header')).toContainText('Slam')
  await overlay.snap('poe2 gem tooltip, pinned, keyword open')

  // The Explosion tab shows its own lines.
  await tabs.filter({ hasText: 'Explosion' }).click()
  await expect(tip).toContainText('Explosion radius is 2 metres')
  await expect(tip).not.toContainText('Earthen Pillar duration')
  await overlay.snap('poe2 gem tooltip, Explosion tab')

  // Esc lets it go; the palette stays open.
  await overlay.page.keyboard.press('Escape')
  await expect(tip).toHaveCount(0)
  await expect(box).toBeVisible()
  expect(overlay.errors).toEqual([])
})

test('PoE 1: a unique\'s Onslaught opens the game\'s Onslaught tooltip once pinned', async ({ overlay }) => {
  const { panel, box } = await palette(overlay, 'poe1')
  const tip = overlay.page.locator('[role="tooltip"]:not([data-keyword-tip])')
  await expect(async () => {
    await box.fill("kongor's undying rage")
    await panel.getByRole('button', { name: /^Kongor's Undying Rage/ }).first().hover({ timeout: 1000 })
    await expect(tip).toContainText('Onslaught', { timeout: 2000 })
  }).toPass({ timeout: 20_000 })
  const word = tip.locator('[data-keyword]', { hasText: /^Onslaught$/ }).first()
  await expect(word).toBeVisible()
  // Not pinned: the keyword opens nothing (the tooltip takes no mouse).
  await expect(overlay.page.locator('[data-keyword-tip]')).toHaveCount(0)

  await overlay.page.keyboard.press('Alt')
  await expect(tip).toHaveAttribute('data-tip-pinned', 'true')
  await word.hover()
  const kw = overlay.page.locator('[data-keyword-tip]')
  await expect(kw).toContainText('increased Attack, Cast, and Movement Speed')
  await overlay.snap('poe1 unique tooltip, pinned, Onslaught open')

  // Alt again lets it go; hovering elsewhere then replaces it.
  await overlay.page.keyboard.press('Alt')
  await expect(tip).not.toHaveAttribute('data-tip-pinned', 'true')
  await expect(kw).toHaveCount(0)
  expect(overlay.errors).toEqual([])
})
