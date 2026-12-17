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
    if (game === 'poe2') await overlay.page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
    await overlay.boot(game === 'poe2' ? { game, patch: poe } : { patch: poe })
    await overlay.copyItem(game === 'poe2' ? 'poe2/ArmourHighValueRareItem.txt' : 'items/rare-body-armour-tiers.txt')
    const win = overlay.page.locator('#price-window')
    // A mod line not picked yet, else a picked row (a rare's wanted mods come
    // picked; PoE 2's sample rare has nothing else). Both are clickable.
    const line = win.locator(':is(.w-poe-line:not(.w-poe-hybrid), .w-poe-row)').first()
    await expect(line).toBeVisible()

    const body = await overlay.page.evaluate(() => getComputedStyle(document.body).cursor)
    // What a click on the words hits: an unpicked line as a whole, or a picked row's toggle
    // (the rest of a row isn't clickable, so it rightly keeps the plain arrow).
    const words = line.locator(':is(.w-poe-line-text, .w-poe-row-text)').first()
    const lineCur = await words.evaluate(el => getComputedStyle(el.parentElement!.closest('.w-poe-line, button') ?? el).cursor)
    const textCur = await words.evaluate(el => getComputedStyle(el).cursor)
    expect(body).toMatch(/^url\("data:image\/svg\+xml/)
    // The bug: the line was Windows' hand ("pointer"), the words on it our arrow.
    expect(lineCur).toMatch(/^url\("data:image\/svg\+xml/)
    // The same picture (the fallback keyword after it may differ: it never shows).
    const pic = (c: string) => c.replace(/\s*\d+ \d+,\s*[a-z-]+$/, '')
    expect(pic(textCur)).toBe(pic(lineCur))
    // Over something clickable the arrow is the gold, glowing one, not the plain arrow.
    expect(pic(lineCur)).not.toBe(pic(body))

    // Hovering the line draws the gold outline; nothing moves.
    const isLine = await line.evaluate(el => el.classList.contains('w-poe-line'))
    const before = await line.boundingBox()
    await line.hover()
    if (isLine) await expect.poll(() => line.evaluate(el => getComputedStyle(el).outlineStyle)).toBe('solid')
    expect(await line.boundingBox()).toEqual(before)

    // A picked line's roll box drags sideways: the game-style ↔ arrow.
    if (isLine) await line.locator('.w-poe-line-text').click()
    const roll = win.locator('.w-roll-input.w-poe-drag').first()
    await expect(roll).toBeVisible()
    const rollCur = await roll.evaluate(el => getComputedStyle(el).cursor)
    expect(rollCur).toMatch(/^url\("data:image\/svg\+xml/)
    expect(rollCur).toContain('ew-resize')
  })
}
