// The price check's title bar and chip row (Guy, 16 Dec 2026):
// - the league sits in the middle of the bar, however wide the side buttons are;
// - the divine rate reads "<divine> = N<unit>" in the player's unit in both games (pick 5 A,
//   2026-12-20): hover shows a 0.1–0.9 div ladder in the app's card, right-click the unit menu,
//   a click changes nothing;
// - a caption over the corrupted and rarity chips says what their "Not" and "Any" are about;
// - the loot filter's chip reads "Filter: ✓" or "Filter: ✗".
// PoE 1 and PoE 2.
import type { Locator } from '@playwright/test'
import { test, expect } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'
import { openEditor } from './loot-filter-kit'

test.describe.configure({ mode: 'parallel' })

const SLOW = { timeout: 20_000 }

// The title's middle is the bar's middle, to a pixel or two.
async function titleCentred (win: Locator) {
  const bar = (await win.locator('[data-price-title]').boundingBox())!
  const title = (await win.locator('[data-price-title-text]').boundingBox())!
  expect(Math.abs((title.x + title.width / 2) - (bar.x + bar.width / 2))).toBeLessThanOrEqual(2)
}

const caption = (chip: Locator) => chip.evaluate(el => getComputedStyle(el, '::before').content)

// The caption sits above its chip, inside the chip row, not over the item's name.
async function captionFits (panel: Locator, chip: Locator) {
  const name = (await panel.locator('.filter-name-line1').boundingBox())!
  const box = (await chip.boundingBox())!
  const capTop = await chip.evaluate(el => {
    const r = el.getBoundingClientRect()
    const cs = getComputedStyle(el, '::before')
    return r.top - parseFloat(cs.fontSize) - 2
  })
  expect(capTop).toBeGreaterThanOrEqual(name.y + name.height - 1)
  expect(box.y).toBeGreaterThan(capTop)
  await captionInsideChip(chip)
}

// The caption is no wider than its chip, so it never runs into the next chip's
// ("CORRUPTEDRARITY" over a short "Not", Guy 16 Dec).
async function captionInsideChip (chip: Locator) {
  const { cap, chipWidth } = await chip.evaluate(el => {
    const cs = getComputedStyle(el, '::before')
    const probe = document.createElement('span')
    probe.textContent = cs.content.replace(/^"|"$/g, '')
    for (const k of ['fontFamily', 'fontSize', 'fontWeight', 'letterSpacing', 'textTransform'] as const) probe.style[k] = cs[k]
    probe.style.position = 'absolute'
    probe.style.whiteSpace = 'nowrap'
    document.body.append(probe)
    const cap = probe.getBoundingClientRect().width
    probe.remove()
    return { cap, chipWidth: el.getBoundingClientRect().width }
  })
  expect(cap).toBeGreaterThan(10)
  expect(cap).toBeLessThanOrEqual(chipWidth + 0.5)
}

// The chip grows to its caption, whatever the font: Windows draws the caption wider than CI's
// Linux fonts do, so a long caption stands in for it. Centred over the chip, and clear of the next.
async function chipHoldsLongCaption (chip: Locator) {
  const before = (await chip.boundingBox())!.width
  await chip.evaluate(el => el.setAttribute('data-caption', 'Corrupted corrupted'))
  await captionInsideChip(chip)
  const r = await chip.evaluate(el => {
    const cs = getComputedStyle(el, '::before')
    return { justify: cs.justifySelf, width: el.getBoundingClientRect().width }
  })
  expect(r.justify).toBe('center')
  expect(r.width).toBeGreaterThan(before)
  await chip.evaluate(el => el.setAttribute('data-caption', 'Corrupted'))
}

test('PoE 1: the league is in the middle of the bar, and captions name the corrupted and rarity chips', async ({ overlay }) => {
  await overlay.boot()
  await overlay.copyItem('items/rare-body-armour-es.txt')
  const win = overlay.page.locator('#price-window')
  const panel = overlay.widget('price-check')
  const corrupted = panel.locator('[data-corrupted-chip]')
  const rarity = panel.locator('[data-rarity-chip]')
  await expect(rarity).toBeVisible(SLOW)
  await titleCentred(win)
  expect(await caption(corrupted)).toBe('"Corrupted"')
  expect(await caption(rarity)).toBe('"Rarity"')
  await captionFits(panel, corrupted)
  await captionFits(panel, rarity)
  await chipHoldsLongCaption(corrupted)
  // PoE 1's rate reads in chaos, with the orb and no swap arrows.
  const rate = win.getByTestId('price-window-div-rate')
  if (await rate.count()) {
    await expect(rate).toHaveText(/^=[\d,]+ c$/)
    await expect(rate.locator('img[alt="Divine Orb"]')).toBeVisible()
    // Hover: the ladder in the app's card; the bar doesn't move.
    const bar = await win.locator('[data-price-title]').boundingBox()
    await rate.hover()
    const card = overlay.page.getByTestId('price-window-div-ladder')
    await expect(card.locator('tr')).toHaveCount(6)
    await expect(card.locator('tr').first()).toHaveText(/^0\.1\s*→\s*[\d.,]+ c$/)
    await expect(card).toContainText('From poe.ninja')
    expect(await win.locator('[data-price-title]').boundingBox()).toEqual(bar)
    await overlay.snap('price check header poe1 divine ladder')
    await win.locator('[data-price-title-text]').hover()
    await expect(card).toHaveCount(0)
  }
  await expect(win.locator('[data-price-title] .fa-exchange-alt')).toHaveCount(0)
  await overlay.snap('price check header poe1')
})

