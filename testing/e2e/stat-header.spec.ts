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
  // Its min box is in the header; its row opens on hover (Guy's pick 2026-12-16).
  await expect(aps.locator('[data-cell-min] input')).toBeVisible()
  const row = win.locator('[data-pick-panel] .w-poe-row', { hasText: 'Attacks per Second' })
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
