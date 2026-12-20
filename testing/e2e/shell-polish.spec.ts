// The app's shell in the game look (shell polish picks, 2026-12-19), both games:
// a hotkey problem shows once, on the Toolkit icon (not also on the toolbar);
// icon row icons sit in the game's bag slot with the one count badge; the
// toolbar's grip and the icon row's tips name what each mouse gesture does;
// What's new's Dismiss all sits in its card head, with no hint line.
import { test, expect } from './harness'
import type { Overlay } from './harness'

const SLOW = { timeout: 20_000 }

// Whether some element under `root` wears the bag slot art.
const slotArt = (overlay: Overlay, sel: string) => overlay.page.evaluate((s) => {
  const root = document.querySelector(s)
  if (!root) return 'missing'
  for (const el of [root, ...root.querySelectorAll('*')]) {
    // The art sits on ::before since the smoked slot (pick A, 2026-12-20).
    for (const pseudo of [null, '::before']) {
      const bg = getComputedStyle(el, pseudo).backgroundImage
      if (/slot\.png/.test(bg)) return bg.match(/poe2?-ui/)?.[0] ?? bg
    }
  }
  return 'none'
}, sel)

// The smoked slot: art at half strength over a see-through tint, so the game shows through.
const slotGround = (overlay: Overlay, sel: string) => overlay.page.evaluate((s) => {
  const el = [...document.querySelectorAll(s + ' *')].find(e => /slot\.png/.test(getComputedStyle(e, '::before').backgroundImage))
  if (!el) return null
  const alpha = Number(getComputedStyle(el).backgroundColor.match(/rgba?\([^)]*,\s*([\d.]+)\)/)?.[1] ?? 1)
  return { art: Number(getComputedStyle(el, '::before').opacity), ground: alpha }
}, sel)

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: a hotkey problem shows on the Toolkit icon only, in a bag slot with the one badge`, async ({ overlay }) => {
    await overlay.boot({ game, widgets: [], overlayActive: true })
    overlay.app.sendToOverlay({ name: 'MAIN->CLIENT::woke-event', payload: { topic: 'hotkeys', data: { failed: ['Ctrl + Alt + G'] } } } as never)
    const icon = overlay.dockIcon('toolkit')
    await expect(icon).toBeVisible(SLOW)
    await expect(icon).toContainText('1')

    // The toolbar keeps to tools: no warning slot of its own.
    const rail = overlay.widget('menu')
    await expect(rail.getByRole('button', { name: 'All tools' })).toBeVisible()
    await expect(rail.getByRole('button', { name: 'Hotkey problems' })).toHaveCount(0)

    // The game's own slot art, PoE 2's in PoE 2.
    expect(await slotArt(overlay, '[data-dock="toolkit"]')).toBe(game === 'poe2' ? 'poe2-ui' : 'poe-ui')
    const ground = await slotGround(overlay, '[data-dock="toolkit"]')
    expect(ground?.art).toBe(0.5)
    expect(ground?.ground).toBeLessThan(1)

    // Its tip is the name and what the mouse does, not a sentence.
    const face = icon.locator('[data-woke-frame]').first()
    await expect(face).toHaveAttribute('title', 'Toolkit')
    await expect(face).toHaveAttribute('data-tip-acts', 'right:Menu')

    // The toolbar's grip and the icon row's grip: a name, gestures as glyphs.
    await expect(rail.locator('[title="Toolbar"]')).toHaveAttribute('data-tip-acts', 'drag:Move|right:Layout and size')
    await expect(overlay.page.locator('[data-dock-row] [title="Icon row"]')).toHaveAttribute('data-tip-acts', /^drag:Move\|dbl:/)
    await overlay.snap(`${game} icon row and toolbar, one hotkey problem`)
    expect(overlay.errors).toEqual([])
  })

  test(`${game}: What's new keeps Dismiss all in its card head, with no hint line`, async ({ overlay }) => {
    await overlay.boot({ game, overlayActive: true, whatsNew: true })
    const icon = overlay.dockIcon('whats-new')
    await expect(icon).toBeVisible(SLOW)
    await icon.click()
    await overlay.page.mouse.move(5, 5)
    await expect(icon.locator('[data-whats-new-line]').first()).toBeVisible(SLOW)
    await expect(icon).not.toContainText('keep this card up')
    const all = icon.locator('[data-whats-new-dismiss-all]')
    await expect(all).toHaveAttribute('title', 'Dismiss all')
    // In the head, beside the pin.
    await expect(icon.locator('[data-dock-pin]').locator('..').locator('[data-whats-new-dismiss-all]')).toHaveCount(1)
    await overlay.snap(`${game} what's new card, Dismiss all in the head`)
    // Two workers share the app's port: its notice sits over the card head.
    const notice = overlay.page.locator('[role="alert"][data-w-popup]').getByRole('button', { name: 'Dismiss', exact: true }).first()
    if (await notice.isVisible()) await notice.click()
    if (!await icon.locator('[data-whats-new-line]').first().isVisible()) { await icon.click(); await overlay.page.mouse.move(5, 5) }
    await all.click()
    await expect(icon).toHaveCount(0)
    expect(overlay.errors).toEqual([])
  })
}
