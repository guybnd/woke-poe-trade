// The loot filter editor on a NeverSink filter in a temp filter folder.
// The price check side of the filter, profiles, Base ranks, Currency and Rare weights, the Loot legend.
import fs from 'fs'
import os from 'os'
import path from 'path'
import zlib from 'zlib'
import type { Locator } from '@playwright/test'
import { test, expect, FIXTURES } from './harness'
import { filterFolder, lootFilter, openEditor, kaomFilter, ownRule } from './loot-filter-kit'

// Each test boots its own overlay: the file's tests can spread over workers.
test.describe.configure({ mode: 'parallel' })

// The price check's filter chip: its Fix menu goes to the rule or changes it
// there, never in one click. It reads "Filter: ✗" or "Filter: ✓" (Guy, 16 Dec).
test('price check: a hidden item\'s Fix menu goes to its rule, or shows it', async ({ overlay, fakeApp }) => {
  test.slow()
  const folder = kaomFilter(true)
  await overlay.boot({ widgets: [{ ...lootFilter(folder), reloadWhenSafe: false }] })
  const page = overlay.page
  await overlay.copyItem('items/unique-kaoms-heart.txt')
  const pc = overlay.widget('price-check')
  // "Filter: ✗" (Guy, 16 Dec): the chip itself opens the menu.
  const chip = pc.getByRole('button', { name: 'Loot filter: go to rule or show it' })
  await expect(chip).toHaveText('Filter: ✗')

  // Hover: says which rule hides it, and nothing is changed by looking.
  await expect(chip).toHaveAttribute('title', 'Hidden by All uniques › Tier 3.')
  await chip.hover()
  await overlay.snap('filter chip, hidden item')

  // Clicking it only opens the menu: the filter is untouched.
  await chip.click()
  await expect(page.getByRole('menuitem', { name: 'Show it' })).toBeVisible()
  await expect(page.getByRole('menuitem', { name: 'Go to rule' })).toBeVisible()
  await overlay.snap('filter chip, Fix menu')
  expect(fs.existsSync(path.join(folder, 'NeverSink (woke).filter'))).toBe(false)

  // Go to rule: the editor, on that rule.
  await page.getByRole('menuitem', { name: 'Go to rule' }).click()
  const editor = overlay.widget('woke-loot-filter')
  await expect(editor.getByRole('tab', { name: 'Rules' })).toHaveAttribute('aria-selected', 'true')
  // On that rule, not the first one in the file.
  await expect(editor.getByText('All uniques').first()).toBeVisible()
  await expect(editor.getByText('Item: Glorious Plate').first()).toBeVisible()
  await overlay.snap('filter chip, Go to rule opened the editor')

  // Show it, from the menu, writes the filter.
  // Back to the game.
  fakeApp.focusGame(true)
  await overlay.copyItem('items/unique-kaoms-heart.txt')
  await expect(chip).toBeVisible()
  await chip.click()
  await page.getByRole('menuitem', { name: 'Show it' }).click()
  await expect.poll(() => {
    const out = path.join(folder, 'NeverSink (woke).filter')
    return fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : ''
  }).toMatch(ownRule('Glorious Plate', 'Show'))
})


test('price check: an item the filter shows gets a quiet icon that can hide it', async ({ overlay }) => {
  test.slow()
  const folder = kaomFilter(false)
  await overlay.boot({ widgets: [{ ...lootFilter(folder), reloadWhenSafe: false }] })
  const page = overlay.page
  await overlay.copyItem('items/unique-kaoms-heart.txt')
  const pc = overlay.widget('price-check')
  const icon = pc.getByRole('button', { name: 'Loot filter: go to rule or hide it' })
  await expect(icon).toBeVisible()
  await expect(pc.getByText('Filter: ✗')).toHaveCount(0)
  await expect(icon).toHaveAttribute('title', /^Your filter shows this: /)
  // It says what it means (Guy, 14 Dec: a lone funnel read as nothing; 16 Dec: "Filter: ✓").
  await expect(icon).toHaveText('Filter: ✓')
  await icon.hover()
  await icon.click()
  await expect(page.getByRole('menuitem', { name: 'Go to rule' })).toBeVisible()
  await overlay.snap('filter icon, shown item menu')
  expect(fs.existsSync(path.join(folder, 'NeverSink (woke).filter'))).toBe(false)
  // A unique: it says it hides every unique on that base.
  await page.getByRole('menuitem', { name: 'Hide every unique Glorious Plate' }).click()
  await expect.poll(() => {
    const out = path.join(folder, 'NeverSink (woke).filter')
    return fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : ''
  }).toMatch(ownRule('Glorious Plate', 'Hide'))
})


