// The loot filter editor on our own filter, saved into a temp filter folder.
// The price check side of the filter, profiles, Base ranks, Currency and Rare weights, the Loot legend.
import fs from 'fs'
import path from 'path'
import type { Locator } from '@playwright/test'
import { test, expect, tempDir } from './harness'
import { filterFolder, lootFilter, openEditor, openLootRow, UNIQUES_HIDDEN } from './loot-filter-kit'
import { poe2League, routePoe2 } from './poe2-world'

// Each test boots its own overlay: the file's tests can spread over workers.
test.describe.configure({ mode: 'parallel' })

// The price check's filter chip: its menu goes to the rule. It reads
// "Filter: ✗" or "Filter: ✓".
for (const hidden of [true, false]) {
  test(`price check: ${hidden ? 'a hidden' : 'a shown'} item's filter chip says so and goes to its rule`, async ({ overlay }) => {
    test.slow()
    const folder = filterFolder()
    await overlay.boot({ widgets: [{ ...lootFilter(folder), reloadWhenSafe: false, edits: hidden ? UNIQUES_HIDDEN : [] }] })
    const page = overlay.page
    await overlay.copyItem('items/unique-kaoms-heart.txt')
    const chip = overlay.widget('price-check').getByRole('button', { name: 'Loot filter: go to rule' })
    await expect(chip).toHaveText(hidden ? 'Filter: ✗' : 'Filter: ✓')

    // Hover: says which rule it is, and nothing is changed by looking.
    await expect(chip).toHaveAttribute('title', hidden ? 'Hidden by Everything else › Uniques.' : 'Your filter shows this: Everything else › Uniques.')
    await chip.hover()
    await overlay.snap(`filter chip, ${hidden ? 'hidden' : 'shown'} item`)

    // Clicking it only opens the menu: the filter is untouched.
    await chip.click()
    await page.getByRole('menuitem', { name: 'Go to rule' }).click()
    const editor = overlay.widget('woke-loot-filter')
    await expect(editor.getByRole('tab', { name: /^Loot/ })).toHaveAttribute('aria-selected', 'true')
    await overlay.snap('filter chip, Go to rule opened the editor')
    expect(fs.existsSync(path.join(folder, 'NeverSink (woke).filter'))).toBe(false)
  })
}


test('price check: a unique\'s side list shows its drop tier and filter tier in the label\'s look, and opens to its rule', async ({ overlay }) => {
  test.slow()
  const folder = filterFolder()
  await overlay.boot({ widgets: [{ ...lootFilter(folder), reloadWhenSafe: false }] })
  await overlay.copyItem('items/unique-kaoms-heart.txt')
  const pc = overlay.widget('price-check')
  const head = pc.locator('[data-unique-tier-head]')
  await expect(head).toBeVisible()
  await expect(head).toContainText('Tier')
  await expect(head.locator('[data-drop-tier]')).toHaveText('T2')
  await expect(head.locator('[data-filter-tier-chip]')).toContainText('Everything else')
  if (await head.getAttribute('aria-expanded') !== 'true') await head.click()
  const body = pc.locator('[data-unique-tier]')
  await expect(body.locator('[data-drop-tier-note]')).toContainText('Very rare drop')
  await expect(body).toContainText('Uniques')
  await expect(body.getByRole('button', { name: 'Go to rule ›' })).toBeVisible()
  await overlay.snap('unique filter tier, open')
  // A click folds it.
  await head.click()
  await expect(body).toHaveCount(0)
})


test('sharing: a code holds the whole filter; an older code with one part changes only that part', async ({ overlay, fakeApp }) => {
  const folder = tempDir('woke-filters-')
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { currency: { on: true, items: { 'Chaos Orb': { step: 5 } } } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  const box = page.locator('[data-share-box]')
  const openShare = async (item: string | RegExp) => {
    await page.locator('[data-profile-chip]').click()
    await page.getByRole('menuitem', { name: item }).click()
    await expect(box).toBeVisible()
  }
  await openShare(/^Share/)
  await expect(box.getByRole('checkbox')).toHaveCount(0)
  await expect(box.getByRole('button', { name: 'Copy code' })).toBeEnabled()
  await overlay.snap('share box')
  await box.getByRole('button', { name: 'Close' }).click()

  // A Cards-only code, as the app made them before.
  const old = { v: 2, game: 'poe1', edits: [], rules: [], parts: ['cards'], name: 'Card farm', itemCats: { 'The Doctor': 'carduniq' }, presets: { currency: { on: true, items: { 'The Doctor': { step: 2 } } } } }
  await openShare(/^Import a shared filter/)
  await box.getByRole('textbox', { name: 'Share code' }).fill(`WOKEF0.${Buffer.from(JSON.stringify(old)).toString('base64url')}`)
  await box.getByRole('button', { name: 'Read' }).click()
  await expect(box.locator('[data-share-holds]')).toContainText('only part of a filter: Cards.')
  await overlay.snap('import an older code with one part')
  await box.getByRole('button', { name: /^Into/ }).click()
  await expect(box).toHaveCount(0)
  await page.getByRole('tab', { name: /^Loot/ }).click()
  await page.locator('[data-loot-class="currency"]').click()
  await expect(page.locator('[data-currency-cat="orbs"]')).toContainText('1 custom')
  await page.locator('[data-loot-class="cards"]').click()
  await expect(page.locator('[data-currency-cat="carduniq"]')).toContainText('1 custom')
})

test('profiles: copy the filter as a named profile that saves to its own file, and switch back', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  // One chip in the title bar: the profile in use, and a menu.
  const chip = page.locator('[data-profile-chip]')
  await expect(chip).toHaveText(/NeverSink/, { timeout: 20_000 })
  await chip.click()
  await expect(page.getByText('Copy of “NeverSink”')).toBeVisible()
  // The menu fades in.
  await page.waitForTimeout(600)
  await overlay.snap('new profile menu')
  await page.getByText('Copy of “NeverSink”').click()
  const name = page.getByLabel('Name of the new profile')
  await name.fill('Bossing')
  await overlay.snap('naming a new profile')
  await page.getByRole('button', { name: 'Add', exact: true }).click()
  await expect(chip).toHaveText(/Bossing/, { timeout: 20_000 })
  await expect.poll(() => fs.existsSync(path.join(folder, 'Bossing (woke).filter')), { timeout: 20_000 }).toBe(true)
  await overlay.snap('switched to Bossing')
  await chip.click()
  await expect(page.getByText('Rename “Bossing”')).toBeVisible()
  await page.waitForTimeout(600)
  await overlay.snap('profile menu')
  await page.getByText('NeverSink', { exact: true }).click()
  await expect(chip).toHaveText(/NeverSink/, { timeout: 20_000 })
  await expect.poll(() => fs.existsSync(path.join(folder, 'NeverSink (woke).filter')), { timeout: 20_000 }).toBe(true)
})


