// Craft polish pass (Guy, 19 Dec picks): why a mod can't roll (faded odds on a
// full side, a link for a group), one history box (the last press in the log's
// heading), the essence grid's numbered ranks and side headings, tiers as quiet
// text with their T, a rail with gaps and number keys, and the loose ends
// (data source on an "i", empty Implicits on one line). A real rare from each game.
import { test, expect, type Overlay } from './harness'

const SLOW = { timeout: 20_000 }

async function open (overlay: Overlay, fixture: string, game?: 'poe2') {
  await overlay.boot(game ? { game } : {})
  await expect.poll(() => overlay.page.evaluate(() => performance.getEntriesByType('resource').some(e => e.name.includes('WidgetCraft'))), SLOW).toBe(true)
  await overlay.copyItem(fixture, 'Alt + C')
  const win = overlay.widget('woke-craft')
  await expect(win.locator('[data-craft]')).toBeVisible(SLOW)
  return win
}

for (const [game, fixture, name, single, numerals] of [
  ['poe1', 'items/rare-body-armour-tiers.txt', 'Doom Shell', 'Corrupted', ['I', 'II', 'III', 'IV', 'V', 'VI', 'VII']],
  ['poe2', 'poe2/RareRingResLife.txt', 'Ring', 'One of a kind', ['I', 'II', 'III', 'IV']]
] as const) {
  test(`Craft polish pass, ${game}: rows, rail keys, history, essence grid, loose ends`, async ({ overlay }) => {
    const win = await open(overlay, fixture, game === 'poe2' ? 'poe2' : undefined)
    const card = win.locator('[data-craft-card]')
    await expect(card).toContainText(name, SLOW)

    // Tiers: quiet text that keeps its T; the item's own mods keep their green box.
    const tier = win.locator('[data-craft-tier-text]').first()
    await expect(tier).toBeVisible(SLOW)
    await expect(tier).toHaveText(/^T\d+/)
    // Essence-only rows: the essence's icon, no word.
    const ess = win.locator('[data-craft-row="special"] [data-craft-row-essence]').first()
    if (await ess.count()) await expect(ess).toHaveText('')

    // The data source sits on an "i" by the tabs.
    await expect(win.locator('[data-craft-data-source]')).toHaveAttribute('title', /^Data: /)

    // The rail: number marks on the first nine, a line between kinds of currency.
    await expect(win.locator('[data-craft-key-mark="1"]')).toHaveText('1')
    await expect(win.locator('[data-craft-rail-gap]').first()).toBeAttached()
    // The Chaos Orb's number picks it up; Space uses it; the log's heading shows the press.
    const chaos = win.locator('[data-craft-action="chaos"]')
    const key = await chaos.locator('[data-craft-key-mark]').textContent()
    // A click in Craft (on nothing that takes focus) makes the keys Craft's.
    await win.locator('[data-craft-data-source]').click()
    await overlay.page.keyboard.press(key!)
    await expect(chaos).toHaveClass(/_on_/)
    await expect(win.locator('[data-craft-last]')).toHaveCount(0)
    await overlay.page.keyboard.press('Space')
    await expect(win.locator('[data-craft-step]')).toHaveCount(2)
    await expect(win.locator('[data-craft-last]')).toBeVisible()
    await expect(win.locator('[data-craft-spent]')).toContainText('1')
    await overlay.snap(`craft-pass-history-${game}`)
    await win.locator('[data-craft-tabs]').click({ button: 'right' })

    // The essence grid: numbered rank heads (the name on hover), Prefixes then
    // Suffixes, one-rank essences in a row of their own.
    const grid = win.locator('[data-craft-essence-grid]')
    if (!await grid.locator('[data-craft-essence-heads]').count()) await win.locator('[data-craft-essences]').click()
    await expect(grid.locator('[data-craft-essence-heads] [data-craft-essence-rank]')).toHaveText([...numerals])
    await expect(grid.locator('[data-craft-essence-side]').first()).toHaveText('Prefixes')
    await expect(grid.locator('[data-craft-essence-single]')).toContainText(single)
    await overlay.snap(`craft-pass-essences-${game}`)
  })
}

test('Craft polish pass, poe2: a full side fades its rows and keeps their odds, no lock', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/RareRingResLife.txt', 'poe2')
  const suffix = win.locator('[data-craft-side="suffix"]')
  const faded = suffix.locator('[data-craft-full-odds]').filter({ hasText: /%/ }).first()
  await expect(faded).toBeVisible(SLOW)
  await expect(faded).toHaveAttribute('title', /Suffixes full[\s\S]*Once one is removed: .*% of the pool/)
  await expect(suffix.locator('[data-craft-lock-kind="full"]')).toHaveCount(0)
  await overlay.snap('craft-pass-full-side-poe2')
})
