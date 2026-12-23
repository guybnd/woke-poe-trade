// The price check's top, three lines with one job each (WOKEPOET-933, Guy's picks A + N1):
// 1. the item's name, and poe.ninja's mark at the right, icon only (price and change in its hover);
// 2. the search's switches on the left, its numbers as small chips on the right;
// 3. quiet facts about the item (dust, filter warning, Vaal it?, unique premiums), only when there are some.
// No price row: no price, Thin/OK/Solid, histogram, "N used" or "Search for listing prices".
// PoE 1 and PoE 2, in both filter layouts (Rows and Tooltip lines).
import { readFileSync } from 'fs'
import type { Locator, Page } from '@playwright/test'
import { test, expect } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

const SLOW = { timeout: 20_000 }
type Style = 'standard' | 'poe'
const layout = (style: Style) => (config: any) => { // eslint-disable-line @typescript-eslint/no-explicit-any
  config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check').wokeWindowStyle = style
}

// The parts of the old price row: none of them comes back.
async function noPriceRow (panel: Locator) {
  await expect(panel.getByText('Search for listing prices')).toHaveCount(0)
  await expect(panel.getByText('Not worth listing')).toHaveCount(0)
  await expect(panel.getByText(/^(Thin|OK|Solid|No data)$/)).toHaveCount(0)
  await expect(panel.locator('[data-testid="price-listings"], [data-testid="price-band"], [data-instant-lead]')).toHaveCount(0)
  await expect(panel.getByTitle('Show more detail and what drives the price')).toHaveCount(0)
}

// A number chip, by its label: its box holds the value. The boxes stack at the right of both lines (Guy's pick C, 22 Dec).
const num = (panel: Locator, label: string) => panel.locator('.filter-name-tiles').getByLabel(label, { exact: true })

// Slim boxes in one column, right of the name and switches, inside the height of those two
// lines: no third row (Guy: "3 high, filling the two row height").
async function numbersBesideLines (panel: Locator, count: number) {
  // Again until it holds: a late chip or price moves the header for a moment.
  await expect(async () => { await numbersBesideLinesNow(panel, count) }).toPass({ timeout: 8000 })
}
async function numbersBesideLinesNow (panel: Locator, count: number) {
  const { title, boxes, colours, build, chip, lines } = await panel.locator('.filter-name').evaluate(head => {
    const rect = (el: Element) => { const r = el.getBoundingClientRect(); return { x: r.x, y: r.y, right: r.right, bottom: r.bottom } }
    return {
      title: rect(head.querySelector('.filter-name-title')!),
      boxes: [...head.querySelectorAll('.filter-name-tiles > *')].map(rect),
      colours: [...head.querySelectorAll('.filter-name-colours > .filter-name-scol')].map(rect),
      build: [...head.querySelectorAll('.filter-name-build > *')].map(rect),
      chip: rect(head.querySelector('.filter-name-chips > *')!),
      lines: ['.filter-name-line1', '.filter-name-line2'].map(s => rect(head.querySelector(s)!))
    }
  })
  expect(boxes).toHaveLength(count)
  for (const [i, b] of boxes.entries()) {
    expect(Math.abs(b.x - boxes[0].x)).toBeLessThan(1)
    if (i) expect(b.y).toBeGreaterThanOrEqual(boxes[i - 1].bottom)
    for (const l of lines) expect(b.x).toBeGreaterThanOrEqual(l.right)
  }
  // The colour tiles, when out, end the name's line, clear of the name, the marks and the column.
  for (const [i, c] of [...colours, ...build].entries()) {
    expect(c.right).toBeLessThanOrEqual(boxes[0].x)
    if (i < colours.length) expect(c.x).toBeGreaterThanOrEqual(title.right - 0.5)
    if (i >= colours.length && colours.length) expect(c.x).toBeGreaterThanOrEqual(colours.at(-1)!.right)
  }
  // The switches stay on one line, so the header is two rows high.
  const tops = await panel.locator('.filter-name-chips').evaluate(el => [...el.children].map(c => { const r = c.getBoundingClientRect(); return r.y + r.height / 2 }))
  expect(Math.max(...tops) - Math.min(...tops)).toBeLessThan(4)
  // They fit in the lines' own height: taller boxes would stretch the name's line.
  expect((lines[0].bottom - lines[0].y) - (title.bottom - title.y)).toBeLessThanOrEqual(2)
  if (count < 3) {
    // One or two keep the switches' size (Guy, 23 Dec: "a normal chip size"), the last level with them.
    for (const b of boxes) expect(Math.abs((b.bottom - b.y) - (chip.bottom - chip.y))).toBeLessThanOrEqual(1)
    expect(Math.abs(boxes[count - 1].bottom - chip.bottom)).toBeLessThanOrEqual(1)
    return
  }
  expect(Math.abs(boxes[0].y - lines[0].y)).toBeLessThanOrEqual(3)
  expect(Math.abs(boxes[count - 1].bottom - lines[1].bottom)).toBeLessThanOrEqual(3)
}

