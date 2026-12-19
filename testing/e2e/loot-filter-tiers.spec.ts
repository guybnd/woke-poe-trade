// The loot filter editor on a NeverSink filter in a temp filter folder.
// Prices, the dock card and icon, stack sizes, the ladder, Not moved and window sizes.
import fs from 'fs'
import os from 'os'
import path from 'path'
import zlib from 'zlib'
import { test, expect, FIXTURES } from './harness'
import { filterFolder, lootFilter, openEditor, despotAxeWorthIt, ORPHAN_EDIT, buildGap, tabGap } from './loot-filter-kit'

// Each test boots its own overlay: the file's tests can spread over workers.
test.describe.configure({ mode: 'parallel' })

test('prices: a hidden valuable unique lists what else would show, and Show it does what it says', async ({ overlay, fakeApp }) => {
  // A long walk through the editor: under full-suite load it can outlast the default.
  test.slow()
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), [
    '# NeverSink test',
    'Hide # $type->uniques $tier->hideable',
    '\tRarity Unique',
    '\tBaseType == "Despot Axe"',
    '',
    'Show # $type->uniques $tier->t1',
    '\tRarity Unique',
    '\tBaseType == "Headhunter Belt"',
    ''
  ].join('\r\n'))
  // Reload wherever you are, so a save that typed /itemfilter would show in chat.
  await despotAxeWorthIt(overlay)
  await overlay.boot({ widgets: [{ ...lootFilter(folder), reloadWhenSafe: false }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^Prices/ }).click()
  await page.getByRole('button', { name: /Despot Axe/ }).click()
  await expect(page.getByText('"Show it" will')).toBeVisible()
  await expect(page.getByText('Kingmaker').first()).toBeVisible()
  await expect(page.getByText("Debeon's Dirge").first()).toBeVisible()
  await expect(page.getByText('1 trash')).toBeVisible()
  await expect(page.getByText(/every unique Despot Axe shows/)).toBeVisible()
  await overlay.snap('prices tab, a hidden item opened')

  // The way into its rule, and back.
  await page.getByRole('button', { name: 'Open the rule' }).click()
  await expect(page.getByRole('tab', { name: 'Rules' })).toHaveAttribute('aria-selected', 'true')
  const back = page.locator('[data-back-link]')
  await expect(back).toHaveText(/^Prices/)
  await back.click()
  await expect(page.getByRole('tab', { name: /^Prices/ })).toHaveAttribute('aria-selected', 'true')

  await page.getByRole('button', { name: /Despot Axe/ }).click()
  await page.getByRole('button', { name: 'Show it', exact: true }).click()
  await expect.poll(() => {
    const out = path.join(folder, 'NeverSink (woke).filter')
    return fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : ''
  }).toMatch(/Show # \$type->woke->own [^\n]*\n(\t[^\n]*\n)*\tBaseType == "Despot Axe"/)

  // It acts in place: the row stays, done, with Undo, and nothing is typed in
  // chat (that would hand focus to the game and close the window).
  const out = () => fs.readFileSync(path.join(folder, 'NeverSink (woke).filter'), 'utf8')
  await expect(page.getByText('shows now')).toBeVisible()
  await expect(page.getByRole('tab', { name: /^Prices/ })).toHaveAttribute('aria-selected', 'true')
  expect(fakeApp.game.chat).toEqual([])
  await overlay.snap('prices tab, Show it done in place')
  await page.getByRole('button', { name: 'Undo for Despot Axe' }).click()
  await expect.poll(out).not.toMatch(/Show # \$type->woke->own [^\n]*\n(\t[^\n]*\n)*\tBaseType == "Despot Axe"/)

  // Undo opens it again; Not for me also stays in place.
  await page.getByRole('button', { name: 'Not for me' }).click()
  await expect(page.getByText('stays hidden till its price doubles')).toBeVisible()
  await page.getByRole('button', { name: 'Undo for Despot Axe' }).click()
  await expect(page.getByRole('button', { name: 'Not for me' })).toBeVisible()
  expect(fakeApp.game.chat).toEqual([])
})


test('dock card: its button goes straight to the notice\'s tab, without the overlay key', async ({ overlay, fakeApp }) => {
  test.slow()
  await overlay.boot({ widgets: [{ ...lootFilter(filterFolder()), edits: ORPHAN_EDIT }] })
  const page = overlay.page
  fakeApp.focusGame(true)
  const review = page.getByRole('button', { name: 'Fix it' })
  await expect(async () => {
    await overlay.moveMouse(1000, 900)
    await overlay.hoverDockIcon('loot-filter')
    await expect(review).toBeVisible({ timeout: 2000 })
  }).toPass({ timeout: 30_000 })
  await overlay.snap('loot filter card with its button')
  const box = (await review.boundingBox())!
  await overlay.moveMouse(Math.round(box.x + box.width / 2), Math.round(box.y + box.height / 2))
  await review.click()
  await expect(page.getByRole('tab', { name: /^History/ })).toHaveAttribute('aria-selected', 'true', { timeout: 5000 })
  await expect.poll(() => fakeApp.game.focused).toBe(false)
  await expect(review).toHaveCount(0)
  fakeApp.focusGame(true) // Tests in a file share the fake game.
})


test('dock icon: a click goes straight to the first notice\'s tab', async ({ overlay, fakeApp }) => {
  test.slow()
  await overlay.boot({ widgets: [{ ...lootFilter(filterFolder()), edits: ORPHAN_EDIT }] })
  const page = overlay.page
  fakeApp.focusGame(true)
  await expect(async () => {
    await overlay.moveMouse(1000, 900)
    await overlay.hoverDockIcon('loot-filter')
    await expect(page.getByRole('button', { name: 'Fix it' })).toBeVisible({ timeout: 2000 })
  }).toPass({ timeout: 30_000 })
  await overlay.moveMouse(1000, 900)
  await overlay.restAndClickDockIcon('loot-filter')
  await expect(page.getByRole('tab', { name: /^History/ })).toHaveAttribute('aria-selected', 'true', { timeout: 5000 })
  await expect.poll(() => fakeApp.game.focused).toBe(false)
  fakeApp.focusGame(true) // Tests in a file share the fake game.
})


test('dock card: click or scroll a strictness, then reload from there', async ({ overlay, fakeApp }) => {
  test.slow()
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.copyFileSync(path.join(FIXTURES, 'filters', 'neversink-sample.filter'), path.join(folder, 'NeverSink.filter'))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), wmFlags: ['invisible-on-blur'], ownBase: true, neversink: { on: true, version: null, prevVersion: null, style: '', level: 2, latest: null, latestChanges: '', checkedAt: null } }] })
  const page = overlay.page
  fakeApp.focusGame(true)
  const level = (name: string) => page.getByRole('button', { name, exact: true })
  // The game starts on another filter (a note), so the icon is up while you play;
  // the end of this test shows it going once that's settled. With the overlay
  // open it's there for the picker, never with the strictness on it.
  await overlay.pressHotkey(overlay.config.overlayKey)
  await expect(overlay.dockIcon('loot-filter')).toBeVisible({ timeout: 20_000 })
  await expect(overlay.dockIcon('loot-filter')).not.toContainText('SS')
  await expect(async () => {
    await overlay.moveMouse(1000, 900)
    await overlay.hoverDockIcon('loot-filter')
    await expect(level('Strict')).toBeVisible({ timeout: 2000 })
  }).toPass({ timeout: 20_000 })
  const out = path.join(folder, 'NeverSink (woke).filter')
  const saved = () => fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : ''

  // Each map band of auto's ladder sits under the strictness it picks.
  for (const [band, name] of [['Acts', 'Regular'], ['T11-T15', 'Strict'], ['T16+', 'Very strict']]) {
    const b = (await page.getByText(band, { exact: true }).last().boundingBox())!
    const l = (await level(name).boundingBox())!
    expect(Math.abs((b.x + b.width / 2) - (l.x + l.width / 2))).toBeLessThan(3)
  }

  // A click saves, pauses auto and leaves the reload to you.
  await level('Strict').click()
  await expect(level('Strict')).toHaveAttribute('aria-pressed', 'true')
  await expect(page.getByText('auto paused')).toBeVisible()
  await expect(page.getByRole('button', { name: 'Reload now' }).last()).toBeVisible()
  await expect.poll(() => /STRICT/i.test(saved())).toBe(true)
  await overlay.snap('dock card with a level picked')
  expect(fakeApp.game.chat).toEqual([])

  // Scrolling steps at once and saves once, when it stops.
  const before = fs.statSync(out).mtimeMs
  await level('Strict').hover()
  await page.mouse.wheel(0, 100)
  await expect(level('Very strict')).toHaveAttribute('aria-pressed', 'true')
  await page.waitForTimeout(100)
  await page.mouse.wheel(0, 100)
  await expect(level('Uber strict')).toHaveAttribute('aria-pressed', 'true')
  await expect.poll(() => fs.statSync(out).mtimeMs, { timeout: 5000 }).toBeGreaterThan(before)
  expect(fakeApp.game.chat).toEqual([])

  await page.getByRole('button', { name: 'Reload now' }).last().click()
  await expect.poll(() => fakeApp.game.chat).toEqual(['/itemfilter NeverSink (woke)'])

  // The reload hands the game focus back: open the card again (no NeverSink
  // update note keeps it up any more).
  await overlay.pressHotkey(overlay.config.overlayKey)
  await expect(async () => {
    await overlay.moveMouse(1000, 900)
    await overlay.hoverDockIcon('loot-filter')
    await expect(page.getByRole('button', { name: 'Back to auto' })).toBeVisible({ timeout: 2000 })
  }).toPass({ timeout: 20_000 })
  await page.getByRole('button', { name: 'Back to auto' }).click()
  await expect(page.getByRole('button', { name: 'Back to auto' })).toHaveCount(0)

  // Reloaded, back in the game: no Reload left, and never the strictness. (The
  // icon may stay for a note, such as the fake league having no prices.)
  await overlay.moveMouse(1000, 900)
  fakeApp.focusGame(true)
  await expect(overlay.dockIcon('loot-filter').filter({ hasText: 'Reload' })).toHaveCount(0, { timeout: 10_000 })
  await expect(overlay.dockIcon('loot-filter').filter({ hasText: 'U' })).toHaveCount(0)
})


