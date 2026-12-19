// Craft polish (Guy, 17 Dec picks): one setup strip with rarity words and a
// quality field, the steps as the history, I/II/III grades on the rail, tier
// badges and roll bars on the card, outcomes that light the card, and the
// search box holding the filters. A real rare from each game.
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

for (const [game, fixture, name, rollText, before, after, after2, lo, hi] of [
  ['poe1', 'items/rare-body-armour-tiers.txt', 'Doom Shell', /to maximum Life/, '+170 to maximum Life', '+171 to maximum Life', '+172 to maximum Life', '160', '174'],
  ['poe2', 'poe2/RareFlail.txt', 'Dread Crack', /increased Physical Damage/, '160% increased Physical Damage', '161% increased Physical Damage', '162% increased Physical Damage', '155', '169']
] as const) {
  test(`Craft polish, ${game}: strip, quality, roll bars, history, pips, outcomes`, async ({ overlay }) => {
    const win = await open(overlay, fixture, game === 'poe2' ? 'poe2' : undefined)
    const card = win.locator('[data-craft-card]')
    const setup = win.locator('[data-craft-setup]')
    const steps = win.locator('[data-craft-steps]')
    await expect(card).toContainText(name, SLOW)

    // Rarity as three words, the item's own pressed.
    await expect(setup.locator('[data-craft-rarity="rare"]')).toHaveAttribute('aria-pressed', 'true')
    await expect(setup.locator('[data-craft-rarity="magic"]')).toHaveAttribute('aria-pressed', 'false')
    // The item level ticks say what they open.
    await expect(setup.locator('[data-craft-ilvl-set="86"]')).toHaveAttribute('title', /Item level 86/)

    // Quality: a hovered item keeps its own (0 here); 20 is one click, one step.
    const q = setup.locator('[data-craft-quality-input]')
    await expect(q).toHaveValue('0')
    await expect(card.locator('[data-craft-quality]')).toHaveCount(0)
    await overlay.snap(`craft-polish-${game}`)
    await setup.locator('[data-craft-quality-set="20"]').click()
    await expect(q).toHaveValue('20')
    await expect(card.locator('[data-craft-quality]')).toContainText('+20%')
    await expect(steps).toContainText('Q 20%')

    // Tier badges and slot pips on the card; the range is the line's tooltip.
    await expect(card.locator('[data-craft-tier-badge]').first()).toBeVisible()
    await expect(card.locator('[data-craft-pips="prefix"]')).toBeVisible()
    await expect(card.locator('[data-craft-open]')).toHaveAttribute('title', /Open: \d prefix/)
    const line = card.locator('[data-craft-mod] .block').filter({ hasText: rollText }).first()
    await expect(line).toContainText(before)
    // The range shows on the bar only, not as a second tooltip on the line (Guy, 17 Dec).
    await expect(line).not.toHaveAttribute('title', /./)
    await expect(line.locator('[data-craft-roll-bar]').first()).toHaveAttribute('title', /of \d+–\d+/)

    // The roll bar: scroll up a step, twice; one Roll step for both.
    const bar = line.locator('[data-craft-roll-bar]').first()
    await bar.hover()
    await overlay.page.mouse.wheel(0, -100)
    await expect(card.locator('[data-craft-mod] .block').filter({ hasText: rollText }).first()).toContainText(after)
    // The bar stays after a roll is set (it used to vanish until the next step).
    await expect(card.locator('[data-craft-mod] .block').filter({ hasText: rollText }).first().locator('[data-craft-roll-bar]')).toHaveCount(1)
    // The card redraws after a step (a weapon's damage lines change too): point at the bar again.
    await card.locator('[data-craft-mod] .block').filter({ hasText: rollText }).first().locator('[data-craft-roll-bar]').hover()
    await overlay.page.mouse.wheel(0, -100)
    await expect(card.locator('[data-craft-mod] .block').filter({ hasText: rollText }).first()).toContainText(after2)
    await expect(steps.locator('[data-craft-step]', { hasText: 'Roll' })).toHaveCount(1)

    // The bars show only while the row is hovered, with the range's ends beside them (Guy, 19 Dec).
    const rolls = card.locator('[data-craft-mod] .block').filter({ hasText: rollText }).first().locator('[data-craft-rolls]')
    await expect(rolls).toHaveCSS('opacity', '1')
    await expect(rolls.locator('[data-craft-roll-bar]').first()).toBeVisible()
    await expect(rolls.locator('[data-craft-roll-lo]').first()).toHaveText(lo)
    await expect(rolls.locator('[data-craft-roll-hi]').first()).toHaveText(hi)
    await win.locator('[data-craft-setup]').hover()
    await expect(rolls).toHaveCSS('opacity', '0')
    await card.locator('[data-craft-mod] .block').filter({ hasText: rollText }).first().hover()
    await overlay.snap(`craft-polish-roll-${game}`)

    // History: undo's shortcut in its tooltip; the flag goes back to the item, steps ahead dim.
    await expect(win.locator('[data-craft-undo]')).toHaveAttribute('title', /Ctrl\+Z/)
    await win.locator('[data-craft-reset]').click()
    await expect(q).toHaveValue('0')
    await expect(card.locator('[data-craft-mod] .block').filter({ hasText: rollText }).first()).toContainText(before)
    await win.locator('[data-craft-redo]').click()
    await expect(q).toHaveValue('20')

    // The search box holds the filters; the side headings hold the slot pips.
    await expect(win.locator('[data-craft-slots] [data-craft-filter="can"]')).toBeVisible()
    await expect(win.locator('[data-craft-side="prefix"] [data-craft-side-use]')).toBeVisible()

    // A Vaal Orb: the odds once in the heading; hovering the reroll lights every line.
    await win.locator('[data-craft-action="vaal"]').click()
    await expect(win.locator('[data-craft-outcomes] [data-craft-each]')).toContainText('each 25%')
    await expect(win.locator('[data-craft-odds-strip]')).toBeVisible()
    const reroll = win.locator('[data-craft-corrupt]').filter({ hasText: /rerolled|Rerolled as a rare/ }).first()
    await reroll.locator('> div').first().hover()
    await expect(card.locator('[data-craft-glow]').first()).toBeVisible()
    await overlay.snap(`craft-polish-vaal-${game}`)
  })
}