// The rate at the left of the title bar, against the league's plaque: whole with a short name,
// shorter or gone with a long one, never under it. The names are typed into the bar here.
async function rateClearsPlaque (page: Page) {
  const bar = page.locator('#price-window [data-price-title]')
  const chip = bar.getByTestId('price-window-div-rate')
  await expect(chip).toBeVisible(SLOW)
  const say = (name: string) => bar.locator('[data-price-title-text]').evaluate((el, n) => { el.textContent = n }, name)
  const room = () => bar.evaluate(el => {
    const text = document.createRange()
    text.selectNodeContents(el.querySelector('[data-price-title-text]')!)
    const cap = Math.min(parseFloat(getComputedStyle(el).getPropertyValue('--w-crest-cap')) || 0, 30)
    const rate = el.querySelector('[data-testid="price-window-div-rate"]')!.getBoundingClientRect()
    return rate.width ? text.getBoundingClientRect().left - cap - rate.right : Infinity
  })
  for (const [name, fit] of [['Dawn', null], ['HC Conquerors', /short|none/], ['Hardcore Conquerors League', 'none'], ['Dawn', null]] as const) {
    await say(name)
    if (fit) await expect(bar).toHaveAttribute('data-rate-fit', fit)
    else await expect(bar).not.toHaveAttribute('data-rate-fit', /./)
    expect(await room(), name).toBeGreaterThanOrEqual(0)
  }
}

// Each group sits on its own line, in order, and a line holds only its own group.
async function linesInOrder (panel: Locator) {
  const head = panel.locator('.filter-name')
  const l1 = head.locator('.filter-name-line1')
  const l2 = head.locator('.filter-name-line2')
  await expect(l1.locator('.filter-name-title')).toBeVisible()
  await expect(l2).toBeVisible()
  const b1 = (await l1.boundingBox())!
  const b2 = (await l2.boundingBox())!
  expect(b2.y).toBeGreaterThanOrEqual(b1.y + b1.height - 1)
  // The facts ride line 2, after the switches (Guy's compact pick A, Dec 12): no third line.
  const facts = l2.locator('.filter-name-facts')
  await expect(head.locator('.filter-name-facts')).toHaveCount(1)
  return { l1, l2, facts }
}