test('Base ranks: the paper doll, rank filters, bulk picks, keys, a drag and families', async ({ overlay, fakeApp }) => {
  const folder = tempDir('woke-filters-')
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  // Base ranks is a section of the Gear tab.
  await page.getByRole('tab', { name: /^Gear/ }).click()
  await page.locator('[data-equip-class="ranks"]').click()
  const ranks = page.locator('[data-base-ranks]')
  await expect(ranks.locator('[data-group="helm"]')).toBeVisible()
  await overlay.snap('base ranks, all gear')
  const legend = (k: string) => ranks.locator(`[data-lane="${k}"]`)
  const rows = ranks.locator('[data-base-rows] [data-base]')
  const row = (name: string) => ranks.locator(`[data-base-rows] [data-base="${name}"]`)

  // All weapons, only the unranked ones: rank one to Rank 1 and it leaves the list.
  await ranks.locator('[data-doll-slot="weapon"]').click()
  await legend('none').click()
  await expect(legend('none')).toHaveAttribute('aria-pressed', 'true')
  const one = (await rows.first().getAttribute('data-base'))!
  await row(one).getByRole('button', { name: `${one} to Rank 1` }).click()
  await expect(row(one)).toHaveCount(0)
  await legend('r1').click()
  await expect(row(one)).toHaveAttribute('data-lane-now', 'r1')
  await overlay.snap('a weapon ranked 1, Rank 1 shown')

  // Rank 2 weapons: pick a run with shift, X sends them to Never.
  await legend('r2').click()
  const names = await rows.evaluateAll(els => els.slice(0, 3).map(e => (e as HTMLElement).dataset.base!))
  await row(names[0]).locator('img').click()
  await row(names[2]).locator('img').click({ modifiers: ['Shift'] })
  await expect(ranks.locator('[data-base-bulk]')).toContainText('3 picked')
  await overlay.snap('three weapons picked')
  await page.keyboard.press('KeyX')
  await expect(ranks.locator('[data-base-bulk]')).toHaveCount(0)
  await legend('never').click()
  for (const n of names) await expect(row(n)).toHaveAttribute('data-lane-now', 'never')

  // A drag onto a rank in the legend.
  await row(names[0]).dragTo(legend('r3'))
  await legend('r3').click()
  await expect(row(names[0])).toHaveAttribute('data-lane-now', 'r3')

  // Amulets: Talismans fold into one row whose ranks set them all.
  await ranks.locator('[data-doll-slot="amulet"]').click()
  await legend('r3').click()
  const talismans = ranks.locator('[data-family="talisman"]')
  await expect(talismans.first()).toBeVisible()
  await talismans.first().getByRole('button', { name: 'Talismans to Exotic', exact: true }).click()
  await legend('exotic').click()
  await expect(talismans).toBeVisible()
  await talismans.click()
  await expect(talismans).toHaveAttribute('aria-expanded', 'true')
  await overlay.snap('talismans moved to Exotic, opened')
})