test('price check: a unique\'s side list shows its drop tier and filter tier in the label\'s look, and opens to its rule', async ({ overlay }) => {
  test.slow()
  const folder = kaomFilter(false)
  await overlay.boot({ widgets: [{ ...lootFilter(folder), reloadWhenSafe: false }] })
  await overlay.copyItem('items/unique-kaoms-heart.txt')
  const pc = overlay.widget('price-check')
  const head = pc.locator('[data-unique-tier-head]')
  await expect(head).toBeVisible()
  await expect(head).toContainText('Tier')
  await expect(head.locator('[data-drop-tier]')).toHaveText('T2')
  await expect(head.locator('[data-filter-tier-chip]')).toContainText('T3')
  if (await head.getAttribute('aria-expanded') !== 'true') await head.click()
  const body = pc.locator('[data-unique-tier]')
  await expect(body.locator('[data-drop-tier-note]')).toContainText('Very rare drop')
  await expect(body).toContainText('Tier 3')
  await expect(body).toContainText('by base')
  await expect(body.getByRole('button', { name: 'Go to rule ›' })).toBeVisible()
  await overlay.snap('unique filter tier, open')
  // A click folds it.
  await head.click()
  await expect(body).toHaveCount(0)
})


test('profiles: copy the filter as a named profile that saves to its own file, and switch back', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  // One chip in the title bar (Guy's P1): the profile in use, and a menu.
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
  // A real NeverSink file: the sample has no gear ranks.
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters', 'neversink', '1-REGULAR.filter.gz'))))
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


test('Currency weights: Alt + F on currency: the rule path picks the level, Show it, a typed price, the ruler and a needle you drag for the bias', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/3-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { currency: { on: true } } }] })
  const page = overlay.page
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/currency-chaos.txt', 'Alt + F')
  const card = page.locator('[data-currency-card]')
  await expect(card).toBeVisible()
  // Guy's M4: the rule path (Loot › Orbs › Chaos Orb) is the level switch.
  await expect(card.locator('[data-currency-card-level="sec"]')).toHaveText('Orbs')
  await expect(card.locator('[data-currency-card-level="item"]')).toHaveAttribute('aria-pressed', 'true')
  // One answer: the card above doesn't repeat it, and the footer has no
  // Open editor or Reload now (Go to rule and Save + reload do those).
  await expect(page.getByText('✓ Shows')).toHaveCount(0)
  await expect(page.getByRole('button', { name: 'Open editor' })).toHaveCount(0)
  await expect(page.getByRole('button', { name: 'Reload now' })).toHaveCount(0)
  await expect(page.locator('[data-currency-card-now]')).toContainText('Shows')
  // Each part of the label named, only on hover of the label or its answer
  // (Guy 2026-11-29 idea 9; 2026-11-30: never always shown).
  await expect(page.locator('[data-label-parts]')).toBeHidden()
  await page.locator('[data-currency-card-head]').hover()
  await expect(page.locator('[data-label-parts] [data-label-part="edge"]')).toBeVisible()
  await page.mouse.move(0, 0)
  await expect(page.locator('[data-label-parts]')).toBeHidden()
  // No old tier picker under it (Guy: "S3 Corpses").
  await expect(page.getByText('Pick a tier below to move it there.')).toHaveCount(0)
  await expect(page.getByText('By strictness')).toHaveCount(0)
  for (const n of ['Small', 'Normal', 'Decent', 'Big', 'Tink']) await expect(card.locator('[data-currency-card-ruler]')).toContainText(n)
  // Guy's U1 (2026-11-30): the label says the pile, a faint needle marks one
  // of it, and 12 | 1 swaps which one the card follows.
  await expect(card.locator('[data-currency-card-head]')).toContainText('12x Chaos Orb')
  await expect(card.locator('[data-ruler-needle="dim"]')).toHaveCount(1)
  // Each needle: the item's icon and the count, the chaos icon and the price (Guy 2026-11-30).
  await expect(card.locator('[data-ruler-needle-tag="dim"] [data-needle-count]')).toHaveText('1')
  await expect(card.locator('[data-ruler-needle-tag="main"] [data-needle-count]')).toHaveText('12')
  await expect(card.locator('[data-ruler-needle-tag="main"] [data-needle-price]')).toHaveText(/^[\d.]+k?$/)
  await card.locator('[data-currency-card-follow-one]').click()
  await expect(card.locator('[data-ruler-needle-tag="main"] [data-needle-count]')).toHaveText('1')
  await expect(card.locator('[data-currency-card-head]')).not.toContainText('12x')
  await card.locator('[data-currency-card-follow-pile]').click()
  await expect(card.locator('[data-ruler-needle-tag="main"] [data-needle-count]')).toHaveText('12')
  // A drag from the faint needle (Guy 2026-11-30): it follows the pointer and
  // the bright one moves with it by the same step, never jumping to the pointer.
  const dimN = card.locator('[data-ruler-needle="dim"]')
  const mainN = card.locator('[data-ruler-needle="main"]')
  const cx = async (l: Locator) => { const b = (await l.boundingBox())!; return b.x + b.width / 2 }
  // The needles slide (.12s) after the swap: wait till they're still.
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
  await overlay.snap('currency card, dragging the faint needle')
  await page.mouse.up()
  await card.locator('[data-currency-card-bias-reset]').click()
  await expect(card.locator('[data-currency-card-pct]')).toHaveText('100%')
  await overlay.snap('currency card')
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
  // The card glides shut where the look box was: measure once it rests.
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
  // A dashed mark keeps the 100% spot (Guy's R1).
  await expect(card.locator('[data-ruler-ghost]')).toHaveCount(1)
  await overlay.snap('currency card, price bias')
  await card.locator('[data-currency-card-bias-reset]').click()
  await expect(card.locator('[data-currency-card-pct]')).toHaveText('100%')
  await expect(card.locator('[data-ruler-ghost]')).toHaveCount(0)
  // A typed price, at the price.
  await card.locator('[data-currency-card-price-edit]').click()
  await card.locator('[data-currency-card-price-in]').fill('500')
  await card.locator('[data-currency-card-price-in]').press('Enter')
  await expect(card.locator('[data-currency-card-price]')).toContainText('yours')
  await expect(page.locator('[data-currency-card-now]')).toContainText('Tink')
  await card.locator('[data-currency-card-price-reset]').click()
  await expect(card.locator('[data-currency-card-price]')).not.toContainText('yours')
  // Show it is one dropdown chip (Guy's M2).
  const showIt = async (name: RegExp) => {
    await card.locator('[data-currency-card-mode] button').click()
    await page.getByRole('menuitemradio', { name }).click()
  }
  await expect(card.locator('[data-currency-card-mode] button')).toContainText('By price estimate')
  // Always hide, just this item.
  await showIt(/^Always hide/)
  await expect(page.locator('[data-currency-card-now]')).toContainText('Hidden')
  await expect(card.locator('[data-currency-card-verdict]')).toHaveAttribute('data-why', 'Always hide')
  await overlay.snap('currency card, off')
  // The footer names the item's change, and Undo is offered for it.
  // The editor's footer (layout A): Unsaved · 1 change, the change named on hover.
  await expect(page.locator('[data-filter-card-status]')).toContainText('Unsaved · 1 change')
  await expect(page.locator('[data-filter-card-status]')).toHaveAttribute('title', /Chaos Orb: Always hide/)
  await expect(page.locator('[data-filter-card-undo]')).toBeVisible()
  await showIt(/^By price estimate/)
  // Back where it was: that's the undo, so no Undo is left to offer, and
  // none of the steps from before the card opened.
  await expect(page.locator('[data-filter-card-undo]')).toHaveCount(0)
  await expect(page.locator('[data-filter-card-status]')).not.toContainText('Unsaved ·')
  // Up a level: Always hide every Orb; the item follows it until set.
  await card.locator('[data-currency-card-level="sec"]').click()
  await showIt(/^Always hide/)
  await expect(page.locator('[data-currency-card-verdict]')).toHaveAttribute('data-why', 'Orbs: Always hide')
  await card.locator('[data-currency-card-level="item"]').click()
  await expect(card.locator('[data-currency-card-mode] button')).toContainText('Always hide')
  await showIt(/^Always show(?! ·)/)
  await expect(page.locator('[data-currency-card-now]')).not.toContainText('Hidden')
  await overlay.snap('currency card, section off, item always')
  // Always show at a step you pick, from the same chip (Guy's F1).
  await showIt(/^Always show · Big/)
  await expect(page.locator('[data-currency-card-now]')).toContainText('Big')
  await expect(card.locator('[data-currency-card-mode] button')).toContainText('Always show · Big')
  await expect(card.locator('[data-currency-card-mode]')).toHaveAttribute('data-currency-card-at', '4')
  // The footer names the last change beside Undo (Guy's U2).
  await expect(page.locator('[data-filter-card-undo]')).toBeVisible()
  await expect(page.locator('[data-filter-card-status]')).toContainText('Unsaved ·')
  // Ctrl + Z on the card undoes it.
  await page.keyboard.press('Control+z')
  // (12 Chaos is 12c: Big from 10c on every level now, so the pile itself
  // stays Big; the undone part is the step set by hand.)
  await expect(card.locator('[data-currency-card-mode] button')).not.toContainText('Always show · Big')
})