for (const style of ['standard', 'poe'] as const) {
  test(`PoE 1 (${style}): a 6-link unique: name, then Corrupted | Links Quality, then dust and its premium, no price row`, async ({ overlay }) => {
    await overlay.boot({ patch: layout(style) })
    await overlay.copyItem('items/unique-carcass-jack-6l.txt')
    const panel = overlay.widget('price-check')
    await expect(panel.locator('[data-listing-count][data-settled]')).toBeVisible(SLOW)
    const { l1, l2, facts } = await linesInOrder(panel)
    await expect(l1).toContainText('Carcass Jack')
    await expect(l2.locator('[data-corrupted-chip]')).toBeVisible()
    await expect(num(panel, 'Links')).toHaveValue('6')
    await expect(num(panel, 'Quality')).toHaveValue('20')
    await numbersBesideLines(panel, 2)
    // Facts: the dust; under both lines, what 6-link copies sell for over a plain one.
    await expect(facts).toContainText('30,350')
    await expect(panel.locator('.filter-name-versions')).toContainText(/6-link/i)
    await noPriceRow(panel)
    await overlay.snap(`top lines poe1 ${style}`)
    expect(overlay.errors).toEqual([])
  })

  test(`PoE 1 (${style}): a rare body armour: switches and its socket numbers share line 2, no facts line`, async ({ overlay }) => {
    await overlay.boot({ patch: layout(style) })
    await overlay.copyItem('items/rare-body-armour-es-crusader.txt')
    const panel = overlay.widget('price-check')
    const { l1, l2 } = await linesInOrder(panel)
    await expect(l1).toContainText('Body Armour')
    await expect(l2).toContainText('Crusader')
    await expect(num(panel, 'iLvl ≥')).toHaveValue('86')
    await expect(panel.locator('[data-links-tile]')).toBeVisible()
    await numbersBesideLines(panel, 3)
    // No poe.ninja row for a rare and no search yet: the mark's place is empty, not a gap.
    await expect(panel.locator('.filter-name-ninja')).toBeHidden()
    await noPriceRow(panel)
    expect(overlay.errors).toEqual([])
  })

  test(`PoE 2 (${style}): Mageblood: poe.ninja's mark in the title bar, icon only, opens the chart under the name`, async ({ overlay }) => {
    await routePoe2(overlay)
    await overlay.boot({ game: 'poe2', patch: (c: any) => { poe2League(c); layout(style)(c) } }) // eslint-disable-line @typescript-eslint/no-explicit-any
    await overlay.copyItem(poe2Item('UniqueMageblood'))
    const panel = overlay.widget('price-check')
    await expect(panel.locator('[data-listing-count][data-settled]')).toBeVisible(SLOW)
    const { l1, l2 } = await linesInOrder(panel)
    await expect(l1).toContainText('Mageblood')
    await expect(l2).toContainText('Not Catalysed')
    // The filter's verdict ends the line at the right, level with the switches (Guy, 23 Dec).
    const end = await l2.evaluate(el => {
      const mid = (r: DOMRect) => r.y + r.height / 2
      const chip = el.querySelector('[data-corrupted-chip]')!.getBoundingClientRect()
      const facts = [...el.querySelectorAll('.filter-name-facts > *')].map(f => f.getBoundingClientRect()).filter(r => r.width > 0)
      return { gap: el.getBoundingClientRect().right - Math.max(...facts.map(r => r.right)), off: Math.max(...facts.map(r => Math.abs(mid(r) - mid(chip)))) }
    })
    expect(Math.abs(end.gap)).toBeLessThanOrEqual(1)
    expect(end.off).toBeLessThanOrEqual(2)
    // In the title bar, out of the header (Guy, 22 Dec).
    const mark = panel.locator('[data-price-title]').getByTestId('price-ninja-chip')
    await expect(mark).toBeVisible()
    await expect(panel.locator('.filter-name').getByTestId('price-ninja-chip')).toHaveCount(0)
    const bar = (await panel.locator('[data-price-title]').boundingBox())!
    const at = (await mark.boundingBox())!
    expect(at.y).toBeGreaterThanOrEqual(bar.y - 0.5)
    expect(at.y + at.height).toBeLessThanOrEqual(bar.y + bar.height + 0.5)
    // The league is one word (Guy, 23 Dec), its full name on hover.
    await expect(panel.locator('[data-price-title-text]')).toHaveText('Dawn')
    await expect(panel.locator('[data-price-title-text]')).toHaveAttribute('title', 'Dawn of the Hunt')
    // Clear of the league's name and of Craft.
    const word = await panel.locator('[data-price-title-text]').evaluate(el => { const r = document.createRange(); r.selectNodeContents(el); return r.getBoundingClientRect().right })
    const craft = (await panel.getByTestId('price-window-craft').boundingBox())!
    expect(at.x).toBeGreaterThanOrEqual(craft.x + craft.width - 0.5)
    expect(craft.x).toBeGreaterThanOrEqual(word + 8)
    // Icon only: poe.ninja's face, nothing else; the price is in the hover.
    await expect(mark).toHaveText('')
    await expect(mark.locator('[data-ninja-face]')).toBeVisible()
    await expect(mark).toHaveAttribute('title', /^poe\.ninja · typical rolls\n.*(div|ex)/)
    await noPriceRow(panel)
    await mark.click()
    const chart = panel.locator('svg[aria-label^="Price history"]')
    await expect(chart).toBeVisible(SLOW)
    expect((await chart.boundingBox())!.y).toBeGreaterThan((await l2.boundingBox())!.y)
    await overlay.snap(`top lines poe2 ${style} chart`)
    await mark.click()
    await expect(chart).toHaveCount(0)
    expect(overlay.errors).toEqual([])
  })

  test(`PoE 1 (${style}): the divine rate never runs into the league's plaque`, async ({ overlay }) => {
    await overlay.boot({ patch: layout(style) })
    await overlay.copyItem('items/rare-sword-ele-chaos.txt')
    await rateClearsPlaque(overlay.page)
    expect(overlay.errors).toEqual([])
  })

  test(`PoE 2 (${style}): the divine rate never runs into the league's plaque`, async ({ overlay }) => {
    await routePoe2(overlay)
    await overlay.boot({ game: 'poe2', patch: (c: any) => { poe2League(c); layout(style)(c) } }) // eslint-disable-line @typescript-eslint/no-explicit-any
    await overlay.copyItem(poe2Item('RareRingResLife'))
    await rateClearsPlaque(overlay.page)
    expect(overlay.errors).toEqual([])
  })

  test(`PoE 1 (${style}): two numbers keep the switches' size; the colour tiles leave the influence its word`, async ({ overlay }) => {
    await overlay.boot({ patch: layout(style) })
    await overlay.copyItem('items/rare-sword-ele-chaos.txt')
    const panel = overlay.widget('price-check')
    await expect(num(panel, 'iLvl ≥')).toBeVisible(SLOW)
    await numbersBesideLines(panel, 2)
    await overlay.snap(`top lines ${style} two numbers`)
    await overlay.copyItem('items/rare-body-armour-es-crusader.txt')
    await expect(panel.locator('.filter-name-influence')).toBeVisible(SLOW)
    if (!await panel.locator('[data-socket-colour]').count()) await panel.locator('[data-links-tile]').click({ button: 'right' })
    await expect(panel.locator('[data-socket-colour]')).toHaveCount(3)
    await expect(panel.locator('.filter-name-influence').getByText('Crusader', { exact: true })).toBeVisible()
    const cut = await panel.locator('.filter-name-influence > button').evaluate(el => {
      const word = [...el.querySelectorAll('span')].at(-1)!.getBoundingClientRect()
      const box = el.getBoundingClientRect()
      return { below: word.bottom - box.bottom, right: word.right - box.right }
    })
    expect(cut.below).toBeLessThanOrEqual(0)
    expect(cut.right).toBeLessThanOrEqual(0)
    await numbersBesideLines(panel, 3)
    await overlay.snap(`top lines ${style} colours with influence`)
    expect(overlay.errors).toEqual([])
  })

  test(`PoE 2 (${style}): a waystone: Corrupted on the left, Waystone Tier as a small chip on the right`, async ({ overlay }) => {
    await routePoe2(overlay)
    await overlay.boot({ game: 'poe2', patch: (c: any) => { poe2League(c); layout(style)(c) } }) // eslint-disable-line @typescript-eslint/no-explicit-any
    await overlay.copyItem(poe2Item('RareWaystoneT15Corrupted'))
    const panel = overlay.widget('price-check')
    const { l2 } = await linesInOrder(panel)
    await expect(l2.locator('[data-corrupted-chip]')).toBeVisible()
    const tier = panel.locator('.filter-name-tiles > *')
    await expect(num(panel, 'Waystone Tier')).toHaveValue('15')
    // A small chip, not the old 50px box.
    expect((await tier.boundingBox())!.height).toBeLessThan(34)
    await noPriceRow(panel)
    expect(overlay.errors).toEqual([])
  })
}