test('stack sizes: type a number or drag a line, the bar follows and the file changes', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters', 'neversink', '1-REGULAR.filter.gz'))))
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByPlaceholder('Filter groups').fill('harvest')
  await page.getByRole('button', { name: /Harvest/ }).first().click()
  const scale = page.getByRole('group', { name: 'Stack sizes' })
  await expect(scale.getByRole('slider')).toHaveCount(5)
  await overlay.snap('harvest stack scale')

  // Typing redraws the bar as you go, and takes no click on the row.
  const field = page.getByRole('spinbutton', { name: /Stack size for/ }).first()
  await expect(field).toHaveValue('4000')
  await field.fill('3000')
  await expect(scale.getByRole('slider').first()).toHaveAttribute('aria-valuenow', '3000')
  await field.blur()

  // Esc takes back what you typed. Back to NeverSink's number is no change at all.
  await field.fill('3500')
  await field.press('Escape')
  await expect(field).toHaveValue('3000')
  await expect(scale.getByRole('slider').first()).toHaveAttribute('aria-valuenow', '3000')
  await field.fill('4000')
  await field.blur()
  // No changes: no count at all (Guy's pick, WOKEPOET-1093: a 0 read as news).
  await expect(page.getByRole('tab', { name: /^History/ })).not.toContainText(/\d/)
  await field.fill('3000')
  await field.blur()
  await expect(page.getByRole('tab', { name: /^History/ })).toContainText('1')

  // Dragging stops at its neighbour, and the number follows.
  const line = scale.getByRole('slider').first()
  const box = (await line.boundingBox())!
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2)
  await page.mouse.down()
  await page.mouse.move(box.x - 600, box.y + 4, { steps: 4 })
  await page.mouse.up()
  await expect(field).toHaveValue('501')

  // The Changes tab says what happened.
  await page.getByRole('tab', { name: /^History/ }).click()
  await expect(page.getByText(/stacks of 501 or more/).first()).toBeVisible()

  // Gold's piles get the same bar.
  await page.getByRole('tab', { name: 'Rules' }).click()
  await page.getByPlaceholder('Filter groups').fill('gold')
  await page.getByRole('button', { name: /^Gold/ }).first().click()
  await expect(scale.getByRole('slider')).toHaveCount(4)
  await overlay.snap('gold stack scale')

  await page.getByRole('button', { name: /Save \+ reload/ }).click()
  await expect.poll(() => fs.existsSync(path.join(folder, 'NeverSink (woke).filter'))).toBe(true)
  await expect.poll(() => fs.readFileSync(path.join(folder, 'NeverSink (woke).filter'), 'utf8')).toContain('StackSize >= 501')
  // Let the reload finish here, not in the next test.
  await expect.poll(() => fakeApp.game.chat).toEqual(['/itemfilter NeverSink (woke)'])
})


