// PoE mode's weapon/armour stat header (Guy's pick F1): the numbers sit at the top of
// the filter well; clicking one picks its filter and opens its row under the header,
// clicking it again unpicks it. Neither spends a search.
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
  // Its row is a one-line row in the list (Guy's pick 2026-12-17).
  const row = win.locator('.w-poe-row', { hasText: 'Attacks per Second' })
  await expect(row).toBeVisible()
  // Picked by the header: a phys row, hidden by default for its small share.
  await head.locator('[data-cell="phys"]').click()
  await expect(win.locator('.w-poe-row', { hasText: 'Physical DPS' })).toBeVisible()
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
  await expect(overlay.page.locator('#price-window .w-poe-row', { hasText: 'Evasion Rating' })).toBeVisible()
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
// read AR / EV / ES with shorter bars now, so all three sit on one line, in both games.
// Guy picked B (2026-12-18): with three defences the boxes drop their low and high
// numbers (bar only); the hover still names the range.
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
    await expect(cells[1]).toHaveAttribute('title', /Evasion Rating/)
    const tops = await Promise.all(cells.map(cell => cell.evaluate(el => Math.round(el.getBoundingClientRect().top))))
    expect(new Set(tops).size, `tops ${tops.join(', ')}`).toBe(1)
    for (const cell of cells) await expect(cell.locator('[data-range]')).toHaveCount(0)
    if (c.game === 'poe2') await expect(cells[0]).toHaveAttribute('title', /from \d+ to \d+/)
    await overlay.snap(`${c.game} stat header AR EV ES`)
  })
}

// Guy's picks D and B (23 Dec): the numbers, runes and skills are tiles, damages in one strip.
// Each picked tile opens a full row in the list under the tiles, like any mod, and the tiles
// themselves hold no search numbers and never move.
for (const c of [
  { game: 'poe1' as const, item: 'items/rare-sword-ele-chaos.txt', cell: 'dps', other: 'ele', strip: ['dps', 'phys', 'ele', 'chaos'], rows: ['Total DPS', 'Physical DPS', 'Elemental DPS', 'Attacks per Second', 'Critical Strike Chance'] },
  { game: 'poe2' as const, item: 'poe2/ItemAllTheModifierTypes.txt', cell: 'dps', other: 'ele', strip: ['dps', 'phys', 'ele'], rows: ['Total DPS', 'Physical DPS', 'Elemental DPS', 'Attacks per Second', 'Critical Strike Chance'] },
  { game: 'poe2' as const, item: 'poe2/MoriorInvictus.txt', cell: 'armour', other: 'es', strip: [], rows: ['Armour:', 'Evasion Rating:', 'Energy Shield:'] }
]) {
  test(`${c.game} ${c.rows[0]}: every picked tile has its full row, and works like any line`, async ({ overlay }) => {
    if (c.game === 'poe2') await routePoe2(overlay)
    await overlay.boot(c.game === 'poe2'
      ? { game: 'poe2', patch: (config: any) => { poe(config); poe2League(config) } }
      : { patch: poe })
    await overlay.copyItem(c.item)
    const page = overlay.page
    const win = page.locator('#price-window')
    const head = win.locator('[data-stat-header]')
    const tile = head.locator(`[data-cell="${c.cell}"]`)
    await expect(tile).toBeVisible({ timeout: 15_000 })
    // DPS and its damage types touch, in one strip; APS and crit come after.
    expect(await win.locator('[data-strip] [data-cell]').evaluateAll(els => els.map(e => (e as HTMLElement).dataset.cell))).toEqual(c.strip)

    // Pick every number: each has its own row at the top of the list, with its boxes and slider.
    const words = await head.innerText()
    const tall = (await head.boundingBox())!.height
    const off = head.locator('[data-cell][aria-pressed="false"]')
    for (let n = await off.count(); n > 0; n--) await off.first().click()
    await expect(off).toHaveCount(0)
    await page.mouse.move(2, 2)
    for (const name of c.rows) {
      const row = win.locator('form > .w-poe-row', { hasText: name })
      await expect(row).toHaveCount(1)
      await expect(row.locator('input.w-roll-input').first()).toBeVisible()
      // Picked, it is no longer one of the hidden stats (phys DPS with a small share).
      await expect(row.locator('.fa-eye-slash')).toHaveCount(0)
    }
    expect((await head.boundingBox())!.height).toBe(tall)
    expect(await head.innerText()).toBe(words)
    await overlay.snap(`${c.game} ${c.rows[0]} every tile picked`)

    // The wheel over a row's box, as on any row.
    const row = win.locator('form > .w-poe-row', { hasText: c.rows[0] })
    const min = row.locator('input.w-roll-input').first()
    const from = Number(await min.inputValue())
    await min.hover()
    await page.mouse.wheel(0, -100)
    await expect.poll(async () => Number(await min.inputValue())).toBeGreaterThan(from)

    // Right click on a tile: the usual menu, on a searched one and one that isn't.
    const other = head.locator(`[data-cell="${c.other}"]`)
    await tile.click({ button: 'right' })
    await expect(page.getByText('Search only this', { exact: true })).toBeVisible()
    await page.keyboard.press('Escape')
    await expect(page.getByText('Search only this', { exact: true })).toHaveCount(0)
    await other.click({ modifiers: ['Control'] })
    await expect(other).toHaveAttribute('aria-pressed', 'true')
    await expect(head.locator('[data-cell][aria-pressed="true"]')).toHaveCount(1)
    await expect(win.getByText(/^(Mods )?1 of \d+$/)).toBeVisible()
    await expect(row).toHaveCount(0)
    await tile.click({ button: 'right' })
    await expect(page.getByText('Search only this', { exact: true })).toBeVisible()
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
  await expect(page.locator('#price-window form > .w-poe-row', { hasText: 'Armour:' }).locator('input.w-roll-input').first()).toHaveValue(/^\d+$/)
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
  // Picked, it is a full row in the list with its min, and the words are gone.
  await rune.click()
  await expect(rune).toHaveAttribute('aria-pressed', 'true')
  await expect(win.locator('form > .w-poe-row', { hasText: 'increased Physical Damage' })).toHaveCount(1)
  await expect(win.locator('[data-tile-pop]')).toHaveCount(0)
  // The words, opened from the keyboard, give way to a press in the list.
  await rune.click()
  await page.mouse.move(2, 2)
  await expect(win.locator('[data-tile-pop]')).toHaveCount(0)
  await page.keyboard.press('Shift+Tab')
  await page.keyboard.press('Tab')
  await expect(win.locator('[data-tile-pop]')).toHaveCount(1)
  await win.locator('.w-poe-line').last().click()
  await expect(win.locator('[data-tile-pop]')).toHaveCount(0)
  // The granted skill: its icon and level, its gem tooltip on hover.
  const skill = win.locator('[data-chip^="skill_"]')
  await expect(skill.locator('img')).toHaveAttribute('src', /poe2-skill-icons/)
  await skill.hover()
  await expect(page.getByRole('tooltip')).toContainText('Cackling Companions')
  await expect(win.locator('[data-tile-pop]')).toHaveCount(0)
  expect(overlay.errors).toEqual([])
})