// CI on a slow runner (2026-12-02): a change put back and the next change
// within the editor's half second of gathering made one step, so the two
// never cancelled out. The card counted changes that weren't there, and its
// Undo put the bias back on instead of taking back the price.
test('Currency weights: Alt + F, a bias reset straight before a typed price still cancels out', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/3-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { currency: { on: true } } }] })
  const page = overlay.page
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/currency-chaos.txt', 'Alt + F')
  const card = page.locator('[data-currency-card]')
  const status = page.locator('[data-filter-card-status]')
  // A bias, settled into its own step.
  const box = (await card.locator('[data-currency-card-bar]').boundingBox())!
  await page.mouse.move(box.x + box.width * 0.5, box.y + box.height / 2)
  await page.mouse.down()
  await page.mouse.move(box.x + box.width * 0.95, box.y + box.height / 2, { steps: 4 })
  await page.mouse.up()
  await expect(card.locator('[data-currency-card-pct]')).not.toHaveText('100%')
  await expect(status).toContainText('Unsaved · 1 change')
  // Reset, then a typed price at once: both inside one half second.
  await page.evaluate(async () => {
    const frame = () => new Promise(resolve => requestAnimationFrame(resolve))
    const q = (sel: string) => document.querySelector<HTMLElement>(`[data-currency-card] ${sel}`)!
    q('[data-currency-card-bias-reset]').click()
    await frame()
    q('[data-currency-card-price-edit]').click()
    await frame()
    await frame()
    const input = q('[data-currency-card-price-in]') as HTMLInputElement
    input.value = '500'
    input.dispatchEvent(new Event('input'))
    input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))
  })
  await expect(card.locator('[data-currency-card-price]')).toContainText('yours')
  await expect(card.locator('[data-currency-card-pct]')).toHaveText('100%')
  // One change: the price. Undo takes back just that, the bias stays reset.
  await expect(status).toContainText('Unsaved · 1 change')
  await page.locator('[data-filter-card-undo]').click()
  await expect(card.locator('[data-currency-card-price]')).not.toContainText('yours')
  await expect(card.locator('[data-currency-card-pct]')).toHaveText('100%')
  await expect(page.locator('[data-filter-card-undo]')).toHaveCount(0)
})