test('a short panel scrolls its columns: nothing runs under the footer', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters', 'neversink', '1-REGULAR.filter.gz'))))
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  const field = page.getByPlaceholder(/add an item/i).first()
  await expect(field).toBeAttached()
  const save = page.getByRole('button', { name: /Save \+ reload/ })
  for (const height of [320, 450, 560]) {
    await field.evaluate((el, h) => { const p = el.closest('.w-surface') as HTMLElement; p.style.height = `${h}px`; p.style.maxHeight = `${h}px` }, height)
    await field.scrollIntoViewIfNeeded()
    const box = (await field.boundingBox())!
    const footer = (await save.boundingBox())!
    expect(box.y + box.height, `height ${height}`).toBeLessThanOrEqual(footer.y)
    const onTop = await field.evaluate((el) => { const r = el.getBoundingClientRect(); return document.elementFromPoint(r.right - 6, r.top + r.height / 2) === el })
    expect(onTop, `height ${height}`).toBe(true)
  }

})


test('a save nobody asked to reload waits on the dock icon, and one key sends it once', async ({ overlay, fakeApp }) => {
  test.slow()
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), [
    '# NeverSink test',
    'Hide # $type->uniques $tier->hideable',
    '\tRarity Unique',
    '\tBaseType == "Despot Axe"',
    ''
  ].join('\r\n'))
  await despotAxeWorthIt(overlay)
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^Prices/ }).click()
  await page.getByRole('button', { name: /Despot Axe/ }).click()
  await page.getByRole('button', { name: 'Show it', exact: true }).click()
  await expect.poll(() => fs.existsSync(path.join(folder, 'NeverSink (woke).filter'))).toBe(true)
  expect(fakeApp.game.chat).toEqual([])

  // Back in the game: nothing has been typed, and the icon says what's waiting.
  fakeApp.focusGame(true)
  await expect(overlay.dockIcon('loot-filter')).toContainText('Reload')
  await expect(async () => {
    // Off and back on: the card opens on arriving, not on a mouse already there.
    await overlay.moveMouse(1000, 900)
    await overlay.hoverDockIcon('loot-filter')
    await expect(page.getByRole('button', { name: 'Reload now' }).last()).toBeVisible({ timeout: 2000 })
  }).toPass({ timeout: 20_000 })
  await expect(page.getByText('The game still uses your old filter.')).toBeVisible()
  await overlay.snap('reload waiting on the dock card')
  await overlay.moveMouse(1000, 900)
  await page.waitForTimeout(100)
  expect(fakeApp.game.chat).toEqual([])

  await overlay.pressHotkey('Alt + Shift + R')
  await expect.poll(() => fakeApp.game.chat).toEqual(['/itemfilter NeverSink (woke)'])
  await expect(overlay.dockIcon('loot-filter').filter({ hasText: 'Reload' })).toHaveCount(0)
})