test('Alt + F on currency: shown or hidden, why, its price, and a key per step', async ({ overlay, fakeApp }) => {
  const folder = tempDir('woke-filters-')
  await overlay.boot({ widgets: [{ ...lootFilter(folder, 3), presets: { currency: { on: true } } }] })
  const page = overlay.page
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/currency-chaos.txt', 'Alt + F')
  const card = page.locator('[data-altf-card="Chaos Orb"]')
  await expect(card).toBeVisible()
  const verdict = card.locator('[data-altf-verdict]')
  const key = (k: string) => card.locator(`[data-card-key="${k}"]`)
  await expect(verdict).toContainText('Shows')
  await expect(card.locator('[data-altf-why]')).toContainText('Set by All loot')
  await expect(card.locator('[data-altf-price]')).toContainText('12 of them')
  await expect(card.locator('[data-card-auto]')).toHaveAttribute('aria-pressed', 'true')
  // The footer has no Open editor or Reload now: Go to rule and Save + reload do those.
  await expect(page.getByRole('button', { name: 'Open editor' })).toHaveCount(0)
  await expect(page.getByRole('button', { name: 'Reload now' })).toHaveCount(0)
  await overlay.snap('alt f card, currency')
  for (const [k, name] of [['1', 'Small'], ['2', 'Normal'], ['3', 'Decent'], ['4', 'Big'], ['5', 'Tink']]) {
    await key(k).click()
    await expect(verdict).toHaveText(`Shows · ${name}`)
    await expect(key(k)).toHaveAttribute('aria-pressed', 'true')
  }
  // By keyboard: 0 hides it, and the footer names the change.
  await page.keyboard.press('0')
  await expect(verdict).toHaveText('Hidden')
  await expect(card.locator('[data-altf-why]')).toContainText('Always hide')
  await expect(page.locator('[data-filter-card-status]')).toContainText('Unsaved ·')
  await expect(page.locator('[data-filter-card-status]')).toHaveAttribute('title', /Chaos Orb: Always hide/)
  await overlay.snap('alt f card, hidden')
  // Ctrl + Z takes the last one back.
  await page.keyboard.press('Control+z')
  await expect(verdict).not.toHaveText('Hidden')
  // Back to its price: nothing left to undo.
  await card.locator('[data-card-auto]').click()
  await expect(card.locator('[data-card-auto]')).toHaveAttribute('aria-pressed', 'true')
  await expect(page.locator('[data-filter-card-undo]')).toHaveCount(0)
  await expect(page.locator('[data-filter-card-status]')).not.toContainText('Unsaved ·')
})