// The old row's flag ⚑ held the listings' warnings; they are a row under the table now.
test('PoE 1: the listings\' warnings show under the table: every listing from one seller', async ({ overlay }) => {
  const fetched = JSON.parse(readFileSync(new URL('../fixtures/http/www.pathofexile.com/api/trade/fetch/_any.json', import.meta.url), 'utf-8'))
  for (const r of fetched.result) r.listing.account = { ...r.listing.account, name: 'OnlySeller#1234', lastCharacterName: 'OnlySellerChar' }
  await overlay.page.route('**/api/trade/fetch/**', route => route.fulfill({
    contentType: 'application/json',
    headers: { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' },
    body: JSON.stringify(fetched)
  }))
  await overlay.boot()
  await overlay.copyItem('items/unique-kaoms-heart.txt')
  const panel = overlay.widget('price-check')
  const warn = panel.locator('[data-listing-warnings]')
  await expect(warn).toContainText(/⚑ .*one (or two )?sellers?/, SLOW)
  await noPriceRow(panel)
  expect(overlay.errors).toEqual([])
})

test('PoE 2: the listings\' warnings show under the table: every listing from one seller', async ({ overlay }) => {
  await routePoe2(overlay, { listings: [3, 4, 5, 6, 7].map(amount => ({ amount, currency: 'exalted', seller: 'OnlySeller' })) })
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('UniqueMageblood'))
  const panel = overlay.widget('price-check')
  const warn = panel.locator('[data-listing-warnings]')
  await expect(warn).toContainText(/⚑ .*one (or two )?sellers?/, SLOW)
  await noPriceRow(panel)
  expect(overlay.errors).toEqual([])
})
