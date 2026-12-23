// Tooltip polish (Guy, 20 Dec): a pinned (Alt) tooltip drags by its name and
// then stays where it's dropped, while hovering other rows goes on opening
// the live tooltip; Esc closes the kept one. An essence's gear groups line up
// as a table: tags centred in one column, the text left-aligned beside them.
// Both games.
import { test, expect } from './harness'
import type { Overlay } from './harness'
import type { Locator } from '@playwright/test'
import { poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

async function palette (overlay: Overlay, game: 'poe1' | 'poe2', early = false) {
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game, widgets: [], patch: early && game === 'poe2' ? poe2League : undefined })
  const panel = overlay.widget('woke-search')
  const box = panel.getByRole('textbox', { name: 'Search', exact: true })
  await expect(async () => {
    if (!await box.isVisible()) await overlay.pressHotkey('Ctrl + Space')
    await expect(box).toBeFocused({ timeout: 1000 })
  }).toPass({ timeout: 15_000 })
  // `early`: PoE 1's prices are held back by the test.
  if (!early || game === 'poe2') await overlay.searchReady(game)
  return { panel, box }
}

const live = (overlay: Overlay) => overlay.page.locator('[role="tooltip"]:not([data-keyword-tip]):not([data-tip-parked])')

const esc = (t: string) => t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')

// The item's tooltip: drawn in place for the picked row, else on hovering its
// result row (as tooltip-colours.spec.ts does).
async function itemTip (overlay: Overlay, panel: Locator, box: Locator, query: string, name: string, has: string): Promise<Locator> {
  const inline = panel.locator('[data-tip-game]').filter({ hasText: has }).first()
  const hover = live(overlay).filter({ hasText: has }).first()
  let tip = inline
  await expect(async () => {
    await box.fill(query)
    if (await inline.isVisible()) { tip = inline; return }
    await panel.getByRole('button', { name: new RegExp(`^${esc(name)}`) }).first().hover({ timeout: 1000 })
    await expect(hover).toBeVisible({ timeout: 2000 })
    tip = hover
  }).toPass({ timeout: 20_000 })
  return tip
}

// The hover tooltip of a result row (never the inline one, which doesn't pin).
async function hoverTip (overlay: Overlay, panel: Locator, box: Locator, query: string, name: string): Promise<Locator> {
  const tip = live(overlay).filter({ hasText: name }).first()
  await expect(async () => {
    await box.fill(query)
    await panel.getByRole('button', { name: new RegExp(`^${esc(name)}`) }).first().hover({ timeout: 1000 })
    await expect(tip).toBeVisible({ timeout: 2000 })
  }).toPass({ timeout: 20_000 })
  return tip
}

async function dragKeeps (overlay: Overlay, game: 'poe1' | 'poe2', query: string, has: string, other: string) {
  const { panel, box } = await palette(overlay, game)
  const tip = await hoverTip(overlay, panel, box, query, has)
  await overlay.page.keyboard.down('Alt')
  await expect(tip).toHaveAttribute('data-tip-pinned', 'true')
  await expect(tip.locator('[data-tip="pin-hint"]')).toContainText('drag the name to keep it')
  const head = tip.locator('header').first()
  const hb = (await head.boundingBox())!
  const before = (await tip.boundingBox())!
  await overlay.page.mouse.move(hb.x + 20, hb.y + hb.height / 2)
  await overlay.page.mouse.down()
  await overlay.page.mouse.move(hb.x + 80, hb.y + hb.height / 2 + 10, { steps: 4 })
  await overlay.page.mouse.move(hb.x + 220, hb.y + hb.height / 2 + 140, { steps: 6 })
  await overlay.page.mouse.up()
  await overlay.page.keyboard.up('Alt')
  const kept = overlay.page.locator('[data-tip-parked]')
  await expect(kept).toHaveCount(1)
  await expect(kept).toContainText(has)
  const after = (await kept.boundingBox())!
  // It moved with the pointer, and letting go of Alt kept it.
  expect(Math.abs(after.x - before.x - 200)).toBeLessThan(6)
  expect(Math.abs(after.y - before.y - 140)).toBeLessThan(6)
  await expect(kept.locator('[data-tip="pin-hint"]')).toContainText('Drag the name to move')
  await overlay.snap(`${game} kept tooltip after a drag`)

  // Dragging the kept one again moves it.
  const kh = (await kept.locator('header').first().boundingBox())!
  await overlay.page.mouse.move(kh.x + 20, kh.y + kh.height / 2)
  await overlay.page.mouse.down()
  await overlay.page.mouse.move(kh.x - 30, kh.y + kh.height / 2 + 40, { steps: 5 })
  await overlay.page.mouse.up()
  const moved = (await kept.boundingBox())!
  expect(Math.abs(moved.x - after.x + 50)).toBeLessThan(6)

  // Hovering another row still opens the live tooltip, and the kept one stays.
  await hoverTip(overlay, panel, box, query, other)
  await expect(kept).toHaveCount(1)
  // Esc while pointing at it closes it.
  const kb = (await kept.boundingBox())!
  await overlay.page.mouse.move(kb.x + kb.width / 2, kb.y + kb.height - 8)
  await overlay.page.keyboard.press('Escape')
  await expect(kept).toHaveCount(0)
  expect(overlay.errors).toEqual([])
}