test('back from a rule returns to the same pile, by button and by the mouse back button', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: 'Preview' }).click()
  await page.getByRole('button', { name: 'Real pile' }).click()
  await page.locator('[data-preview-area]').click()
  await page.getByRole('menuitemcheckbox', { name: 'Acts', exact: true }).click()
  await page.getByRole('button', { name: 'Reroll' }).click()
  await page.getByRole('button', { name: 'Reroll' }).click()
  const labels = page.locator('[class*="_drop_"]')
  await expect(labels.first()).toBeVisible()
  const ruled = page.locator('[class*="_drop_"]:not([title*="no rule"])')
  const pile = async () => await labels.evaluateAll(els => els.map(e => e.getAttribute('title') + e.textContent).join('|'))
  const before = await pile()
  // Hidden items are on by default, so the whole pile is there.
  expect(await labels.count()).toBe(40)

  const backButton = page.locator('[data-back-link]', { hasText: 'Preview' })
  await ruled.first().dispatchEvent('click')
  await expect(backButton).toBeVisible()
  await expect(labels).toHaveCount(0)
  await backButton.click()
  await expect(labels.first()).toBeVisible()
  expect(await pile()).toBe(before)
  await expect(backButton).toHaveCount(0)

  await ruled.first().dispatchEvent('click')
  await expect(backButton).toBeVisible()
  await page.getByRole('tab', { name: 'Rules' }).dispatchEvent('mouseup', { button: 3, bubbles: true })
  await expect(labels.first()).toBeVisible()
  expect(await pile()).toBe(before)
})