// Guy 2026-11-30: with its section on Always show, picking By price estimate
// on the item did nothing (the item had no way to say "by price" over its
// section). It now sets the item to go by its price.
test('Currency weights: Alt + F, By price estimate on an item beats the section Always show', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/3-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { currency: { on: true, catMode: { orbs: 'always' } } } }] })
  const page = overlay.page
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/currency-chaos.txt', 'Alt + F')
  const card = page.locator('[data-currency-card]')
  const chip = card.locator('[data-currency-card-mode] button')
  await expect(chip).toContainText('Always show')
  await chip.click()
  await page.getByRole('menuitemradio', { name: /^By price estimate/ }).click()
  await expect(chip).toContainText('By price estimate')
  await expect(page.locator('[data-filter-card-status]')).toHaveAttribute('title', /Chaos Orb/)
  // The section still says Always show.
  await card.locator('[data-currency-card-level="sec"]').click()
  await expect(chip).toContainText('Always show')
})


// Full section looks (Guy 2026-11-30): with the rule path on the section, the
// palette edits the section's look in place, for every item in it.
test('Currency weights: Alt + F, the look box on a section edits the section look', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/3-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { currency: { on: true } } }] })
  const page = overlay.page
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/currency-chaos.txt', 'Alt + F')
  const card = page.locator('[data-currency-card]')
  await card.locator('[data-currency-card-level="sec"]').click()
  await card.locator('[data-currency-card-look]').click()
  const box = card.locator('[data-currency-card-sec-look]')
  await expect(box).toBeVisible()
  await expect(box).toContainText('every item in Orbs')
  await box.locator('[data-look-box-size]').fill('24')
  await expect(box.locator('[data-look-box-reset]')).toBeEnabled()
  await expect(card.locator('[data-currency-card-look]')).toHaveClass(/flagOn/)
  await expect(page.locator('[data-filter-card-status]')).toContainText('Unsaved ·')
  await overlay.snap('alt f, section look box')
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