test('Craft polish, poe2: I / II / III grades, the mouse wheel switches one', async ({ overlay }) => {
  const win = await open(overlay, 'poe2/RareFlail.txt', 'poe2')
  const exalt = win.locator('[data-craft-action="exalt"]')
  await expect(exalt.locator('[data-craft-grade-mark]')).toHaveText('I', SLOW)
  // Not held: no grade chips yet.
  await expect(win.locator('[data-craft-grade]')).toHaveCount(0)
  await exalt.hover()
  await overlay.page.mouse.wheel(0, -100)
  await expect(exalt.locator('[data-craft-grade-mark]')).toHaveText('II')
  await exalt.click()
  await expect(win.locator('[data-craft-picked]')).toContainText('Greater Exalted Orb')
  await expect(win.locator('[data-craft-grade="exalt:greater"]')).toHaveText('II')
  // Held, the wheel switches the held grade.
  await exalt.hover()
  await overlay.page.mouse.wheel(0, -100)
  await expect(win.locator('[data-craft-picked]')).toContainText('Perfect Exalted Orb')
  await overlay.snap('craft-polish-grades-poe2')
})

test('Craft polish, poe1: orbs without grades show no grade mark', async ({ overlay }) => {
  const win = await open(overlay, 'items/rare-body-armour-tiers.txt')
  await expect(win.locator('[data-craft-action="exalt"]')).toBeVisible(SLOW)
  await expect(win.locator('[data-craft-grade-mark]')).toHaveCount(0)
})

// Guy, 17 Dec: a second click on the picked orb, or a right-click, let it go
// (not lit, no bar, mod clicks don't use it); a roll bar drags freely and goes
// in as one step on release, and the drag's end opens nothing.
for (const [game, fixture, name, rollText, before] of [
  ['poe1', 'items/rare-body-armour-tiers.txt', 'Doom Shell', /to maximum Life/, '+170 to maximum Life'],
  ['poe2', 'poe2/RareFlail.txt', 'Dread Crack', /increased Physical Damage/, '160% increased Physical Damage']
] as const) {
  test(`Craft polish, ${game}: letting go of an orb, and dragging a roll bar`, async ({ overlay }) => {
    const win = await open(overlay, fixture, game === 'poe2' ? 'poe2' : undefined)
    const card = win.locator('[data-craft-card]')
    const steps = win.locator('[data-craft-step]')
    await expect(card).toContainText(name, SLOW)
    const exalt = win.locator('[data-craft-action="exalt"]')

    // Second click: let go.
    await exalt.click()
    await expect(win.locator('[data-craft-picked]')).toHaveCount(1)
    await exalt.click()
    await expect(win.locator('[data-craft-picked]')).toHaveCount(0)
    await expect(overlay.page.locator('[data-craft-held]')).toHaveCount(0)
    await expect(exalt).not.toHaveClass(/_on_/)
    // A mod click now opens the mod, it doesn't use anything.
    const count = await steps.count()
    await card.locator('[data-craft-mod]').first().click()
    await expect(steps).toHaveCount(count)
    // Right-click lets go too.
    await exalt.click()
    await expect(win.locator('[data-craft-picked]')).toHaveCount(1)
    await win.locator('[data-craft-tabs]').click({ button: 'right' })
    await expect(win.locator('[data-craft-picked]')).toHaveCount(0)

    // Drag a roll bar across several values: nothing goes in until release.
    const line = () => card.locator('[data-craft-mod] .block').filter({ hasText: rollText }).first()
    await expect(line()).toContainText(before)
    const bar = line().locator('[data-craft-roll-bar]').first()
    const box = (await bar.boundingBox())!
    const at = (f: number) => box.x + box.width * f
    const y = box.y + box.height / 2
    const n = await steps.count()
    await overlay.page.mouse.move(at(0.5), y)
    await overlay.page.mouse.down()
    await overlay.page.mouse.move(at(0.6), y, { steps: 3 })
    await overlay.page.mouse.move(at(0.8), y, { steps: 3 })
    await expect(steps).toHaveCount(n)
    await expect(line()).not.toContainText(before)
    // Released off the bar, below it: one step, and the click it makes opens nothing.
    await overlay.page.mouse.move(at(1.05), y + 14, { steps: 2 })
    await overlay.page.mouse.up()
    await expect(steps).toHaveCount(n + 1)
    await expect(steps.last()).toContainText('Roll')
    await expect(line()).not.toContainText(before)
  })
}