test('ladder: maps read by tier, border rules are marks, a band changes all its tiers', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters', 'neversink', '6-UBER-PLUS-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByPlaceholder('Filter groups').fill('maps')
  await page.getByRole('button', { name: 'Maps Maps › Normal', exact: true }).click()
  await expect(page.getByText('Black border', { exact: true })).toBeVisible()
  await expect(page.getByText('Hidden below this line')).toBeVisible()
  await expect(page.getByText('T11–13', { exact: true })).toBeVisible()
  await overlay.snap('maps ladder')

  // A band row edits all its tiers at once; Shown flips them all.
  await page.getByText('T11–13', { exact: true }).click()
  await expect(page.getByText(/Changes here go to all 3 tiers/)).toBeVisible()
  await page.getByRole('button', { name: 'Hidden', exact: true }).nth(1).click()
  await expect(page.getByRole('tab', { name: /^History/ })).toContainText('3')
  await page.getByRole('button', { name: /Save \+ reload/ }).click()
  const out = path.join(folder, 'NeverSink (woke).filter')
  await expect.poll(() => fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : '').toMatch(/^Show[^\n]*\$tier->maps_b_t12/m)
  await expect.poll(() => fakeApp.game.chat).toEqual(['/itemfilter NeverSink (woke)'])
})


test('ladder: show from a tier in one pick, and Maps to hide are plain switches', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters', 'neversink', '1-REGULAR.filter.gz'))))
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByPlaceholder('Filter groups').fill('maps')
  await page.getByRole('button', { name: 'Maps Maps › Normal', exact: true }).click()
  const pick = page.getByLabel('Lowest tier to show')
  await pick.selectOption({ label: 'T16+' })
  await expect(pick).toHaveValue('0')
  // Hiding every tier keeps the ladder (it doesn't turn into switches).
  await pick.selectOption({ label: 'Nothing (hide all)' })
  await expect(pick).toHaveValue('-1')
  await pick.selectOption({ label: 'T16+' })
  await expect(page.getByText('Hidden below this line')).toBeVisible()
  await overlay.snap('maps show from T16')

  await page.getByRole('button', { name: /^Maps to hide/ }).first().click()
  const corrupted = page.getByRole('switch', { name: 'Hide corrupted maps' }).first()
  await expect(corrupted).toHaveAttribute('aria-checked', 'false')
  await corrupted.click()
  await expect(corrupted).toHaveAttribute('aria-checked', 'true')
  await overlay.snap('maps to hide switches')

  await page.getByRole('button', { name: /Save \+ reload/ }).click()
  const out = path.join(folder, 'NeverSink (woke).filter')
  await expect.poll(() => fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : '').toMatch(/^Hide[^\n]*\$tier->corruptedmaphider/m)
  const text = fs.readFileSync(out, 'utf8')
  expect(text).toMatch(/^#Hide[^\n]*\$tier->mirroredmaphider/m)
  expect(text).toMatch(/^Show[^\n]*\$type->maps \$tier->maps_a_t16/m)
  expect(text).toMatch(/^Hide[^\n]*\$type->maps \$tier->maps_a_t15/m)
  await expect.poll(() => fakeApp.game.chat).toEqual(['/itemfilter NeverSink (woke)'])
})