// What the Alt + F card doesn't do is on the item's row, one click away.
test('Go to rule opens the row: the rule path picks the level, Show it, a typed price, the ruler and a needle you drag for the bias', async ({ overlay, fakeApp }) => {
  test.slow()
  const folder = tempDir('woke-filters-')
  await overlay.boot({ widgets: [{ ...lootFilter(folder, 3), presets: { currency: { on: true } } }] })
  const page = overlay.page
  const card = await openLootRow(overlay, fakeApp, 'items/currency-chaos.txt')
  // The rule path (Loot › Orbs › Chaos Orb) is the level switch.
  await expect(card.locator('[data-currency-card-level="sec"]')).toHaveText('Orbs')
  await expect(card.locator('[data-currency-card-level="item"]')).toHaveAttribute('aria-pressed', 'true')
  await expect(card.locator('[data-currency-card-now]')).toContainText('Shows')
  // Each part of the label named, only on hover of the label or its answer
  // (Guy 2026-11-29 idea 9; 2026-11-30: never always shown).
  await expect(card.locator('[data-label-parts]')).toBeHidden()
  await card.locator('[data-currency-card-head]').hover()
  await expect(card.locator('[data-label-parts] [data-label-part="edge"]')).toBeVisible()
  await page.mouse.move(0, 0)
  await expect(card.locator('[data-label-parts]')).toBeHidden()
  for (const n of ['Small', 'Normal', 'Decent', 'Big', 'Tink']) await expect(card.locator('[data-currency-card-ruler]')).toContainText(n)
  // The bright needle is a full stack, a faint one marks one of it. Each needle: the
  // item's icon and the count, the chaos icon and the price.
  await expect(card.locator('[data-ruler-needle="dim"]')).toHaveCount(1)
  await expect(card.locator('[data-ruler-needle-tag="dim"] [data-needle-count]')).toHaveText('1')
  await expect(card.locator('[data-ruler-needle-tag="main"] [data-needle-count]')).toHaveText('20')
  await expect(card.locator('[data-ruler-needle-tag="main"] [data-needle-price]')).toHaveText(/^[\d.]+k?$/)
  // A drag from the faint needle: it follows the pointer and the bright one
  // moves with it by the same step, never jumping to the pointer.
  const dimN = card.locator('[data-ruler-needle="dim"]')
  const mainN = card.locator('[data-ruler-needle="main"]')
  const cx = async (l: Locator) => { const b = (await l.boundingBox())!; return b.x + b.width / 2 }
  // The page scrolls to the row and the needles slide: wait till they're still.
  await overlay.motionDone()
  await expect.poll(async () => { const a = await cx(dimN); await page.waitForTimeout(80); return Math.abs(await cx(dimN) - a) }).toBeLessThan(0.5)
  const d0 = await cx(dimN)
  const m0 = await cx(mainN)
  const dy = (await dimN.boundingBox())!.y + 4
  await page.mouse.move(d0, dy)
  await page.mouse.down()
  await page.mouse.move(d0 + 30, dy, { steps: 5 })
  await expect.poll(async () => Math.abs(await cx(dimN) - (d0 + 30))).toBeLessThan(12)
  await expect.poll(async () => await cx(mainN) - m0).toBeGreaterThan(10)
  expect(Math.abs(await cx(mainN) - (d0 + 30))).toBeGreaterThan(25)
  await overlay.snap('loot row, dragging the faint needle')
  await page.mouse.up()
  await card.locator('[data-currency-card-bias-reset]').click()
  await expect(card.locator('[data-currency-card-pct]')).toHaveText('100%')
  await overlay.snap('loot row, opened')
  // The flags: a stack floor from a menu, and the palette opens the look box in place.
  await card.locator('[data-currency-card-floor-flag]').click()
  await page.getByRole('menuitemcheckbox', { name: '5+' }).click()
  await expect(card.locator('[data-currency-card-floor-flag]')).toHaveText('5+')
  await expect(card.locator('[data-currency-card-floor-flag]')).toHaveAttribute('aria-pressed', 'true')
  await card.locator('[data-currency-card-floor-flag]').click()
  await page.getByRole('menuitemcheckbox', { name: 'Off' }).click()
  await expect(card.locator('[data-currency-card-floor-flag]')).toHaveAttribute('aria-pressed', 'false')
  await card.locator('[data-currency-card-look]').click()
  const lookBox = card.locator('[data-look-box]')
  await expect(lookBox).toBeVisible()
  await expect(lookBox.locator('[data-look-box-reset]')).toBeDisabled()
  await lookBox.locator('[data-look-box-size]').fill('24')
  await expect(lookBox.locator('[data-look-box-reset]')).toBeEnabled()
  await overlay.snap('currency card, look box')
  await lookBox.locator('[data-look-box-reset]').click()
  await expect(lookBox.locator('[data-look-box-reset]')).toBeDisabled()
  await card.locator('[data-currency-card-look]').click()
  await expect(lookBox).toHaveCount(0)
  // The row glides shut where the look box was: measure once it rests.
  await overlay.motionDone()
  // Dragging the needle sets this item's bias, applied on release.
  const bar = card.locator('[data-currency-card-bar]')
  const box = (await bar.boundingBox())!
  await page.mouse.move(box.x + box.width * 0.5, box.y + box.height / 2)
  await page.mouse.down()
  await page.mouse.move(box.x + box.width * 0.95, box.y + box.height / 2, { steps: 4 })
  await page.mouse.up()
  await expect(card.locator('[data-currency-card-pct]')).not.toHaveText('100%')
  await expect(card.locator('[data-currency-card-verdict]')).toHaveAttribute('data-decides', /^Chaos Orb \(/)
  // A dashed mark keeps the 100% spot.
  await expect(card.locator('[data-ruler-ghost]')).toHaveCount(1)
  await overlay.snap('loot row, price bias')
  await card.locator('[data-currency-card-bias-reset]').click()
  await expect(card.locator('[data-currency-card-pct]')).toHaveText('100%')
  await expect(card.locator('[data-ruler-ghost]')).toHaveCount(0)
  // A typed price, at the price.
  await card.locator('[data-currency-card-price-edit]').click()
  await card.locator('[data-currency-card-price-in]').fill('500')
  await card.locator('[data-currency-card-price-in]').press('Enter')
  await expect(card.locator('[data-currency-card-price]')).toContainText('yours')
  await expect(card.locator('[data-currency-card-now]')).toContainText('Tink')
  await card.locator('[data-currency-card-price-reset]').click()
  await expect(card.locator('[data-currency-card-price]')).not.toContainText('yours')
  // Show it is one dropdown chip.
  const chip = card.locator('[data-currency-card-mode] button')
  const showIt = async (name: RegExp) => {
    await chip.click()
    await page.getByRole('menuitemradio', { name }).click()
  }
  await expect(chip).toContainText('By price estimate')
  // Always hide, just this item.
  await showIt(/^Always hide/)
  await expect(card.locator('[data-currency-card-now]')).toContainText('Hidden')
  await expect(card.locator('[data-currency-card-verdict]')).toHaveAttribute('data-why', 'Always hide')
  await showIt(/^By price estimate/)
  // Up a level: Always hide every Orb; the item follows it until set.
  await card.locator('[data-currency-card-level="sec"]').click()
  await showIt(/^Always hide/)
  await expect(card.locator('[data-currency-card-verdict]')).toHaveAttribute('data-why', 'Orbs: Always hide')
  await card.locator('[data-currency-card-level="item"]').click()
  await expect(chip).toContainText('Always hide')
  await showIt(/^Always show(?! ·)/)
  await expect(card.locator('[data-currency-card-now]')).not.toContainText('Hidden')
  await overlay.snap('loot row, section off, item always')
  // Always show at a step you pick, from the same chip.
  await showIt(/^Always show · Big/)
  await expect(card.locator('[data-currency-card-now]')).toContainText('Big')
  await expect(chip).toContainText('Always show · Big')
  await expect(card.locator('[data-currency-card-mode]')).toHaveAttribute('data-currency-card-at', '4')
  // The editor's footer offers the last change's Undo.
  await page.locator('[data-filter-undo]').click()
  await expect(chip).not.toContainText('Always show · Big')
})


// With its section on Always show, picking By price estimate on the item did
// nothing (the item had no way to say "by price" over its section). It now
// sets the item to go by its price.
test('Currency weights: By price estimate on an item beats the section Always show', async ({ overlay, fakeApp }) => {
  const folder = tempDir('woke-filters-')
  await overlay.boot({ widgets: [{ ...lootFilter(folder, 3), presets: { currency: { on: true, catMode: { orbs: 'always' } } } }] })
  const page = overlay.page
  const card = await openLootRow(overlay, fakeApp, 'items/currency-chaos.txt')
  const chip = card.locator('[data-currency-card-mode] button')
  await expect(chip).toContainText('Always show')
  await chip.click()
  await page.getByRole('menuitemradio', { name: /^By price estimate/ }).click()
  await expect(chip).toContainText('By price estimate')
  // The section still says Always show.
  await card.locator('[data-currency-card-level="sec"]').click()
  await expect(chip).toContainText('Always show')
})


// Full section looks: with the rule path on the section, the palette edits
// the section's look in place, for every item in it.
test('Currency weights: the look box on a section edits the section look', async ({ overlay, fakeApp }) => {
  const folder = tempDir('woke-filters-')
  await overlay.boot({ widgets: [{ ...lootFilter(folder, 3), presets: { currency: { on: true } } }] })
  const card = await openLootRow(overlay, fakeApp, 'items/currency-chaos.txt')
  await card.locator('[data-currency-card-level="sec"]').click()
  await card.locator('[data-currency-card-look]').click()
  const box = card.locator('[data-currency-card-sec-look]')
  await expect(box).toBeVisible()
  await expect(box).toContainText('every item in Orbs')
  await box.locator('[data-look-box-size]').fill('24')
  await expect(box.locator('[data-look-box-reset]')).toBeEnabled()
  await expect(card.locator('[data-currency-card-look]')).toHaveClass(/flagOn/)
  await overlay.snap('section look box')
  await box.locator('[data-look-box-reset]').click()
  await expect(box.locator('[data-look-box-reset]')).toBeDisabled()
})


// Guy 2026-11-30 ("buggy as hell"): every step in exactly one tile, the tiles
// edge to edge with no gaps or overlaps, no name cut off, one price box per handle.
async function expectTiled (ruler: Locator) {
  const r = await ruler.evaluate(el => {
    const box = (e: Element) => { const b = e.getBoundingClientRect(); return { l: b.left, r: b.right } }
    const tiles = [...el.querySelectorAll<HTMLElement>('[data-ruler-tile]')].map(t => ({ step: Number(t.dataset.rulerTile), ...box(t) })).sort((a, b) => a.l - b.l)
    const tags = [...el.querySelectorAll<HTMLElement>('[data-ruler-name]')].map(n => {
      const tag = n.closest<HTMLElement>('[class*="tag"]') ?? n
      return { ...box(tag), clipped: n.getBoundingClientRect().right > tag.getBoundingClientRect().right + 1 }
    }).sort((a, b) => a.l - b.l)
    const prices = [...el.querySelectorAll<HTMLElement>('[data-ruler-price]')].map(box).sort((a, b) => a.l - b.l)
    return { tiles, tags, prices, handles: el.querySelectorAll('[data-ruler-handle]').length }
  })
  // Each step once on the track, edge to edge.
  expect(r.tiles.map(t => t.step).sort()).toEqual([0, 1, 2, 3, 4, 5])
  for (let i = 1; i < r.tiles.length; i++) expect(Math.abs(r.tiles[i].l - r.tiles[i - 1].r)).toBeLessThan(1.5)
  // Six tags, none on top of another, none cut off.
  expect(r.tags.length).toBe(6)
  for (let i = 1; i < r.tags.length; i++) expect(r.tags[i].l).toBeGreaterThanOrEqual(r.tags[i - 1].r - 1)
  expect(r.tags.filter(t => t.clipped)).toEqual([])
  // A price per join, none on top of another; a handle on each that shows.
  expect(r.prices.length).toBeGreaterThanOrEqual(r.handles)
  for (let i = 1; i < r.prices.length; i++) expect(r.prices[i].l).toBeGreaterThanOrEqual(r.prices[i - 1].r - 1)
}

// At Uber plus the All loot ruler showed Faint | Decent | Big | Tink:
// Strictness's line rose past Small's and Normal's prices and they had no
// width. Each now keeps its own slot, greyed, and its on/off dot turns it back
// on (this ruler's line goes down to it); off again is Strictness.
test('Currency weights: at Uber plus, Small and Normal stay on the ruler and turn back on', async ({ overlay, fakeApp }) => {
  const folder = tempDir('woke-filters-')
  await overlay.boot({ widgets: [{ ...lootFilter(folder, 6), presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^Loot/ }).click()
  const ruler = page.locator('[data-currency-ruler]').first()
  await expect(ruler.locator('[data-currency-step-squeezed="1"]')).toBeVisible()
  await expect(ruler.locator('[data-currency-step-squeezed="2"]')).toBeVisible()
  // The on/off is an eye, crossed when off; its hover names the level.
  await expect(ruler.locator('[data-currency-step-squeezed="2"] [role="switch"]')).toHaveAttribute('title', 'Normal: off at Uber plus · click to turn on')
  await expect(ruler.locator('[data-currency-step-squeezed="2"] .fa-eye-slash')).toHaveCount(1)
  await expect(ruler.locator('[data-currency-step-dot="4"] .fa-eye')).toHaveCount(1)
  await expectTiled(ruler)
  // Faint's zone and the squeezed steps are hatched on the track, each
  // squeezed step over its own colour (distinct even when hidden).
  const hatch = (sel: string) => ruler.locator(sel).evaluate(el => getComputedStyle(el).backgroundImage)
  for (const k of [0, 1, 2]) expect(await hatch(`[data-ruler-tile="${k}"]`)).toContain('repeating-linear-gradient')
  expect(await hatch('[data-ruler-tile="1"]')).not.toBe(await hatch('[data-ruler-tile="2"]'))
  expect(await hatch('[data-ruler-tile="0"]')).not.toBe(await hatch('[data-ruler-tile="2"]'))
  // Their tags: the normal label, struck through and faded.
  await expect(ruler.locator('[data-currency-step-squeezed="2"]')).toHaveCSS('text-decoration-line', 'line-through')
  await overlay.snap('uber plus ruler, small and normal squeezed')
  // A drag sticks (it snapped back): Big's handle, dropped a third of the
  // way to Tink, stays there and saves its price.
  const big = ruler.locator('[data-ruler-handle="3"]')
  const bigPrice = ruler.getByRole('spinbutton', { name: /Big from this many chaos$/ })
  const before = await bigPrice.inputValue()
  const hb = (await big.boundingBox())!
  const tink = (await ruler.locator('[data-ruler-tile="5"]').boundingBox())!
  const from = hb.x + hb.width / 2
  const to = from + (tink.x - from) / 3
  await page.mouse.move(from, hb.y + hb.height / 2)
  await page.mouse.down()
  await page.mouse.move(to, hb.y + hb.height / 2, { steps: 6 })
  await page.mouse.up()
  await expect(bigPrice).not.toHaveValue(before)
  await expect.poll(async () => { const b = (await big.boundingBox())!; return Math.abs(b.x + b.width / 2 - to) }).toBeLessThan(12)
  await expectTiled(ruler)
  await ruler.locator('[data-currency-step-squeezed="2"] [role="switch"]').click()
  await expect(ruler.locator('[data-currency-step-squeezed="2"]')).toHaveCount(0)
  const dot = ruler.locator('[data-currency-step-dot="2"]')
  await expect(dot).toHaveAttribute('title', /on · click to turn off/)
  await expectTiled(ruler)
  await overlay.snap('uber plus ruler, normal turned on')
  await dot.click()
  await expect(ruler.locator('[data-currency-step-squeezed="2"]')).toBeVisible()
})


test('Currency weights: Go to rule on an Alt + F card opens that item on its own Loot page', async ({ overlay, fakeApp }) => {
  test.slow()
  const folder = tempDir('woke-filters-')
  await overlay.boot({ widgets: [{ ...lootFilter(folder, 3), presets: { currency: { on: true } } }] })
  const page = overlay.page
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  // A gem opened the Currency page (the Loot tab loads late and its focus was already
  // gone). Currency last: it's the page it opens on anyway.
  for (const [file, cls] of [['items/gem-transfigured.txt', 'gems'], ['items/card-the-doctor.txt', 'cards'], ['items/essence-deafening-misery.txt', 'currency']]) {
    // Back in the game: Alt + F works there, not in the editor.
    fakeApp.focusGame(true)
    await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 10_000 }).toContain('Alt+F')
    await overlay.copyItem(file, 'Alt + F')
    const card = page.locator('[data-altf-card]')
    await expect(card).toBeVisible()
    // A priced item has its row; a section's own rule (Transfigured gems: Always) only its page.
    const row = cls !== 'gems' && await card.getAttribute('data-altf-card')
    await page.locator('[data-altf-goto]').click()
    await expect(page.locator(`[data-loot-class="${cls}"]`)).toHaveAttribute('aria-pressed', 'true')
    if (row) await expect(page.locator(`[data-currency-item="${row}"]`)).toBeInViewport()
    await overlay.snap(`go to rule, ${cls}`)
  }
})


// On a busy PC the card is up before prices are in, and Go to rule then opened
// Currency's first page. It waits for them.
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: Go to rule pressed before prices are in opens the item's row once they are`, async ({ overlay, fakeApp }) => {
    if (game === 'poe2') await routePoe2(overlay)
    let release = () => {}
    const held = new Promise<void>(resolve => { release = resolve })
    await overlay.page.route(game === 'poe2' ? '**/poe2/**/overview*' : '**/dense/overviews*', async route => { await held; await route.fallback() })
    await overlay.boot({ ...(game === 'poe2' ? { game, patch: poe2League } : {}), widgets: [{ ...lootFilter(tempDir('woke-filters-'), 3), presets: { currency: { on: true } } }] })
    await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
    const name = game === 'poe2' ? 'Exalted Orb' : 'Divine Orb'
    await overlay.copyItem(['Item Class: Stackable Currency', 'Rarity: Currency', name, '--------', 'Stack Size: 1/20'].join('\n'), 'Alt + F')
    const button = overlay.page.locator('[data-altf-goto]')
    await button.click()
    await expect(button).toHaveText(/Loading prices/)
    release()
    await expect(overlay.page.locator(`[data-currency-item="${name}"]`)).toBeInViewport()
    expect(overlay.errors).toEqual([])
  })
}