// Guy, 17 Dec (left-side picks): essences in a grid under the card, the held
// orb's outcomes under it, a folded craft log, the rail's real essence icon
// and framed grades, and Prefixes beside Suffixes at this width.
for (const [game, fixture, name] of [
  ['poe1', 'items/rare-body-armour-tiers.txt', 'Doom Shell'],
  ['poe2', 'poe2/RareFlail.txt', 'Dread Crack']
] as const) {
  test(`Craft left side, ${game}: essence grid, held outcomes, craft log, rail icons, sides`, async ({ overlay }) => {
    const win = await open(overlay, fixture, game === 'poe2' ? 'poe2' : undefined)
    const card = win.locator('[data-craft-card]')
    await expect(card).toContainText(name, SLOW)

    // The rail's Essence button is a real essence, not the generic crystal.
    await expect(win.locator('[data-craft-essences] img')).toHaveAttribute('src', /^(?!.*\/images\/essence\.png)/)

    // The grid under the card; hovering an essence moves nothing (Guy: hover never moves the UI).
    const grid = win.locator('[data-craft-essence-grid]')
    const cell = grid.locator('[data-craft-essence]:not([data-craft-essence-dim])').first()
    await expect(cell).toBeVisible(SLOW)
    const at = (await cell.boundingBox())!
    await cell.hover()
    await expect(card.locator('[data-craft-preview]')).toHaveCount(0)
    expect((await cell.boundingBox())!.y).toBe(at.y)
    await overlay.snap(`craft-left-grid-${game}`)
    await cell.click()
    await expect(win.locator('[data-craft-picked]')).toBeVisible()
    await expect(grid).toHaveClass(/lit/)
    await win.locator('[data-craft-tabs]').click({ button: 'right' })
    await expect(win.locator('[data-craft-picked]')).toHaveCount(0)

    // The steps sit atop the left column; the right side starts level with them (Guy, 17 Dec).
    await expect(win.locator('[data-craft-left] [data-craft-steps]')).toBeVisible()
    const steps = (await win.locator('[data-craft-steps]').boundingBox())!
    const tabs = (await win.locator('[data-craft-tabs]').boundingBox())!
    expect(Math.abs(tabs.y - steps.y)).toBeLessThan(24)
    // Prefixes beside Suffixes, their note in the heading.
    const pre = (await win.locator('[data-craft-side="prefix"]').boundingBox())!
    const suf = (await win.locator('[data-craft-side="suffix"]').boundingBox())!
    expect(Math.abs(pre.y - suf.y)).toBeLessThan(2)
    // PoE 2's flails have no spawn weights in our data: their odds are unknown (Guy, 18 Dec).
    await expect(win.locator('[data-craft-side="prefix"] [data-craft-list-note]')).toContainText(game === 'poe2' ? 'odds unknown' : 'share of the pool')

    // A Vaal Orb's outcomes sit under the held orb, not in Implicits.
    await win.locator('[data-craft-action="vaal"]').click()
    await expect(win.locator('[data-craft-picked] [data-craft-outcomes] [data-craft-corrupt]').first()).toBeVisible()
    // One thing held, one lit on the rail: the open essence grid doesn't light the Essence button (Guy, 17 Dec).
    await expect(win.locator('[data-craft-rail] [class*="_on_"]')).toHaveCount(1)
    await expect(win.locator('[data-craft-essences]')).not.toHaveClass(/_on_/)
    // Picking another currency folds the essence grid.
    await expect(win.locator('[data-craft-essence-group]')).toHaveCount(0)
    await expect(win.locator('[data-craft-implicits] [data-craft-outcomes]')).toHaveCount(0)
    await overlay.snap(`craft-left-vaal-${game}`)
    await win.locator('[data-craft-tabs]').click({ button: 'right' })

    // The craft log: folded, the count and cost in its heading; open, a row per step.
    await win.locator('[data-craft-setup] [data-craft-rarity="magic"]').click()
    const log = win.locator('[data-craft-log]')
    await expect(log).toContainText('1 step')
    await expect(log.locator('[data-craft-log-row]')).toHaveCount(0)
    await log.locator('[data-craft-log-fold]').click()
    await expect(log.locator('[data-craft-log-row]')).toHaveCount(2)
    await log.locator('[data-craft-log-row]').first().click()
    await expect(win.locator('[data-craft-setup] [data-craft-rarity="rare"]')).toHaveAttribute('aria-pressed', 'true')
  })
}