// Guy 2026-11-30: at Uber plus the All loot ruler showed Faint | Decent |
// Big | Tink: Strictness's line rose past Small's and Normal's prices and they
// had no width. Each now keeps its own slot, greyed, and its on/off dot turns
// it back on (this ruler's line goes down to it); off again is Strictness.
test('Currency weights: at Uber plus, Small and Normal stay on the ruler and turn back on', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/6-UBER-PLUS-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^Loot/ }).click()
  const ruler = page.locator('[data-currency-ruler]').first()
  await expect(ruler.locator('[data-currency-step-squeezed="1"]')).toBeVisible()
  await expect(ruler.locator('[data-currency-step-squeezed="2"]')).toBeVisible()
  // The on/off is an eye (Guy's D1), crossed when off; its hover names the level.
  await expect(ruler.locator('[data-currency-step-squeezed="2"] [role="switch"]')).toHaveAttribute('title', 'Normal: off at Uber plus · click to turn on')
  await expect(ruler.locator('[data-currency-step-squeezed="2"] .fa-eye-slash')).toHaveCount(1)
  await expect(ruler.locator('[data-currency-step-dot="4"] .fa-eye')).toHaveCount(1)
  await expectTiled(ruler)
  // Faint's zone and the squeezed steps are hatched on the track, each
  // squeezed step over its own colour (Guy: distinct even when hidden).
  const hatch = (sel: string) => ruler.locator(sel).evaluate(el => getComputedStyle(el).backgroundImage)
  for (const k of [0, 1, 2]) expect(await hatch(`[data-ruler-tile="${k}"]`)).toContain('repeating-linear-gradient')
  expect(await hatch('[data-ruler-tile="1"]')).not.toBe(await hatch('[data-ruler-tile="2"]'))
  expect(await hatch('[data-ruler-tile="0"]')).not.toBe(await hatch('[data-ruler-tile="2"]'))
  // Their tags: the normal label, struck through and faded.
  await expect(ruler.locator('[data-currency-step-squeezed="2"]')).toHaveCSS('text-decoration-line', 'line-through')
  await overlay.snap('uber plus ruler, small and normal squeezed')
  // A drag sticks (Guy 2026-11-30: it snapped back): Big's handle, dropped a
  // third of the way to Tink, stays there and saves its price.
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
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/3-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { currency: { on: true } } }] })
  const page = overlay.page
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  // Guy 2026-11-28: a gem opened the Currency page (the Loot tab loads late
  // and its focus was already gone). Currency last: it's the page it opens on anyway.
  for (const [file, cls] of [['items/gem-transfigured.txt', 'gems'], ['items/card-the-doctor.txt', 'cards'], ['items/essence-deafening-misery.txt', 'currency']]) {
    // Back in the game: Alt + F works there, not in the editor.
    fakeApp.focusGame(true)
    await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 10_000 }).toContain('Alt+F')
    await overlay.copyItem(file, 'Alt + F')
    await expect(page.locator('[data-currency-card], [data-currency-card-place]')).toBeVisible()
    // A priced item has its row; a section's own rule (Transfigured gems: Always) only its page.
    const name = await page.locator('[data-currency-card]').getAttribute('data-currency-card', { timeout: 500 }).catch(() => null)
    await page.getByRole('button', { name: 'Go to rule ›' }).click()
    await expect(page.locator(`[data-loot-class="${cls}"]`)).toHaveAttribute('aria-pressed', 'true')
    if (name) await expect(page.locator(`[data-currency-item="${name}"]`)).toBeInViewport()
    await overlay.snap(`go to rule, ${cls}`)
  }
})


