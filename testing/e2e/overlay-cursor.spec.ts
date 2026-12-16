// The overlay uses its own game-style cursor: a dark one, a gold one on
// clickable things, and the text cursor in text fields. Both games.
import { test, expect } from './harness'

for (const game of ['poe1', 'poe2'] as const) {
  test(`the overlay has its own cursor (${game})`, async ({ overlay }) => {
    await overlay.boot(game === 'poe2' ? { game } : {})
    await overlay.copyItem(game === 'poe2' ? 'poe2/UniqueItem.txt' : 'items/rare-body-armour-tiers.txt')
    await expect(overlay.widget('price-check').locator('button').first()).toBeVisible()
    const cursors = await overlay.page.evaluate(() => {
      const of = (el: Element | null) => el ? getComputedStyle(el).cursor : ''
      const root = document.querySelector('#overlay-window')
      return {
        root: of(root),
        button: of(root!.querySelector('button')),
        input: of(root!.querySelector('input[type="text"], input:not([type]), textarea'))
      }
    })
    expect(cursors.root).toMatch(/^url\("data:image\/svg\+xml/)
    expect(cursors.root).toContain('default')
    expect(cursors.button).toContain('pointer')
    expect(cursors.button).toMatch(/^url\(/)
    if (cursors.input) expect(cursors.input).toBe('text')
  })
}
