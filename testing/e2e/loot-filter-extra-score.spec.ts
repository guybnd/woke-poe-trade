// A base's own extra score (Guy 2026-12-23): typed on its row in Base ranks,
// stepped for several picked at once, undone, and counted on the Alt + F card.
import { test, expect } from './harness'
import type { FakeApp, Overlay } from './harness'
import { openEditor } from './loot-filter-kit'
import { poe2League, routePoe2 } from './poe2-world'

const keys = { wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F' }
const strict = { ownBase: true, neversink: { on: false, version: null, prevVersion: null, style: '', level: 3, latest: null, latestChanges: '', checkedAt: null }, strictAuto: { on: false, paused: false } }
const GAMES = {
  poe1: { exotic: 'Solarine Bow', bow: 'Spine Bow', other: 'Imperial Bow', mods: 'Sockets: G-G-G' },
  poe2: { exotic: 'Heartwood Shortbow', bow: 'Obliterator Bow', other: 'Fanatic Bow', mods: 'Sockets: S S' }
}

const widget = (game: 'poe1' | 'poe2') => ({ ...keys, ...(game === 'poe2' ? { fieldsGame: 'poe2' } : {}), ...strict, presets: { currency: { on: true }, weights: { on: true } } })

async function boot (overlay: Overlay, fakeApp: FakeApp, game: 'poe1' | 'poe2') {
  if (game === 'poe2') await routePoe2(overlay)
  await overlay.boot({ ...(game === 'poe2' ? { game, patch: poe2League } : {}), widgets: [widget(game)] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
}

for (const game of ['poe1', 'poe2'] as const) {
  const { exotic, bow, other, mods } = GAMES[game]
  test(`${game}: an extra score for one base, several, undo, and the Alt + F card`, async ({ overlay, fakeApp }) => {
    test.setTimeout(120_000)
    await boot(overlay, fakeApp, game)
    await openEditor(overlay, fakeApp)
    const page = overlay.page
    await page.getByRole('tab', { name: /^Gear/ }).click()
    await page.locator('[data-equip-class="ranks"]').click()
    const ranks = page.locator('[data-base-ranks]')
    await ranks.locator('[data-kind="Bow"]').click()
    const row = (n: string) => ranks.locator(`[data-base-rows] [data-base="${n}"]`)
    const num = (n: string) => row(n).getByLabel(`Extra score for ${n}`)
    await expect(row(bow)).toBeVisible({ timeout: 20_000 })
    await num(bow).fill('10')
    await num(bow).press('Enter')
    await expect(num(bow)).toHaveValue('10')
    // Every column says what it is, and lines up on an exotic base (six rank
    // buttons) and a plain one (five) (Guy 2026-12-24).
    const heads = ranks.locator('[data-base-columns]')
    for (const h of ['Base', 'Level', 'Build', 'Extra', 'Rank']) await expect(heads.getByText(h, { exact: true })).toBeVisible()
    await num(exotic).fill('5')
    await num(exotic).press('Enter')
    await page.mouse.move(5, 5)
    const edges = async (n: string) => await row(n).evaluate(el => [2, 4, 5].map(i => Math.round(el.children[i].getBoundingClientRect().right)))
    expect(await edges(exotic)).toEqual(await edges(bow))
    await num(exotic).fill('0')
    await num(exotic).press('Enter')
    // Typing a score doesn't pick the row.
    await expect(ranks.locator('[data-base-bulk]')).toHaveCount(0)
    await page.mouse.move(5, 5)
    await overlay.snap('one base at +10')
    // Several at once: each moves by 5.
    await row(bow).locator('img').click()
    await row(other).locator('img').click()
    await ranks.locator('[data-bulk-extra]').getByRole('button', { name: /5 more/ }).click()
    await expect(num(bow)).toHaveValue('15')
    await expect(num(other)).toHaveValue('5')
    await overlay.snap('two bases picked')
    // They differ now: one typed number sets both.
    await expect(ranks.locator('[data-bulk-extra] input')).toHaveValue('')
    // Changes made within a moment are one undo step: let the last one settle.
    await page.waitForTimeout(1500)
    await num(bow).fill('15')
    await num(bow).press('Enter')
    await expect(num(other)).toHaveValue('15')
    await page.keyboard.press('Control+z')
    await expect(num(other)).toHaveValue('5')
    await page.keyboard.press('Control+z')
    await expect(num(bow)).toHaveValue('10')
    await expect(num(other)).toHaveValue('0')
    // The whole class: one number for every base in it, on top of a base's own.
    await ranks.locator('[data-class-extra]').getByRole('button', { name: /5 more/ }).click()
    await expect(ranks.locator('[data-own-extra]').first()).toContainText('All Bows +5')
    await expect(num(bow)).toHaveValue('10')
    await page.mouse.move(5, 5)
    await overlay.snap('the whole class at +5')
    await page.keyboard.press('Escape')
    fakeApp.focusGame(true)
    await overlay.copyItem([`Item Class: Bows`, 'Rarity: Rare', bow, '--------', mods, '--------', 'Item Level: 80', '--------', 'Unidentified'].join('\n'), 'Alt + F')
    const card = page.locator('[data-score-card]')
    await expect(card).toBeVisible({ timeout: 30_000 })
    await expect(card.locator('[data-score-term="extra"] input')).toHaveValue('10')
    await expect(card.locator('[data-score-term="extraCls"] input')).toHaveValue('5')
    await overlay.snap('the card')
    const total = async () => Number((await card.locator('[data-score-pts] b').innerText()).replace(/[^-\d]/g, ''))
    const was = await total()
    await card.locator('[data-score-term="extra"]').getByRole('button', { name: /5 less/ }).click()
    await expect.poll(total).toBe(was - 5)
  })

  test(`${game}: What's new's Show me opens a class and flashes its extra score`, async ({ overlay }) => {
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({ ...(game === 'poe2' ? { game, patch: poe2League } : {}), overlayActive: true, whatsNew: ['loot-base-extra-score'], widgets: [widget(game)] })
    const page = overlay.page
    await overlay.dockIcon('whats-new').click()
    await page.mouse.move(5, 5)
    await (await overlay.whatsNewLine('a whole class')).getByRole('button', { name: 'Show me' }).click()
    const all = page.locator('[data-class-extra]')
    await expect(all).toBeVisible({ timeout: 20_000 })
    await expect(all).toHaveAttribute('data-goto-flashed', '', { timeout: 10_000 })
  })
}
