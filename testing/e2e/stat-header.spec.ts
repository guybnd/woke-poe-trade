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
