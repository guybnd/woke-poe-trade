// PoE mode's weapon/armour stat header (Guy's pick F1): the numbers sit at the top of
// the filter well; clicking one picks its filter and opens its row over the list
// while it's pointed at, clicking it again unpicks it. Neither spends a search.
import type { Page } from '@playwright/test'
import { test, expect } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

const poe = (config: any) => {
  config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check').wokeWindowStyle = 'poe'
}

test('weapon header: DPS split, click to pick and unpick, no search', async ({ overlay, fakeApp }) => {
  await overlay.boot({ patch: poe })
  await overlay.copyItem('items/rare-sword-ele-chaos.txt')
  const win = overlay.page.locator('#price-window')
  const head = win.locator('[data-stat-header]')
  await expect(head).toBeVisible()
  // Total DPS counts chaos: phys + ele + chaos.
  await expect(head.locator('[data-cell="dps"]')).toContainText('DPS')
  await expect(head.locator('[data-cell="chaos"]')).toContainText('chaos')
  await expect(head.locator('[data-cell="phys"]')).toBeVisible()
  // Unpicked property lines are the header now, not tooltip lines.
  await expect(win.locator('.w-poe-line', { hasText: 'Attacks per Second' })).toHaveCount(0)
  await overlay.snap('stat header weapon')

  const searches = () => fakeApp.requests.filter(r => r.url.includes('/api/trade/search')).length
  const before = searches()
  const aps = head.locator('[data-cell="aps"]')
  await aps.click()
  await expect(aps).toHaveClass(/sel/)
  // Its row opens over the list, never in it (Guy's pick D, 23 Dec).
  const row = win.locator('[data-tile-pop] .w-poe-row', { hasText: 'Attacks per Second' })
  await expect(row).toBeVisible()
  await expect(win.locator('.w-poe-row', { hasText: 'Attacks per Second' })).toHaveCount(1)
  // Picked by the header: a phys row, hidden by default for its small share.
  await head.locator('[data-cell="phys"]').click()
  await expect(win.locator('[data-tile-pop] .w-poe-row', { hasText: 'Physical DPS' })).toBeVisible()
  await overlay.snap('stat header weapon picked')

  // Again unpicks it; the header keeps its shape.
  await aps.click()
  await expect(aps).not.toHaveClass(/sel/)
  await expect(row).toHaveCount(0)
  await expect(win.locator('.w-poe-line', { hasText: 'Attacks per Second' })).toHaveCount(0)
  expect(searches()).toBe(before)
})

test('armour header: one number per defence', async ({ overlay }) => {
  await overlay.boot({ patch: poe })
  await overlay.copyItem('items/rare-body-armour-ar-ev.txt')
  const head = overlay.page.locator('#price-window [data-stat-header]')
  await expect(head.locator('[data-cell="armour"]')).toBeVisible()
  await expect(head.locator('[data-cell="evasion"]')).toBeVisible()
  await head.locator('[data-cell="evasion"]').click()
  await expect(overlay.page.locator('#price-window [data-tile-pop] .w-poe-row', { hasText: 'Evasion Rating' })).toBeVisible()
  await overlay.snap('stat header armour')
})