// Guy, 17 Dec: on a short window the left column fits the window and scrolls
// on its own down to the last essence (when it has more than fits); and most mod rows fit on one line.
for (const [game, fixture, name] of [
  ['poe1', 'items/rare-body-armour-tiers.txt', 'Doom Shell'],
  ['poe2', 'poe2/RareFlail.txt', 'Dread Crack']
] as const) {
  test(`Craft left column, ${game}: scrolls on its own; rows on one line`, async ({ overlay }) => {
    await overlay.page.setViewportSize({ width: 1600, height: 700 })
    const win = await open(overlay, fixture, game === 'poe2' ? 'poe2' : undefined)
    await expect(win.locator('[data-craft-card]')).toContainText(name, SLOW)
    const left = win.locator('[data-craft-left]')
    const last = win.locator('[data-craft-essence-group]').last()
    await expect(last).toBeAttached(SLOW)
    // Scroll the window to its end, then the left column to its end: the last essence row is on screen.
    const seen = await left.evaluate((el) => {
      let box = el.parentElement
      while (box && !/(auto|scroll)/.test(getComputedStyle(box).overflowY)) box = box.parentElement
      box!.scrollTop = 1e6
      el.scrollTop = 1e6
      return { bottom: el.getBoundingClientRect().bottom, view: box!.getBoundingClientRect().bottom }
    })
    expect(seen.bottom).toBeLessThanOrEqual(seen.view + 1)
    const row = (await last.boundingBox())!
    expect(row.y + row.height).toBeLessThanOrEqual(seen.view + 1)
    await overlay.snap(`craft-left-scroll-${game}`)

    // Most rows in the mod lists take one line.
    const heights = await win.locator('[data-craft-list] [data-craft-row]').evaluateAll(rows => rows.map(r => r.getBoundingClientRect().height))
    const one = Math.min(...heights)
    expect(heights.filter(h => h < one * 1.5).length / heights.length).toBeGreaterThan(0.6)
  })
}

// Guy, 19 Dec: a line with two rolls ("Adds 75(70-80) to 136(130-145) Fire
// Damage") keeps both bars and all four ends inside the line, on hover only.
for (const [game, fixture, rollText, ends] of [
  ['poe1', 'items/rare-sword-ele-chaos.txt', /Adds \d+ to \d+ Fire Damage/, ['70', '80', '130', '145']],
  ['poe2', 'poe2/RareItem.txt', /Adds \d+ to \d+ Lightning Damage/, ['1', '5', '62', '89']]
] as const) {
  test(`Craft roll bars, ${game}: two rolls on one line fit, with their ends`, async ({ overlay }) => {
    const win = await open(overlay, fixture, game === 'poe2' ? 'poe2' : undefined)
    const line = win.locator('[data-craft-card] [data-craft-mod] .block').filter({ hasText: rollText }).filter({ has: overlay.page.locator('[data-craft-rolls]') }).first()
    const rolls = line.locator('[data-craft-rolls]')
    await expect(rolls.locator('[data-craft-roll-bar]')).toHaveCount(2, SLOW)
    await overlay.page.mouse.move(1, 1)
    await expect(rolls).toHaveCSS('opacity', '0')
    await line.hover()
    await expect(rolls).toHaveCSS('opacity', '1')
    await expect(rolls.locator('[data-craft-roll-bar]').first()).toBeVisible()
    const got = await rolls.locator('[data-craft-roll-lo], [data-craft-roll-hi]').allTextContents()
    expect(got).toEqual([...ends])
    const box = (await line.boundingBox())!
    for (const el of await rolls.locator('[data-craft-roll-lo], [data-craft-roll-hi], [data-craft-roll-bar]').all()) {
      const b = (await el.boundingBox())!
      expect(b.x).toBeGreaterThanOrEqual(box.x - 0.5)
      expect(b.x + b.width).toBeLessThanOrEqual(box.x + box.width + 0.5)
    }
    await overlay.snap(`craft-roll-two-${game}`)
  })
}