test('Rare weights: Alt + F on an unidentified rare opens the Score card, and the redesigned tab', async ({ overlay, fakeApp }) => {
  // NeverSink's real Strict filter (its tiered gear and exotic lists).
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/3-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { weights: { on: true } } }] })
  const page = overlay.page
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/rare-unid-gloves.txt', 'Alt + F')
  await expect(page.getByText('Filter rule for this item')).toBeVisible()
  await expect(page.getByText('Total')).toBeVisible()
  // Guy's R1: the rule path (Rare gear › the base), the answer, a ruler with the score's needle, no NeverSink view.
  await expect(page.locator('[data-score-level="base"]')).toHaveAttribute('aria-pressed', 'true')
  await expect(page.locator('[data-score-answer]')).toContainText(/Shows|Hidden/)
  await expect(page.locator('[data-score-ruler] [data-ruler-needle-tag="main"]')).toBeVisible()
  await expect(page.getByRole('button', { name: /NeverSink view/ })).toHaveCount(0)
  await overlay.snap('score card')
  // Hovering the label or its answer says what sets each part; never shown otherwise.
  await expect(page.locator('[data-label-parts]')).toBeHidden()
  await page.locator('[data-score-answer]').hover()
  await expect(page.locator('[data-label-parts] [data-label-part="ground"]')).toBeVisible()
  await overlay.snap('score card, why this look')
  // Show it on the base: Always hide hides it and says what decides.
  await page.locator('[data-score-mode] button').click()
  await page.getByRole('menuitemradio', { name: /^Always hide/ }).click()
  await expect(page.locator('[data-score-answer]')).toContainText('Hidden')
  await expect(page.locator('[data-score-decides]')).toContainText('Always hide')
  await overlay.snap('score card, base set to Always hide')
  await page.locator('[data-score-mode] button').click()
  await page.getByRole('menuitemradio', { name: /^By score/ }).click()
  await expect(page.locator('[data-score-decides]')).toHaveCount(0)
  // A score row opens to all its options; on the base level they can't be changed.
  await page.locator('[data-score-open="t4"]').click()
  const sec = page.locator('[data-score-section]')
  await expect(sec.locator('[data-score-section-row="t5"]')).toBeVisible()
  await expect(sec.getByRole('button', { name: /^Raise/ })).toHaveCount(0)
  // On Rare gear ‹ › changes it for every rare, says so, and undoes; raising a tier past the next pushes that one up too.
  await page.locator('[data-score-level="all"]').click()
  await expect(page.locator('[data-score-line]')).toBeVisible()
  await sec.locator('[data-score-section-row="t4"]').getByRole('button', { name: /^Raise/ }).click()
  await expect(page.locator('[data-score-changed]')).toContainText('every rare')
  for (let i = 0; i < 2; i++) await sec.locator('[data-score-section-row="t4"]').getByRole('button', { name: /^Raise/ }).click()
  await expect(page.locator('[data-score-changed]')).toContainText('Tier 5')
  await overlay.snap('score card, drop tiers open')
  await page.locator('[data-score-changed]').getByRole('button', { name: 'Undo' }).click()
  await expect(page.locator('[data-score-changed]')).toHaveCount(0)
  // Back on the base: its rank.
  await page.locator('[data-score-level="base"]').click()
  await page.locator('[data-score-rank="rj"]').click()
  await expect(page.locator('[data-score-rank="rj"]')).toHaveAttribute('aria-pressed', 'true')
  await expect(page.locator('[data-score-base-rank]')).toContainText("Don't care")
  await expect(page.locator('[data-score-rank-reset]')).toBeVisible()
  await overlay.snap('score card, base set to Don\'t care')

  // Go to rule opens the Rare weights tab.
  await page.locator('[data-score-go]').click()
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
  // One Strictness (Guy's A): the Gear tab has the same slider, and a dragged line is a bias over it.
  const gearStrict = page.locator('[data-gear-strictness]')
  await expect(gearStrict.getByRole('slider', { name: 'Strictness' })).toBeVisible()
  await expect(gearStrict.locator('[data-gear-line-bias]')).toHaveText(/^as Strictness [+-]\d+$/)
  // Guy's S5: one screen, the competing marks in one box, the drops in a side panel.
  await expect(page.locator('[data-weights-own-ranks]')).toBeVisible()
  await expect(page.locator('[data-gear-marks]')).toContainText('Best one counts')
  await page.waitForTimeout(800)
  await overlay.snap('rare weights tab')
  await page.locator('[data-gear-preview-tab]').click()
  await expect(page.locator('[data-gear-preview] [data-drop]').first()).toBeVisible()
  await page.locator('[data-gear-preview] [data-drop]').first().hover()
  await overlay.snap('rare weights tab, drops preview')
  // A test drop's rank chip opens a menu (Guy's pick A); a stray right-click
  // changes nothing, and the rank changes only once one is picked.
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
  // The Legend (Guy 2026-11-29): every look a rare can get, real bases per rank, and which edge wins.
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
  // Guy's F3: flasks in Rare gear's words, every chart cell drawn as its label.
  // A Rank 2 flask shows (Small) with no quality or item level.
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
  // Special gear is Rare gear's special cases now (Guy's S5): points on the
  // Gear line, a pin and an off switch per row; no page of its own.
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
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/3-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { weights: { on: true } } }] })
  const page = overlay.page
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/rare-ring.txt', 'Alt + F')
  await expect(page.getByText('Filter rule for this item')).toBeVisible()
  // Its rank is a part of the score, on the name line and as a row, with the rank picks on the base.
  await expect(page.locator('[data-score-base-rank]')).toBeVisible()
  await expect(page.locator('[data-score-rank-row]')).toBeVisible()
  const pts = async () => Number((await page.locator('[data-score-pts] b').innerText()).replace(/[^\d.-]/g, ''))
  const before = await pts()
  await page.locator('[data-score-rank="x1"]').click()
  await expect(page.locator('[data-score-base-rank]')).toHaveText('Exotic base, top')
  expect(await pts()).toBeGreaterThan(before)
  await overlay.snap('score card, identified rare')
})