test('PoE 2: the divine rate is an orb and its exalts, a click changes nothing, right-click switches the unit, and the league stays centred', async ({ overlay }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League })
  await overlay.copyItem(poe2Item('RareFlail'))
  const win = overlay.page.locator('#price-window')
  const panel = overlay.widget('price-check')
  const rate = win.getByTestId('price-window-div-rate')
  await expect(rate).toHaveText('=404 ex', SLOW)
  await expect(rate.locator('img[alt="Divine Orb"]')).toBeVisible()
  await expect(rate).not.toHaveAttribute('title', /.*/)
  await expect(win.locator('[data-price-title] .fa-exchange-alt')).toHaveCount(0)
  await titleCentred(win)
  await overlay.snap('price check header poe2 exalts')

  // Hover: a 0.1–0.9 div ladder in exalts, floating (the bar doesn't move).
  const bar = await win.locator('[data-price-title]').boundingBox()
  await rate.hover()
  const card = overlay.page.getByTestId('price-window-div-ladder')
  await expect(card.locator('tr')).toHaveCount(6)
  await expect(card.locator('tr').first()).toHaveText(/^0\.1\s*→\s*40 ex$/)
  await expect(card).toContainText('From poe.ninja')
  expect(await win.locator('[data-price-title]').boundingBox()).toEqual(bar)
  await overlay.snap('price check header poe2 divine ladder')

  // A click no longer flips it to chaos.
  await rate.click()
  await expect(rate).toHaveText('=404 ex')
  await titleCentred(win)

  const corrupted = panel.locator('[data-corrupted-chip]')
  await expect(corrupted).toBeVisible()
  expect(await caption(corrupted)).toBe('"Corrupted"')
  await captionFits(panel, corrupted)
  await chipHoldsLongCaption(corrupted)

  // Right-click: the unit menu every price has; Chaos switches the chip (and every price).
  await rate.click({ button: 'right' })
  const sw = overlay.page.getByRole('menu').locator('[data-menu-switch]')
  await expect(sw.getByRole('menuitemradio')).toHaveText(['Exalted', 'Chaos', 'Divines'])
  await expect(sw.getByRole('menuitemradio', { name: 'Exalted' })).toHaveAttribute('aria-checked', 'true')
  await sw.getByRole('menuitemradio', { name: 'Chaos' }).click()
  await expect(rate).toHaveText(/^=[\d.]+ c$/)
  await overlay.snap('price check header poe2 chaos')
  // Divines keeps the chip in exalts (a divine in divines says nothing).
  await sw.getByRole('menuitemradio', { name: 'Divines' }).click()
  await expect(rate).toHaveText('=404 ex')
})

test('PoE 2: the loot filter chip reads Filter: ✓ or Filter: ✗, and opens its menu', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.boot({
    game: 'poe2',
    patch: poe2League,
    widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F' }]
  })
  // The editor loads our own PoE 2 filter, which the price check's chip reads.
  await openEditor(overlay, fakeApp)
  await expect(overlay.page.getByRole('tab', { name: 'Gear' })).toBeVisible({ timeout: 30_000 })
  fakeApp.focusGame(true)
  // Gear: a rare matched by a gear rule the chip can open (a currency rule of the app's own shows no chip).
  await overlay.copyItem(poe2Item('RareFlail'))
  const panel = overlay.widget('price-check')
  // PoE 2's price check uses the same chip as PoE 1's, on our own PoE 2 filter.
  const chip = panel.locator('[data-filter-verdict]')
  await expect(chip).toHaveText(/^Filter: [✓✗]$/, { timeout: 30_000 })
  const shown = (await chip.textContent())!.includes('✓')
  await expect(chip).toHaveAttribute('aria-label', shown ? 'Loot filter: go to rule or hide it' : 'Loot filter: go to rule or show it')
  await expect(chip).toHaveAttribute('title', shown ? /^Your filter shows this: / : /^Hidden by /)
  // The mark is in colour: green for shown, red for hidden.
  const colour = await chip.locator('b').evaluate(el => getComputedStyle(el).color)
  const [r, g] = colour.match(/\d+/g)!.map(Number)
  expect(shown ? g > r : r > g).toBe(true)
  await expect(panel.getByText('Shown', { exact: true })).toHaveCount(0)
  // The chip itself opens the menu.
  await chip.click()
  await expect(overlay.page.getByRole('menuitem', { name: 'Go to rule' })).toBeVisible()
  await overlay.snap('price check filter chip poe2')
})