test('Alt + F: Show this rule in the editor lands on its tier row', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/currency-divine.txt', 'Alt + F')
  const page = overlay.page
  // The rule button opens on its conditions (Guy's D, 2026-12-16: it was a "Rule:" fold).
  await page.locator('[data-altf-rule]').click()
  await page.getByRole('button', { name: 'Show this rule in the editor' }).click()
  await expect(page.getByRole('tab', { name: 'Rules' })).toBeVisible()
  const row = page.locator('[data-tiers~="t1exalted"]').first()
  await expect(row).toBeInViewport()
  await expect(page.getByText('Items in this tier', { exact: false }).first()).toBeVisible()
  await overlay.snap('alt f to editor tier')
})


test('a whole-class rule (tinctures) lists its bases, and one can be hidden on its own', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  // Regular: its item level 82+ tincture rule is on (Uber Plus Strict comments it out).
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters', 'neversink', '1-REGULAR.filter.gz'))))
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByPlaceholder('Filter groups').fill('tinct')
  await page.getByRole('button', { name: /^Endgame tinctures/ }).first().click()
  await page.locator('[data-tiers~="tinc82"]').first().click()
  await expect(page.getByText(/Pick which ones · \d+/)).toBeVisible()
  const chip = page.getByRole('button', { name: /Tincture$/ }).first()
  const base = (await chip.innerText()).trim()
  await chip.click()
  await expect(page.getByText(`Hid ${base}`)).toBeVisible()
  await overlay.snap('tincture picker')
  await page.getByRole('button', { name: /Save \+ reload/ }).click()
  const out = path.join(folder, 'NeverSink (woke).filter')
  await expect.poll(() => fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : '').toMatch(new RegExp(`^Hide[^\n]*\n(\t[^\n]*\n)*\tBaseType == "${base}"`, 'm'))
  await expect.poll(() => fakeApp.game.chat).toEqual(['/itemfilter NeverSink (woke)'])
})


test('prices: Apply only stages the moves; Save + reload writes them once', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters', 'neversink', '1-REGULAR.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), reloadWhenSafe: false }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^Prices/ }).click()
  const retier = page.getByRole('switch', { name: /Re-tier from poe.ninja prices/ })
  if (await retier.getAttribute('aria-checked') !== 'true') await retier.click()
  const apply = page.getByRole('button', { name: /^Apply \d+$/ })
  await expect(apply).toBeVisible({ timeout: 20_000 })
  await overlay.snap('prices tab apply')
  await apply.click()
  await expect(page.getByText('Unsaved', { exact: true })).toBeVisible()
  await expect(page.getByText(/not saved yet/).first()).toBeVisible()
  const out = path.join(folder, 'NeverSink (woke).filter')
  expect(fs.existsSync(out)).toBe(false)
  await page.getByRole('button', { name: /Save \+ reload/ }).click()
  await expect.poll(() => fs.existsSync(out)).toBe(true)
  await expect(page.getByText('Unsaved', { exact: true })).toBeHidden()
  await expect.poll(() => fakeApp.game.chat).toEqual(['/itemfilter NeverSink (woke)'])
})


// A window made taller than a tab's usual height: the tab's list fills it, no
// blank band under it (Prices drew a few rows, then empty floor). A window
// never resized keeps a short tab short.
test('prices: a taller window, the list fills it to the bottom', async ({ overlay, fakeApp }) => {
  // 700px fits any test screen and is well over a tab's own 36rem.
  await overlay.boot({ widgets: [{ ...lootFilter(filterFolder()), wokeSizes: { main: { h: 700 } } } as never] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^Prices/ }).click()
  await expect(page.getByRole('switch', { name: /Re-tier from poe.ninja prices/ })).toBeVisible()
  await expect.poll(() => tabGap(page, 'Re-tier from poe.ninja prices')).toBeLessThan(4)
  await overlay.snap('prices tab in a tall window')
  await page.getByRole('tab', { name: /^History/ }).click()
  await expect.poll(() => buildGap(page)).toBeLessThan(4)
})