test('Rare weights: Alt + F on a utility flask opens the same score card', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/3-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { weights: { on: true } } }] })
  const page = overlay.page
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/magic-flask.txt', 'Alt + F')
  const card = page.locator('[data-score-flask]')
  await expect(card.locator('[data-score-ruler]')).toBeVisible()
  await expect(card.locator('[data-score-term="quality"]')).toContainText('20%')
  await expect(card.locator('[data-score-rank="r1"]')).toHaveAttribute('aria-pressed', 'true')
  await card.locator('[data-score-rank="rj"]').click()
  await expect(card.locator('[data-score-answer]')).toContainText('Hidden')
  await overlay.snap('flask score card')
})


// The Legend (Guy 2026-11-29, idea 7): a Loot page header opens every
// class's looks from Small to Tink, and each section header has its strip.
test('Loot legend: the page header opens it, section headers show their ladder', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/3-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^Loot/ }).click()
  await expect(page.locator('[data-currency-ladder]').first()).toBeVisible()
  // Guy's R2: each part of a section row sits in a fixed column, so the rows line up.
  const lefts = async (sel: string) => await page.locator(`[data-currency-cat] ${sel}`).evaluateAll(els => els.slice(0, 6).map(e => Math.round(e.getBoundingClientRect().left)))
  for (const sel of ['[data-currency-ladder]', '[data-currency-bar]', '[data-loot-section-mode]']) {
    const xs = await lefts(sel)
    expect(xs.length, sel).toBeGreaterThan(3)
    expect(new Set(xs).size, `${sel} at ${xs.join(', ')}`).toBe(1)
  }
  // Icon heads, the words on hover (Guy's pick, WOKEPOET-1093).
  await expect(page.locator('[data-loot-col-head] [aria-label="When they show"]')).toHaveAttribute('title', /^When they show/)
  await expect(page.locator('[data-loot-col-head]')).not.toContainText('Section')
  // Guy's L2: the swatches name their steps, and hovering shows each look.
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
  // Its own tab (pick D): the Drops preview's Legend icon opens it on that class (Guy 2026-11-30).
  await page.locator('[data-loot-legend-open]').click()
  await expect(page.getByRole('tab', { name: /^Legend/ })).toHaveAttribute('aria-selected', 'true')
  await expect(page.locator('[data-loot-legend] [data-legend-cat="orbs"]')).toBeVisible()
  await page.locator('[data-legend-kind="rares"]').click()
  await expect(page.locator('[data-rare-legend]')).toBeVisible()
  await overlay.snap('loot legend')
  await page.getByRole('tab', { name: /^Loot/ }).click()
  await expect(page.locator('[data-loot-legend]')).toHaveCount(0)
})