// Bug report (2026-12-13): a 288 DPS weapon (278-347) looked like it had no bar: a
// low roll left a few pixels of fill. The big numbers' bars mark the value with a lit
// tick at the fill's end, in both games.
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: the DPS bar marks where the value sits in its range`, async ({ overlay }) => {
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot(game === 'poe2'
      ? { game, patch: (config: any) => { poe(config); poe2League(config) } }
      : { patch: poe })
    await overlay.copyItem(game === 'poe2' ? 'poe2/RareSpear.txt' : 'items/rare-sword-ele-chaos.txt')
    const dps = overlay.page.locator('#price-window [data-stat-header] [data-cell="dps"]')
    await expect(dps).toBeVisible()
    // DPS is picked by default; its bar and range still show (they used to hide when picked).
    await expect(dps).toHaveClass(/sel/)
    await expect(dps.locator('[data-track]')).toHaveCSS('visibility', 'visible')
    const tick = await dps.locator('b').first().evaluate(el => {
      const s = getComputedStyle(el, '::after')
      return { content: s.content, width: s.width, display: s.display, visibility: s.visibility, html: el.closest('[data-cell]')!.outerHTML }
    })
    expect(tick.content, tick.html).not.toBe('none')
    expect(tick.display, tick.html).not.toBe('none')
    expect(tick.width, tick.html).toBe('2px')
    expect(tick.visibility, tick.html).toBe('visible')
    await overlay.snap(`stat header ${game} dps tick`)
  })
}

// Guy (2026-12-18): Morior Invictus's armour, evasion and ES boxes took two lines. They
// read AR / EV / ES now, so all three sit on one line, in both games, and a picked one's
// low and high are on its row, which opens on hover.
for (const c of [
  { game: 'poe1' as const, item: 'items/rare-body-armour-ar-ev-es.txt' },
  { game: 'poe2' as const, item: 'poe2/MoriorInvictus.txt' }
]) {
  test(`${c.game}: armour, evasion and ES on one line as AR / EV / ES`, async ({ overlay }) => {
    if (c.game === 'poe2') await routePoe2(overlay)
    await overlay.boot(c.game === 'poe2'
      ? { game: 'poe2', patch: (config: any) => { poe(config); poe2League(config) } }
      : { patch: poe })
    await overlay.copyItem(c.item)
    const head = overlay.page.locator('#price-window [data-stat-header]')
    const cells = ['armour', 'evasion', 'es'].map(k => head.locator(`[data-cell="${k}"]`))
    for (const cell of cells) await expect(cell).toBeVisible({ timeout: 15_000 })
    await expect(cells[0]).toContainText('AR')
    await expect(cells[1]).toContainText('EV')
    await expect(cells[2]).toContainText('ES')
    await expect(cells[1]).toHaveAttribute('aria-label', /Evasion Rating/)
    const tops = await Promise.all(cells.map(cell => cell.evaluate(el => Math.round(el.getBoundingClientRect().top))))
    expect(new Set(tops).size, `tops ${tops.join(', ')}`).toBe(1)
    await overlay.snap(`${c.game} stat header AR EV ES`)
  })
}

// Guy's picks D and B (23 Dec): the numbers, runes and skills are tiles; a picked one's row
// opens over the list from its tile, so the list never repeats it and nothing under it moves.
const settle = async (page: Page) => { await page.mouse.move(2, 2); await expect(page.locator('[data-tile-pop]')).toHaveCount(0) }

for (const c of [
  { game: 'poe1' as const, item: 'items/rare-sword-ele-chaos.txt', cell: 'dps', name: 'Total DPS', strip: ['dps', 'phys', 'ele', 'chaos'] },
  { game: 'poe2' as const, item: 'poe2/ItemAllTheModifierTypes.txt', cell: 'aps', name: 'Attacks per Second', strip: ['dps', 'phys', 'ele'] }
]) {
  test(`${c.game}: damages are one strip; a picked tile opens its row over the list`, async ({ overlay }) => {
    if (c.game === 'poe2') await routePoe2(overlay)
    await overlay.boot(c.game === 'poe2'
      ? { game: 'poe2', patch: (config: any) => { poe(config); poe2League(config) } }
      : { patch: poe })
    await overlay.copyItem(c.item)
    const page = overlay.page
    const win = page.locator('#price-window')
    const tile = win.locator(`[data-stat-header] [data-cell="${c.cell}"]`)
    await expect(tile).toBeVisible({ timeout: 15_000 })
    // DPS and its damage types touch, in one strip; APS and crit come after.
    expect(await win.locator('[data-strip] [data-cell]').evaluateAll(els => els.map(e => (e as HTMLElement).dataset.cell))).toEqual(c.strip)

    if (await tile.getAttribute('aria-pressed') !== 'true') await tile.click()
    await settle(page)
    // The list has no row for it, and it says the least it searches.
    await expect(win.locator('.w-poe-row', { hasText: c.name })).toHaveCount(0)
    await expect(tile.locator('[data-search-min]')).toHaveText(/^≥[\d.]+$/)
    await expect(tile.locator('[data-min-mark]')).toHaveCount(1)
    await overlay.snap(`${c.game} stat tiles`)

    const form = win.locator('form')
    const before = (await form.boundingBox())!.height
    await tile.hover()
    const row = win.locator('[data-tile-pop] .w-poe-row', { hasText: c.name })
    await expect(row).toBeVisible()
    expect((await form.boundingBox())!.height).toBe(before)
    await overlay.snap(`${c.game} stat tile row open`)

    // The pointer goes down into the row, across any tiles between: it stays.
    const at = (await row.boundingBox())!
    await page.mouse.move(at.x + at.width / 2, at.y + at.height / 2, { steps: 6 })
    await page.waitForTimeout(400)
    await expect(row).toBeVisible()

    // Dragging the slider off the row keeps it open until the button goes up.
    const slider = row.locator('[data-roll-slider]')
    const s = (await slider.boundingBox())!
    await page.mouse.move(s.x + s.width / 2, s.y + s.height / 2)
    await page.mouse.down()
    await page.mouse.move(2, 2, { steps: 4 })
    await page.waitForTimeout(400)
    await expect(row).toBeVisible()
    await page.mouse.up()
    await expect(row).toHaveCount(0)

    // Typing in its box keeps it open with the mouse away; the tile follows the number.
    await tile.hover()
    const min = row.locator('input').first()
    await min.click()
    await min.fill('1')
    await page.mouse.move(2, 2)
    await page.waitForTimeout(400)
    await expect(row).toBeVisible()
    await expect(tile.locator('[data-search-min]')).toHaveText('≥1')
    await min.press('Tab')
    await min.evaluate(() => (document.activeElement as HTMLElement).blur())
    await expect(row).toHaveCount(0)
    expect(overlay.errors).toEqual([])
  })
}

// Guy (23 Dec): a tile does what a usual stat line does: right click, wheel, Ctrl and Alt click.
for (const c of [
  { game: 'poe1' as const, item: 'items/rare-sword-ele-chaos.txt', cell: 'dps', other: 'ele' },
  { game: 'poe2' as const, item: 'poe2/MoriorInvictus.txt', cell: 'armour', other: 'es' }
]) {
  test(`${c.game}: a tile takes the wheel, right click, Ctrl + Click and a dragged number`, async ({ overlay }) => {
    if (c.game === 'poe2') await routePoe2(overlay)
    await overlay.boot(c.game === 'poe2'
      ? { game: 'poe2', patch: (config: any) => { poe(config); poe2League(config) } }
      : { patch: poe })
    await overlay.copyItem(c.item)
    const page = overlay.page
    const win = page.locator('#price-window')
    const tile = win.locator(`[data-stat-header] [data-cell="${c.cell}"]`)
    const other = win.locator(`[data-stat-header] [data-cell="${c.other}"]`)
    const pop = win.locator('[data-tile-pop]')
    await expect(tile).toHaveAttribute('aria-pressed', 'true', { timeout: 15_000 })
    const searched = async () => Number((await tile.locator('[data-search-min]').innerText()).replace('≥', ''))

    const from = await searched()
    await tile.hover()
    await expect(pop).toBeVisible()
    await page.mouse.wheel(0, -100)
    await expect.poll(searched).toBeGreaterThan(from)
    const up = await searched()
    await page.mouse.wheel(0, 100)
    await expect.poll(searched).toBeLessThan(up)

    // Dragging the min sideways changes it, and the row still closes after.
    const box = (await pop.locator('input').first().boundingBox())!
    await page.mouse.move(box.x + 10, box.y + box.height / 2)
    await page.mouse.down()
    await page.mouse.move(box.x + 60, box.y + box.height / 2, { steps: 4 })
    await page.mouse.up()
    await settle(page)

    // Typed into, the row closes on a press in the list.
    await tile.hover()
    await pop.locator('input').first().click()
    await page.keyboard.type('5')
    await page.mouse.move(2, 2)
    await win.locator('[data-side-head], .w-add-main-search').last().click()
    await expect(pop).toHaveCount(0)

    // Right click: the usual menu, on a searched tile and one that isn't.
    await tile.click({ button: 'right' })
    await expect(page.getByText('My roll', { exact: true })).toBeVisible()
    await overlay.snap(`${c.game} stat tile menu`)
    await page.keyboard.press('Escape')
    await expect(page.getByText('My roll', { exact: true })).toHaveCount(0)

    // Every tile picked: nothing moves.
    const head = win.locator('[data-stat-header]')
    const tall = (await head.boundingBox())!.height
    const off = head.locator('[data-cell][aria-pressed="false"]')
    for (let n = await off.count(); n > 0; n--) await off.first().click()
    await expect(off).toHaveCount(0)
    expect((await head.boundingBox())!.height).toBe(tall)
    // Nor when a tile searches a range, which reads longer than its min.
    await tile.hover()
    await settle(page)
    await pop.getByText('Near', { exact: true }).click()
    await expect(tile.locator('[data-search-min]')).toContainText('–')
    expect((await head.boundingBox())!.height).toBe(tall)

    await other.click({ modifiers: ['Control'] })
    await expect(other).toHaveAttribute('aria-pressed', 'true')
    await expect(win.locator('[data-stat-header] [data-cell][aria-pressed="true"]')).toHaveCount(1)
    await expect(win.getByText(/^(Mods )?1 of \d+$/)).toBeVisible()
    await tile.click({ button: 'right' })
    await expect(page.getByText('My roll', { exact: true })).toBeVisible()
    expect(overlay.errors).toEqual([])
  })
}

test('poe1: a number that never rolls, searched from the row menu, asks for at least this one', async ({ overlay }) => {
  await overlay.boot({ patch: poe })
  await overlay.copyItem('items/unique-kaoms-heart.txt')
  const page = overlay.page
  const tile = page.locator('#price-window [data-stat-header] [data-cell="armour"]')
  await expect(tile).toHaveAttribute('aria-pressed', 'false')
  await tile.click({ button: 'right' })
  await page.getByText('Search only this', { exact: true }).click()
  await expect(tile).toHaveAttribute('aria-pressed', 'true')
  await expect(tile.locator('[data-search-min]')).toHaveText(/^≥\d+$/)
  expect(overlay.errors).toEqual([])
})

test('poe2: rune and skill tiles say their words on hover', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: (config: any) => { poe(config); poe2League(config) } })
  await overlay.copyItem('poe2/ItemAllTheModifierTypes.txt')
  const page = overlay.page
  const win = page.locator('#price-window')
  const chips = win.locator('[data-item-chip]')
  await expect(chips).toHaveCount(3, { timeout: 15_000 })
  const rune = chips.filter({ hasText: '18%' })
  await expect(rune).toHaveText('18%')
  await rune.hover()
  await expect(win.locator('[data-tile-pop]')).toContainText('18% increased Physical Damage')
  await overlay.snap('poe2 rune tile words')
  // Picked, it opens as a row with its min.
  await rune.click()
  await expect(win.locator('[data-tile-pop] .w-poe-row')).toBeVisible()
  await settle(page)
  await expect(rune).toHaveAttribute('aria-pressed', 'true')
  await expect(win.locator('.w-poe-row', { hasText: 'increased Physical Damage' })).toHaveCount(0)
  // The granted skill: its icon and level, its gem tooltip on hover.
  const skill = win.locator('[data-chip^="skill_"]')
  await expect(skill.locator('img')).toHaveAttribute('src', /poe2-skill-icons/)
  await skill.hover()
  await expect(page.getByRole('tooltip')).toContainText('Cackling Companions')
  await expect(win.locator('[data-tile-pop]')).toHaveCount(0)
  expect(overlay.errors).toEqual([])
})