test('Rare weights: Alt + F on an unidentified rare shows its score, and Go to rule the Gear tab', async ({ overlay, fakeApp }) => {
  const folder = tempDir('woke-filters-')
  await overlay.boot({ widgets: [{ ...lootFilter(folder, 3), presets: { weights: { on: true } } }] })
  const page = overlay.page
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/rare-unid-gloves.txt', 'Alt + F')
  const card = page.locator('[data-altf-card]')
  await expect(card.locator('[data-altf-why]')).toContainText(/points, shows from/)
  await expect(card.locator('[data-altf-price]')).toHaveText('No price: scored by its base and mods')
  await expect(card.locator('[data-card-key]')).toHaveCount(5)
  await overlay.snap('score card')
  // 0 hides its base whatever it scores, and the card says so.
  await card.locator('[data-card-key="0"]').click()
  await expect(card.locator('[data-altf-verdict]')).toHaveText('Hidden')
  await expect(card.locator('[data-altf-why]')).toContainText('Always hide')
  await card.locator('[data-card-auto]').click()
  await expect(card.locator('[data-altf-why]')).not.toContainText('Always hide')
  // A step key ranks its base for that step.
  const key = card.locator('[data-card-key]:not([data-card-key="0"])[aria-pressed="false"]:enabled').first()
  const at = await key.getAttribute('data-card-key')
  await key.click()
  await expect(card.locator(`[data-card-key="${at}"]`)).toHaveAttribute('aria-pressed', 'true')
  await expect(page.locator('[data-filter-card-status]')).toContainText('Unsaved ·')
  await page.keyboard.press('Control+z')
  await expect(card.locator(`[data-card-key="${at}"]`)).toHaveAttribute('aria-pressed', 'false')

  // Go to rule opens the Rare weights tab.
  await page.locator('[data-altf-goto]').click()
  await expect(page.locator('[data-gear-preview-tab]')).toContainText(/\d+ of \d+/)
  await expect(page.getByRole('slider', { name: /^Line: / })).toBeVisible()
  // Dragging the line only previews; the setting changes on release.
  const line = page.getByRole('slider', { name: /^Line: / })
  const before = await line.getAttribute('aria-label')
  const box = (await line.boundingBox())!
  // Grabbed by its label: a step's name can sit over the handle's foot.
  await page.mouse.move(box.x + box.width / 2, box.y + 6)
  await page.mouse.down()
  await page.mouse.move(box.x + box.width / 2 + 80, box.y + 6, { steps: 5 })
  await page.mouse.up()
  await expect(line).not.toHaveAttribute('aria-label', before!)
  // One Strictness: the Gear tab has the same slider, and a dragged line is a bias over it.
  const gearStrict = page.locator('[data-gear-strictness]')
  await expect(gearStrict.getByRole('slider', { name: 'Strictness' })).toBeVisible()
  await expect(gearStrict.locator('[data-gear-line-bias]')).toHaveText(/^as Strictness [+-]\d+$/)
  // One screen, the competing marks in one box, the drops in a side panel.
  await expect(page.locator('[data-gear-marks]')).toContainText('Best one counts')
  await page.waitForTimeout(800)
  await overlay.snap('rare weights tab')
  await page.locator('[data-gear-preview-tab]').click()
  await expect(page.locator('[data-gear-preview] [data-drop]').first()).toBeVisible()
  await page.locator('[data-gear-preview] [data-drop]').first().hover()
  await overlay.snap('rare weights tab, drops preview')
  // A test drop's rank chip opens a menu; a stray right-click changes
  // nothing, and the rank changes only once one is picked.
  const chip = page.locator('[data-rank-pick]').first()
  const base = (await chip.getAttribute('title'))!.split(':')[0]
  // Your ranks: a count on Base rank whose hover names them (the list lives on Base ranks).
  const own = page.locator(`[data-weights-own-ranks][title*="${base}"]`)
  await chip.click({ button: 'right' })
  await expect(page.locator('[data-rank-pick-menu]')).toHaveCount(0)
  await expect(own).toHaveCount(0)
  await chip.click()
  const menu = page.locator('[data-rank-pick-menu]')
  await expect(menu.getByRole('menuitemradio')).toHaveCount(7)
  await expect(own).toHaveCount(0)
  await overlay.snap('rare weights tab, rank menu')
  await menu.getByRole('menuitemradio', { name: /Don't care/ }).click()
  await expect(menu).toHaveCount(0)
  await expect(own).toHaveCount(1)
  await page.getByRole('button', { name: /Looks/ }).click()
  await overlay.snap('rare weights tab, looks open')
  // The Legend: every look a rare can get, real bases per rank, and which edge wins.
  await page.getByRole('button', { name: /Legend/ }).click()
  const legend = page.locator('[data-rare-legend]')
  await expect(legend.locator('[data-rare-legend-order]')).toContainText('Drop tier')
  expect(await legend.locator('[role="cell"]').count()).toBeGreaterThan(30)
  await overlay.snap('rare weights tab, legend')
  // Flasks score on the same line: base rank × quality × item level.
  await page.locator('[data-equip-class="flasks"]').click()
  const qs = page.locator('[data-equip-flask="Quicksilver Flask"]')
  await expect(qs).toBeVisible()
  await qs.getByRole('button', { name: /rank:/ }).click()
  await page.getByRole('menuitemradio', { name: /^Don't care/ }).click()
  await expect(qs.getByRole('button', { name: /rank: Don't care/ })).toBeVisible()
  // Flasks in Rare gear's words, every chart cell drawn as its label. A Rank 2
  // flask shows (Small) with no quality or item level.
  const ruby = page.locator('[data-equip-flask="Ruby Flask"]')
  await expect(ruby.locator('[data-flask-cell][data-step="1"]').first()).toBeVisible()
  await expect(page.locator('[data-flask-quality]')).toBeVisible()
  await overlay.snap('equipment tab, flasks')
  // Tinctures: the same table, a row per tincture base, each with its icon.
  await page.locator('[data-equip-class="tinctures"]').click()
  const oak = page.locator('[data-equip-flask="Oakbranch Tincture"]')
  await expect(oak).toBeVisible()
  await expect(oak.getByRole('button', { name: /rank: Rank 2/ })).toBeVisible()
  await overlay.snap('equipment tab, tinctures')
  // Base ranks is Equipment's section while Equipment shows; the top tab goes.
  await page.locator('[data-equip-class="ranks"]').click()
  await expect(page.locator('[data-equip-ranks] [data-lane="r1"]')).toBeVisible()
  await expect(page.getByRole('tab', { name: /Base ranks/ })).toHaveCount(0)
  await overlay.snap('equipment tab, base ranks')
  // Special gear is Rare gear's special cases now: points on the Gear line,
  // a pin and an off switch per row; no page of its own.
  await expect(page.locator('[data-equip-class="special"]')).toHaveCount(0)
  await page.locator('[data-equip-class="rares"]').click()
  const league = page.locator('[data-gear-cases="league"]')
  await expect(league.locator('[data-weight-row="Fractured with a veiled mod"]')).toBeVisible()
  await expect(page.locator('[data-gear-cases="kinds"] [data-weight-row="Trinket"]')).toBeVisible()
  await league.locator('[data-weight-row="Fractured with a veiled mod"] [role="switch"]').click()
  await expect(league.locator('[data-weight-row="Fractured with a veiled mod"]')).toHaveAttribute('data-weight-off', '')
  await overlay.snap('rare gear, special cases')
})


test('Rare weights: an identified rare counts its base rank (Guy, 2026-11-29)', async ({ overlay, fakeApp }) => {
  const folder = tempDir('woke-filters-')
  await overlay.boot({ widgets: [{ ...lootFilter(folder, 3), presets: { weights: { on: true } } }] })
  const page = overlay.page
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/rare-ring.txt', 'Alt + F')
  const card = page.locator('[data-altf-card]')
  const why = card.locator('[data-altf-why]')
  await expect(why).toContainText(/points, shows from/)
  const before = await why.innerText()
  // The loudest step its base can bring it to.
  const key = card.locator('[data-card-key]:not([data-card-key="0"])[aria-pressed="false"]:enabled').last()
  await key.click()
  await expect(why).not.toHaveText(before)
  await overlay.snap('alt f card, identified rare')
})


test('Rare weights: Alt + F on a utility flask scores it the same way', async ({ overlay, fakeApp }) => {
  const folder = tempDir('woke-filters-')
  await overlay.boot({ widgets: [{ ...lootFilter(folder, 3), presets: { weights: { on: true } } }] })
  const page = overlay.page
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/magic-flask.txt', 'Alt + F')
  const card = page.locator('[data-altf-card]')
  await expect(card.locator('[data-altf-why]')).toContainText('quality 20%')
  // A flask has no Always hide of its own.
  await expect(card.locator('[data-card-key="0"]')).toBeDisabled()
  await expect(card.locator('[data-card-auto]')).toHaveText('By score')
  await overlay.snap('flask score card')
})


// The Legend (idea 7): a Loot page header opens every class's looks from
// Small to Tink, and each section header has its strip.
test('Loot legend: the page header opens it, section headers show their ladder', async ({ overlay, fakeApp }) => {
  const folder = tempDir('woke-filters-')
  await overlay.boot({ widgets: [{ ...lootFilter(folder, 3), presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^Loot/ }).click()
  await expect(page.locator('[data-currency-ladder]').first()).toBeVisible()
  // Each part of a section row sits in a fixed column, so the rows line up.
  const lefts = async (sel: string) => await page.locator(`[data-currency-cat] ${sel}`).evaluateAll(els => els.slice(0, 6).map(e => Math.round(e.getBoundingClientRect().left)))
  for (const sel of ['[data-currency-ladder]', '[data-currency-bar]', '[data-loot-section-mode]']) {
    const xs = await lefts(sel)
    expect(xs.length, sel).toBeGreaterThan(3)
    expect(new Set(xs).size, `${sel} at ${xs.join(', ')}`).toBe(1)
  }
  // Icon heads, the words on hover.
  await expect(page.locator('[data-loot-col-head] [aria-label="When they show"]')).toHaveAttribute('title', /^When they show/)
  await expect(page.locator('[data-loot-col-head]')).not.toContainText('Section')
  // The swatches name their steps, and hovering shows each look.
  await expect(page.locator('[data-currency-ladder]').first()).toHaveText('SNDBT')
  await page.locator('[data-currency-ladder]').first().hover()
  await expect(page.locator('[data-currency-ladder-card]')).toContainText('Tink')
  // Each step shows a real item that lands on it, so the lines name different items.
  const samples = await page.locator('[data-currency-ladder-card] [data-ladder-pick]').allTextContents()
  expect(new Set(samples).size, samples.join(', ')).toBe(samples.length)
  await overlay.snap('loot section rows')
  await page.mouse.move(0, 0)
  await expect(page.locator('[data-currency-ladder-card]')).toHaveCount(0)
  // With room (the drops preview folded) the bar shows; it drops out on a narrow page.
  await page.locator('[data-loot-ground-fold]').click()
  await expect(page.locator('[data-currency-cat="orbs"] [data-currency-bar]')).toBeVisible()
  await overlay.snap('loot section rows, wide')
  await page.locator('[data-loot-ground-open]').click()
  // Its own tab: the Drops preview's Legend icon opens it on that class.
  await page.locator('[data-loot-legend-open]').click()
  await expect(page.getByRole('tab', { name: /^Legend/ })).toHaveAttribute('aria-selected', 'true')
  await expect(page.locator('[data-loot-legend] [data-legend-cat="orbs"]')).toBeVisible()
  await page.locator('[data-legend-kind="rares"]').click()
  await expect(page.locator('[data-rare-legend]')).toBeVisible()
  await overlay.snap('loot legend')
  await page.getByRole('tab', { name: /^Loot/ }).click()
  await expect(page.locator('[data-loot-legend]')).toHaveCount(0)
})

