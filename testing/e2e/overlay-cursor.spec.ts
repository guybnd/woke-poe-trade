// The overlay uses one game-style cursor everywhere (WOKEPOET-1039): every
// `cursor: pointer` / `default` in our CSS becomes it (scripts/postcss-game-cursor.cjs),
// so a clickable line and the words on it show the same arrow, not Windows'
// hand on one and ours on the other. Clickable things glow gold on hover; the
// roll boxes drag with the game-style arrows; text fields keep the text cursor. Both games.
import { test, expect } from './harness'

test.describe.configure({ mode: 'parallel' })

// The Tooltip lines layout (PoE mode), and the window for every item.
const poe = (config: any) => {
  const pc = config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check')
  pc.wokeWindowStyle = 'poe'
  pc.wokeNinjaInstant = false
}

for (const game of ['poe1', 'poe2'] as const) {
  test(`one game cursor on a whole price check line, gold glow on hover (${game})`, async ({ overlay }) => {
    await overlay.boot(game === 'poe2' ? { game, patch: poe } : { patch: poe })
    await overlay.copyItem(game === 'poe2' ? 'poe2/RareItem.txt' : 'items/rare-body-armour-tiers.txt')
    const win = overlay.page.locator('#price-window')
    // A line not picked yet (a rare's wanted mods come picked, as rows).
    const line = win.locator('.w-poe-line:not(.w-poe-hybrid)').first()
    await expect(line).toBeVisible()

    const body = await overlay.page.evaluate(() => getComputedStyle(document.body).cursor)
    const lineCur = await line.evaluate(el => getComputedStyle(el).cursor)
    const textCur = await line.locator('.w-poe-line-text').evaluate(el => getComputedStyle(el).cursor)
    expect(body).toMatch(/^url\("data:image\/svg\+xml/)
    // The bug: the line was Windows' hand ("pointer"), the words on it our arrow.
    expect(lineCur).toMatch(/^url\("data:image\/svg\+xml/)
    expect(textCur).toBe(lineCur)

    // Hovering the line draws the gold outline; nothing moves.
    const before = await line.boundingBox()
    await line.hover()
    await expect.poll(() => line.evaluate(el => getComputedStyle(el).outlineStyle)).toBe('solid')
    expect(await line.boundingBox()).toEqual(before)

    // A picked line's roll box drags sideways: the game-style ↔ arrow.
    await line.click()
    const roll = win.locator('.w-roll-input.w-poe-drag').first()
    await expect(roll).toBeVisible()
    const rollCur = await roll.evaluate(el => getComputedStyle(el).cursor)
    expect(rollCur).toMatch(/^url\("data:image\/svg\+xml/)
    expect(rollCur).toContain('ew-resize')
  })
}