test('PoE 1: a pinned tooltip drags by its name and stays; Esc closes it', async ({ overlay }) => {
  await dragKeeps(overlay, 'poe1', 'orb', 'Orb of Alchemy', 'Divine Orb')
})

test('PoE 2: a pinned tooltip drags by its name and stays; Esc closes it', async ({ overlay }) => {
  await dragKeeps(overlay, 'poe2', 'orb', 'Orb of Alchemy', 'Orb of Annulment')
})

// Prices landing (up to a second after launch) move the rows under the mouse:
// a pinned tooltip stays as it was, and goes once Alt is let go.
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: a pinned tooltip stays as it was when prices land`, async ({ overlay }) => {
    const { page } = overlay
    if (game === 'poe2') await routePoe2(overlay)
    let land = () => {}
    const held = new Promise<void>(resolve => { land = resolve })
    await page.route('**/poe.ninja/**', async (route) => { await held; await route.fallback() })
    // A row that moves when the sample prices land (PoE 2's Orb of Alchemy stays put).
    const name = game === 'poe1' ? 'Orb of Alchemy' : 'Orb of Annulment'
    const { panel, box } = await palette(overlay, game, true)
    const state = page.locator('[data-price-state]')
    await expect(state).toHaveAttribute('data-price-state', 'loading')
    const tip = await hoverTip(overlay, panel, box, 'orb', name)
    await page.keyboard.down('Alt')
    await expect(tip).toHaveAttribute('data-tip-pinned', 'true')
    const at = await tip.boundingBox()
    const row = panel.getByRole('button', { name: new RegExp(`^${name}`) }).first()
    const rowAt = (await row.boundingBox())!.y
    const unpriced = await row.innerText()
    land()
    await overlay.searchPrices()
    // The row has its price.
    await expect.poll(() => row.innerText()).not.toBe(unpriced)
    await expect.poll(async () => (await row.boundingBox())?.y ?? rowAt).not.toBe(rowAt)
    // Past the check that closes a tooltip whose row is gone (item-tip.ts, every 400 ms).
    await page.waitForTimeout(1000)
    await expect(tip).toHaveAttribute('data-tip-pinned', 'true')
    expect(await tip.boundingBox()).toEqual(at)
    // Another row is under the mouse now.
    await page.keyboard.up('Alt')
    await expect(tip).toHaveCount(0)
    expect(overlay.errors).toEqual([])
  })
}

// Each gear-group row: the tags' centres line up, and so do the texts' left edges.
async function tableRows (tip: Locator) {
  const rows = tip.locator('[data-tip-slot-row]')
  // The table's data comes in a moment after the tooltip opens.
  await expect.poll(() => rows.count()).toBeGreaterThan(2)
  return rows.evaluateAll(els => els.map(r => {
    const tags = r.querySelector('[data-tip-tags]')!.getBoundingClientRect()
    const text = (r.lastElementChild as HTMLElement).getBoundingClientRect()
    return { tagMid: tags.left + tags.width / 2, textLeft: text.left, align: getComputedStyle(r.lastElementChild!).textAlign }
  }))
}
function aligned (rows: Array<{ tagMid: number, textLeft: number, align: string }>) {
  for (const r of rows) {
    expect(Math.abs(r.tagMid - rows[0].tagMid)).toBeLessThan(1.5)
    expect(Math.abs(r.textLeft - rows[0].textLeft)).toBeLessThan(1.5)
    expect(r.align).toBe('left')
  }
}

test('PoE 2: an essence lines its gear groups up as a table', async ({ overlay }) => {
  const { panel, box } = await palette(overlay, 'poe2')
  const tip = await itemTip(overlay, panel, box, 'essence of hysteria', 'Essence of Hysteria', 'Removes a random modifier')
  aligned(await tableRows(tip))
  await test.info().attach('poe2 essence of hysteria', { body: await tip.screenshot(), contentType: 'image/png' })
  expect(overlay.errors).toEqual([])
})

test('PoE 1: an essence lines its gear groups up as a table', async ({ overlay }) => {
  const { panel, box } = await palette(overlay, 'poe1')
  const tip = await itemTip(overlay, panel, box, 'deafening essence of greed', 'Deafening Essence of Greed', 'Forces one of these')
  aligned(await tableRows(tip))
  await test.info().attach('poe1 deafening essence of greed', { body: await tip.screenshot(), contentType: 'image/png' })
  expect(overlay.errors).toEqual([])
})