test('a window never resized keeps a short tab short', async ({ overlay, fakeApp }) => {
  await overlay.boot({ widgets: [lootFilter(filterFolder())] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^History/ }).click()
  await expect(page.locator('[data-filter-history-tab]')).toBeVisible()
  expect(await buildGap(page)).toBeLessThan(4)
  const panel = (await page.locator('[data-w-panel]').filter({ has: page.locator('[data-filter-history-tab]') }).first().boundingBox())!
  // Its own rows' height, not stretched to the window's 85vh.
  const vh = page.viewportSize()!.height
  expect(panel.height).toBeLessThan(vh * 0.85 - 40)
})


test('prices: kept items list under Not moved, unlock in bulk, and both steps undo', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters', 'neversink', '1-REGULAR.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), reloadWhenSafe: false }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^Prices/ }).click()
  const retier = page.getByRole('switch', { name: /Re-tier from poe.ninja prices/ })
  if (await retier.getAttribute('aria-checked') !== 'true') await retier.click()
  const apply = page.getByRole('button', { name: /^Apply \d+$/ })
  await expect(apply).toBeVisible({ timeout: 20_000 })
  const wouldMove = Number((await apply.innerText()).replace(/\D/g, ''))
  const keepAll = page.getByRole('button', { name: 'Keep all where they are' })
  const kept = page.getByRole('button', { name: /^kept by you · \d+$/ })
  // Undo sits in the bar once a step is recorded, and takes back Keep all.
  const undo = page.getByRole('button', { name: /Undo\s*Ctrl/ })
  await keepAll.click()
  await expect(kept).toBeVisible()
  await undo.click()
  await expect(apply).toBeVisible()
  await expect(kept).toBeHidden()
  await keepAll.click()
  await expect(apply).toBeHidden()
  // Every kept item is listed and filterable, not just the first page.
  await kept.click()
  await expect(page.getByText(/^\d+ of \d+ picked$/)).toBeVisible()
  await overlay.snap('prices tab, not moved filtered to kept')
  // A held-back row shows the item's tooltip on hover, like the rows above it.
  await page.getByRole('checkbox', { name: /^Pick (?!every)/ }).first().locator('xpath=..').hover()
  await expect(page.getByRole('tooltip')).toBeVisible()
  await page.getByRole('checkbox', { name: 'Pick every item under Not moved' }).check()
  const unlock = page.getByRole('button', { name: /Unlock \d+/ })
  expect(Number((await unlock.innerText()).replace(/\D/g, ''))).toBeGreaterThanOrEqual(wouldMove)
  await unlock.click()
  await expect(apply).toBeVisible()
  await expect(kept).toBeHidden()
  // One step for the whole batch: its note's Undo locks them all again.
  const note = page.getByText(/^Prices can move/)
  await expect(note).toBeVisible()
  await note.locator('xpath=..').getByRole('button', { name: 'Undo', exact: true }).click()
  await expect(apply).toBeHidden()
  await expect(kept).toBeVisible()
})


test('prices: a would-move row can go to any tier, not just the one its price says', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters', 'neversink', '1-REGULAR.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), reloadWhenSafe: false }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^Prices/ }).click()
  const retier = page.getByRole('switch', { name: /Re-tier from poe.ninja prices/ })
  if (await retier.getAttribute('aria-checked') !== 'true') await retier.click()
  const apply = page.getByRole('button', { name: /^Apply \d+$/ })
  await expect(apply).toBeVisible({ timeout: 20_000 })
  await page.getByRole('checkbox', { name: /^Move / }).first().locator('xpath=..').click({ button: 'right' })
  await expect(page.getByText(/Move to Tier \d+ · price says/)).toBeVisible()
  await overlay.snap('prices row move to menu')
  const other = page.getByText(/^Move to Tier \d+$/).first()
  const label = (await other.innerText()).trim()
  await other.click()
  await expect(page.getByText(new RegExp(`^Moved .+ to ${label.replace('Move to ', '')}`))).toBeVisible()
  // Your own move: prices leave it there, under Not moved as kept by you.
  await expect(apply).toBeHidden()
  await expect(page.getByRole('button', { name: /^kept by you · 1$/ })).toBeVisible()
})

