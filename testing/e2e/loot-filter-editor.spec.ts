// The loot filter editor on a NeverSink filter in a temp filter folder.
// Preview, style pickers, rules, history, the rule list, search and the first Alt + F cards.
import fs from 'fs'
import os from 'os'
import path from 'path'
import zlib from 'zlib'
import { test, expect, FIXTURES } from './harness'
import { filterFolder, lootFilter, openEditor } from './loot-filter-kit'

// Each test boots its own overlay: the file's tests can spread over workers.
test.describe.configure({ mode: 'parallel' })

test('preview drops a pile of loot through the filter, and compares with NeverSink as it came', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: 'Preview' }).click()
  // Every step by default: a few drops from each step, counted per step.
  await expect(page.getByRole('button', { name: 'Every step' })).toHaveAttribute('aria-pressed', 'true')
  await expect(page.getByText(/^Hidden \d+$/).first()).toBeVisible()
  await expect(page.getByText(/\d+ of \d+ shown/).first()).toBeVisible()
  await page.waitForTimeout(1500)
  await overlay.snap('loot shower, every step, T16')
  await page.getByRole('button', { name: 'Real pile' }).click()
  await expect(page.getByText(/\d+ of 40 shown/).first()).toBeVisible()
  // Let the labels finish falling.
  await page.waitForTimeout(1500)
  await overlay.snap('loot shower, T16')

  await page.locator('[data-preview-area]').click()
  await page.getByRole('menuitemcheckbox', { name: 'Acts', exact: true }).click()
  await page.getByRole('button', { name: 'Reroll' }).click()
  await expect(page.getByText(/\d+ of 40 shown/).first()).toBeVisible()

  // Compare: two grounds, the same pile.
  await page.getByLabel('Compare with').selectOption('untouched')
  await expect(page.getByText(/\d+ of 40 shown/)).toHaveCount(2)
  await page.getByText('Show hidden').click()
  await page.waitForTimeout(1500)
  await overlay.snap('loot shower compared with NeverSink as it came')
})


test('style editor: NeverSink sound pack, beam and minimap pickers; a pack sound is copied into the filter folder on save', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: 'Rules' }).click()
  await page.getByRole('button', { name: /^Beam/ }).first().click()
  await page.getByRole('button', { name: 'Red beam' }).first().click()
  await page.getByRole('button', { name: /^Map icon/ }).first().click()
  await page.getByRole('button', { name: 'Large icon', exact: true }).first().click()
  await page.getByRole('button', { name: 'Star icon' }).first().click()
  await page.getByRole('button', { name: /^Sound/ }).first().click()
  await page.getByLabel('Alert sound').first().selectOption('2currency.mp3')
  await overlay.snap('style editor with pack sound, beam and star icon')
  await expect.poll(() => fs.existsSync(path.join(folder, '2currency.mp3'))).toBe(true)
  await page.getByRole('button', { name: /^Save/ }).click()
  await expect.poll(() => {
    const out = path.join(folder, 'NeverSink (woke).filter')
    return fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : ''
  }).toContain('CustomAlertSoundOptional "2currency.mp3" 300')
})


test('rule builder, drag and drop between tiers, and presets end up in the saved filter', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page

  // A rule of your own: rare rings, big and purple.
  await page.getByRole('button', { name: 'New rule' }).click()
  const addClass = page.getByLabel('Add Item class')
  await addClass.fill('Rings')
  await addClass.press('Enter')
  await page.getByLabel('Add a condition').selectOption('Rarity')
  await page.getByRole('button', { name: /^Beam/ }).last().click()
  await page.getByRole('button', { name: 'Purple beam' }).click()
  await expect(page.getByText(/Catches \d+ of \d+ test items/)).toBeVisible()
  await overlay.snap('rule builder with a rare rings rule')

  // Drag Chaos Orb from its tier onto another one.
  await page.getByRole('button', { name: /^General currency\s*4 tiers$/ }).click()
  await page.getByRole('button', { name: /Tier 3/ }).click()
  await page.getByText('Chaos Orb', { exact: true }).last().dragTo(page.getByRole('button', { name: /Tier 2/ }))
  await expect(page.getByText('Moved Chaos Orb to Tier 2')).toBeVisible()

  // Presets.
  await page.getByRole('tab', { name: /Presets/ }).click()
  await page.getByRole('switch', { name: 'Show 6-socket items for the vendor' }).click()
  await overlay.snap('presets tab')

  await page.getByRole('button', { name: /^Save/ }).click()
  const out = path.join(folder, 'NeverSink (woke).filter')
  await expect.poll(() => fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : '').toContain('$type->woke->rule')
  const text = fs.readFileSync(out, 'utf8')
  expect(text).toMatch(/\$type->woke->rule[^\n]*\n(\t[^\n]*\n)*\tClass == "Rings"/)
  expect(text).toContain('PlayEffect Purple')
  expect(text).toContain('$type->woke->preset $tier->sixsockets')
  // Chaos Orb now listed in t2divine.
  expect(text).toMatch(/\$tier->t2divine[^\n]*\n(\t[^\n]*\n)*\tBaseType == [^\n]*"Chaos Orb"/)
})


test('look strip: text size and background reach every rule in the saved filter, and the preview follows', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page

  const size = page.getByRole('slider', { name: 'Text size' })
  await expect(size).toBeVisible()
  const divine = page.getByLabel('Preview').getByText('Divine Orb', { exact: true })
  const before = await divine.evaluate(e => parseFloat(getComputedStyle(e).fontSize))
  await size.fill('80')
  await page.getByRole('slider', { name: 'Background' }).fill('50')
  await expect.poll(() => divine.evaluate(e => parseFloat(getComputedStyle(e).fontSize))).toBeLessThan(before)
  await overlay.snap('look strip at 80% size, 50% background')
  // The filter is rebuilt once the slider settles.
  await expect(page.getByText('Unsaved', { exact: true })).toBeVisible()

  await page.getByRole('button', { name: /^Save/ }).click()
  const out = path.join(folder, 'NeverSink (woke).filter')
  await expect.poll(() => fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : '').toContain('$tier->t1exalted')
  const text = fs.readFileSync(out, 'utf8')
  // Divine's tier: 45 -> 36, white background at half alpha, sound and beam kept.
  expect(text).toMatch(/\$tier->t1exalted[^\n]*\n(\t[^\n]*\n)*\tSetFontSize 36\b/)
  expect(text).toMatch(/\$tier->t1exalted[^\n]*\n(\t[^\n]*\n)*\tSetBackgroundColor 255 255 255 128\b/)
  expect(text).toMatch(/\$tier->t1exalted[^\n]*\n(\t[^\n]*\n)*\tPlayEffect Red/)
})


test('presets: levelling weapons start from a build type, and a chip keeps or hides one type', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /Presets/ }).click()
  await page.getByRole('switch', { name: 'While levelling, only weapons for' }).click()
  await page.getByRole('button', { name: 'Bow', exact: true }).click()
  await expect(page.getByRole('button', { name: 'Bows', exact: true })).toHaveAttribute('aria-pressed', 'true')
  await expect(page.getByRole('button', { name: 'Wands', exact: true })).toHaveAttribute('aria-pressed', 'false')
  await page.getByRole('button', { name: 'Wands', exact: true }).click()
  await expect(page.getByText('Custom. Keeps 2 of 15 weapon types.')).toBeVisible()
  await expect(page.getByRole('button', { name: 'Bow', exact: true })).toHaveAttribute('aria-pressed', 'false')
  await page.getByRole('button', { name: 'Wands', exact: true }).scrollIntoViewIfNeeded()
  await overlay.snap('levelling weapons, custom')

  await page.getByRole('button', { name: /^Save/ }).click()
  const out = path.join(folder, 'NeverSink (woke).filter')
  await expect.poll(() => fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : '').toContain('$tier->otherweapons')
  const block = fs.readFileSync(out, 'utf8').split(/\r?\n(?=\S)/).find(b => b.includes('$tier->otherweapons '))!
  expect(block).toContain('"Claws"')
  expect(block).not.toContain('"Wands"')
  expect(block).not.toContain('"Bows"')
})


test('rules: add an item by search, move one from its menu, take one off, and the file agrees', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: 'Rules' }).click()
  await page.getByRole('button', { name: /Tier 1/ }).first().click()

  const add = page.getByPlaceholder('Add an item to this tier')
  await add.fill('chaos')
  await expect(page.getByRole('option', { name: /Chaos Orb.*now in .*Tier 3.*Move here/ })).toBeVisible()
  await overlay.snap('add item search')
  await add.press('Enter')
  await expect(page.getByText('Moved Chaos Orb to Tier 1')).toBeVisible()
  await expect(add).toHaveValue('')

  // Its menu draws each tier, and moving there works.
  await page.getByText('Divine Orb', { exact: true }).last().click({ button: 'right' })
  await expect(page.getByRole('menuitem', { name: 'Tier 2' })).toBeVisible()
  await overlay.snap('move to menu')
  await page.getByRole('menuitem', { name: 'Tier 2' }).click()
  await expect(page.getByText('Moved Divine Orb to Tier 2')).toBeVisible()

  await page.getByRole('button', { name: /Tier 1/ }).first().click()
  await page.getByRole('button', { name: 'Take Mirror of Kalandra off this tier' }).click()
  await expect(page.getByText('Took Mirror of Kalandra off Tier 1')).toBeVisible()

  // Unsaved is loud, and Ctrl + S saves it.
  await expect(page.getByText('Unsaved', { exact: true })).toBeVisible()
  await overlay.snap('unsaved footer')
  await page.keyboard.press('Control+s')
  await expect(page.getByText('Unsaved', { exact: true })).toBeHidden()
  const out = path.join(folder, 'NeverSink (woke).filter')
  await expect.poll(() => fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : '').toMatch(/\$tier->t1exalted[^\n]*\n(\t[^\n]*\n)*\tBaseType == "Chaos Orb"\r?\n/)
  const text = fs.readFileSync(out, 'utf8')
  expect(text).toMatch(/\$tier->t2divine[^\n]*\n(\t[^\n]*\n)*\tBaseType == "Divine Orb"/)
  expect(text).not.toMatch(/Mirror of Kalandra/)
})


test('history: a change shows before and after, a dot resets it, Ctrl + Z and the list undo it', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: 'Rules' }).click()
  await page.getByRole('button', { name: /Tier 1/ }).first().click()

  // The rule's size slider (the look strip's sliders come first).
  const slider = page.locator('input[type="range"][min="18"]').first()
  const start = await slider.inputValue()
  await slider.fill('20')
  await slider.dispatchEvent('change')
  // The dot on the setting takes it back to the filter's value.
  await page.getByRole('button', { name: 'Reset size' }).click()
  await expect(slider).toHaveValue(start)
  await slider.fill('20')
  await slider.dispatchEvent('change')
  await page.waitForTimeout(700)

  await page.getByRole('tab', { name: /^History/ }).click()
  await expect(page.getByText(new RegExp(`Tier 1: font size ${start} → 20`)).first()).toBeVisible()
  await overlay.snap('history')
  await page.getByRole('button', { name: 'Undo', exact: true }).first().click()
  await page.getByRole('tab', { name: 'Rules' }).click()
  await expect(slider).toHaveValue(start)
  await page.keyboard.press('Control+y')
  await expect(slider).toHaveValue('20')
  await page.locator('body').click({ position: { x: 5, y: 5 }, force: true }).catch(() => {})
  await page.keyboard.press('Control+z')
  await expect(slider).toHaveValue(start)
})


test('history: a Loot tab change says what moved and on which item, and opens to every value', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/3-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^Loot/ }).click()
  await page.locator('[data-loot-class="cards"]').click()
  const uniq = page.locator('[data-currency-cat="carduniq"]')
  await uniq.locator('[aria-expanded]').first().click({ position: { x: 12, y: 10 } })
  const star = uniq.locator('[data-loot-collect]').first()
  const card = (await star.getAttribute('aria-label'))!.replace(/^Collecting /, '')
  await star.click()
  await expect(star).toHaveAttribute('aria-pressed', 'true')
  await page.waitForTimeout(700)

  await page.getByRole('tab', { name: /^History/ }).click()
  const row = page.locator('[data-history-row]').first()
  await expect(row).toContainText(`${card} · Collecting (at least Normal)`)
  await expect(page.getByText('Changed currency weights')).toHaveCount(0)
  await row.click({ position: { x: 40, y: 10 } })
  await expect(page.locator('[data-history-detail]')).toContainText('Collecting')
  await overlay.snap('history, loot change open')
  await row.getByRole('button', { name: 'Undo', exact: true }).click()
  await expect(row.getByRole('button', { name: 'Redo to here' })).toBeVisible()
})


test('rules: pick several chips, move them together, hide them together, and see prices', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: 'Rules' }).click()
  await page.getByRole('button', { name: /Tier 3/ }).first().click()

  // A price on a priced item, highest first.
  await expect(page.locator('[title^="Click to pick"]').first()).toContainText('c')
  await overlay.snap('chips with prices')

  await page.getByText('Chaos Orb', { exact: true }).last().click()
  await page.getByText('Orb of Alchemy', { exact: true }).last().click()
  await expect(page.getByText('2 picked')).toBeVisible()
  await overlay.snap('bulk bar')

  await page.getByRole('toolbar', { name: 'Picked items' }).getByRole('button', { name: 'Move to' }).click()
  await page.getByRole('menuitem', { name: 'Tier 2' }).click()
  await expect(page.getByText('Moved 2 items to Tier 2')).toBeVisible()

  // Now in Tier 2: hide one by its own rule.
  await page.getByText('Chaos Orb', { exact: true }).last().click()
  await page.getByRole('toolbar', { name: 'Picked items' }).getByRole('button', { name: 'Hide' }).click()
  await expect(page.getByText('Hid 1 item')).toBeVisible()

  // Giving a hidden item its own look leaves it hidden.
  await page.getByText('Chaos Orb', { exact: true }).last().click()
  await page.getByRole('toolbar', { name: 'Picked items' }).getByRole('button', { name: 'Custom look' }).click()
  await expect(page.getByText(/Changes here go to the 1 item/)).toBeVisible()
  // The rule's size slider (the look strip's sliders come first).
  const slider = page.locator('input[type="range"][min="18"]').first()
  await slider.fill('30')
  await slider.dispatchEvent('change')

  await page.getByRole('button', { name: /^Save/ }).click()
  const out = path.join(folder, 'NeverSink (woke).filter')
  await expect.poll(() => fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : '').toMatch(/\$tier->t2divine[^\n]*\n(\t[^\n]*\n)*\tBaseType == [^\n]*"Orb of Alchemy"/)
  expect(fs.readFileSync(out, 'utf8')).toMatch(/Hide # \$type->woke->own [^\n]*\n(\t[^\n]*\n)*\tBaseType == "Chaos Orb"/)
})


test('rule list: drill down, back up, filter, switch, pin', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters', 'neversink', '1-REGULAR.filter.gz'))))
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: 'Rules' }).click()
  const crumbs = page.getByRole('navigation', { name: /Where you are/ })

  // It opens where the first group lives, and the top lists categories.
  await expect(crumbs).toContainText('Currency')
  await crumbs.getByRole('button', { name: 'All' }).click()
  await expect(page.getByRole('button', { name: /^Uniques/ }).first()).toBeVisible()
  await overlay.snap('rule list categories')

  await page.getByRole('button', { name: /^Currency/ }).first().click()
  await page.getByRole('button', { name: /^League/ }).click()
  await overlay.snap('rule list chapter')
  await page.getByRole('button', { name: /Essence/ }).first().click()
  await expect(page.getByText(/tiers ·/).first()).toContainText('tiers')
  await expect(crumbs).toContainText('League')

  // Backspace goes up a level from the list.
  await page.getByRole('button', { name: /Essence/ }).first().focus()
  await page.keyboard.press('Backspace')
  await expect(crumbs).not.toContainText('League')

  // The filter looks at every level and says where a match lives.
  await page.getByPlaceholder('Filter groups').fill('fossil')
  await expect(page.getByRole('button', { name: /Fossil/ }).first()).toBeVisible()
  await overlay.snap('rule list filter')
  await page.getByPlaceholder('Filter groups').fill('')

  // Endgame hides levelling; Both brings it back.
  await crumbs.getByRole('button', { name: 'All' }).click()
  await expect(page.getByRole('button', { name: /^Levelling/ })).toHaveCount(0)
  await page.getByRole('button', { name: 'Both', exact: true }).click()
  await expect(page.getByRole('button', { name: /^Levelling/ })).toBeVisible()

  // A pin shows at the top.
  await page.getByRole('button', { name: /^Divination cards/ }).first().click()
  await page.getByRole('button', { name: /^Pin / }).first().click()
  await crumbs.getByRole('button', { name: 'All' }).click()
  await expect(page.getByText('Pinned')).toBeVisible()

  // Campaign is your choice: nothing flips it back, and search says what it hides.
  const mode = (name: string) => page.getByRole('button', { name, exact: true })
  await mode('Campaign').click()
  await page.getByRole('tab', { name: 'Preview' }).click()
  await page.getByRole('tab', { name: 'Rules' }).click()
  await expect(mode('Campaign')).toHaveAttribute('aria-pressed', 'true')
  await page.getByPlaceholder('Filter groups').fill('fossil')
  await expect(page.getByText(/more outside Campaign/)).toBeVisible()
  await page.getByRole('button', { name: 'Show both' }).click()
  await expect(mode('Both')).toHaveAttribute('aria-pressed', 'true')
  await page.getByPlaceholder('Filter groups').fill('')
})


test('rule list: the keys move one row and keep working after each level', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters', 'neversink', '1-REGULAR.filter.gz'))))
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: 'Rules' }).click()
  const crumbs = page.getByRole('navigation', { name: /Where you are/ })
  const focused = () => page.evaluate(() => document.activeElement?.textContent?.trim() ?? '')
  await crumbs.getByRole('button', { name: 'All' }).click()

  const first = page.getByRole('button', { name: /^Currency/ }).first()
  await first.focus()
  await page.keyboard.press('ArrowDown')
  expect(await focused()).toMatch(/^Fragments and map items/)
  await page.keyboard.press('ArrowUp')
  expect(await focused()).toMatch(/^Currency/)

  // In, and the keys still work without touching the mouse.
  await page.keyboard.press('ArrowRight')
  await expect(crumbs).toContainText('Currency')
  await page.keyboard.press('ArrowDown')
  expect(await focused()).not.toBe('')
  expect(await page.evaluate(() => document.activeElement?.tagName)).toBe('BUTTON')
  await page.keyboard.press('Backspace')
  await expect(crumbs).not.toContainText('Currency')
  expect(await page.evaluate(() => document.activeElement?.tagName)).toBe('BUTTON')
  expect(await focused()).toMatch(/^Currency/)

  // Down from the filter box lands in this list, not elsewhere in the window.
  await page.getByPlaceholder('Filter groups').focus()
  await page.keyboard.press('ArrowDown')
  expect(await focused()).toMatch(/^Currency/)
})


test('rule list: an up row heads every folder, and the mouse back and forward buttons retrace folders', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters', 'neversink', '1-REGULAR.filter.gz'))))
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: 'Rules' }).click()
  const crumbs = page.getByRole('navigation', { name: /Where you are/ })
  const up = page.locator('[data-up]')
  const side = (button: number) => crumbs.dispatchEvent('mouseup', { button, bubbles: true })
  const upIsFirst = () => up.evaluate(el => el.parentElement?.firstElementChild === el)

  // It opens inside Currency with no steps taken: back still goes up, a folder at a time.
  await expect(crumbs).toContainText('Currency')
  await side(3)
  await side(3)
  await expect(page.getByRole('button', { name: /^Uniques/ }).first()).toBeVisible()
  // The top has nothing above it.
  await expect(up).toHaveCount(0)

  await page.getByRole('button', { name: /^Currency/ }).first().click()
  await expect(up).toHaveText('Back to All')
  expect(await upIsFirst()).toBe(true)
  await page.getByRole('button', { name: /^League/ }).click()
  await expect(crumbs).toContainText('League')
  await expect(up).toHaveText('Back to Currency')
  await overlay.snap('rule list up row')
  expect(await upIsFirst()).toBe(true)
  await page.getByRole('button', { name: 'Back to Currency' }).click()
  await expect(crumbs).not.toContainText('League')
  await expect(crumbs).toContainText('Currency')

  // Back retraces your steps: the up row came from League, so back returns there.
  await side(3)
  await expect(crumbs).toContainText('League')
  await side(3)
  await expect(crumbs).not.toContainText('League')
  await side(4)
  await expect(crumbs).toContainText('League')
  await side(3)
  await side(3)
  await expect(page.getByRole('button', { name: /^Uniques/ }).first()).toBeVisible()

  // A search on show is the page you're on: back closes it.
  await page.getByPlaceholder('Filter groups').fill('fossil')
  await expect(page.getByRole('button', { name: /Fossil/ }).first()).toBeVisible()
  await page.getByRole('button', { name: /Fossil/ }).first().dispatchEvent('mouseup', { button: 3, bubbles: true })
  await expect(page.getByPlaceholder('Filter groups')).toHaveValue('')
  await expect(page.getByRole('button', { name: /^Uniques/ }).first()).toBeVisible()
})


test('pasting a copied item into the search box opens its rule card', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: 'Rules' }).click()
  const box = page.getByPlaceholder(/paste one/)
  await box.evaluate((el, text) => {
    const data = new DataTransfer()
    data.setData('text', text)
    el.dispatchEvent(new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true }))
  }, fs.readFileSync(path.join(FIXTURES, 'items', 'currency-divine.txt'), 'utf8'))
  await expect(page.getByText('Filter rule for this item')).toBeVisible()
})


test('search: any item, drawn by the filter; on Preview it lands on the ground, elsewhere it opens its rule', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: 'Preview' }).click()
  await page.getByRole('button', { name: 'Real pile' }).click()
  const box = page.getByPlaceholder('Find any item, or paste one')
  const options = page.getByRole('listbox').getByRole('option')
  // A unique no rule names: it still comes up, under its own name.
  await box.fill('headhunt')
  await expect(options.filter({ hasText: /^Leather BeltHeadhunter ·/ })).toBeVisible()
  // Gear gets a rarity switch.
  await box.fill('vaal regalia')
  await expect(options.first()).toContainText('Rare ·')
  await page.getByRole('listbox').getByText('Normal', { exact: true }).click()
  await expect(options.first()).toContainText('Normal ·')

  // On Preview, a pick drops on the ground with the pile, marked, and stays through a reroll.
  await box.fill('divine orb')
  await expect(options.first()).toContainText(/currency/i)
  await box.press('Enter')
  await expect(box).toHaveValue('')
  const chip = page.getByTitle('Take Divine Orb off the ground')
  await expect(chip).toBeVisible()
  await expect(page.getByText(/\d+ of 41 shown/).first()).toBeVisible()
  await page.getByRole('button', { name: 'Reroll' }).click()
  await expect(page.getByText(/\d+ of 41 shown/).first()).toBeVisible()
  await page.waitForTimeout(800)
  await overlay.snap('item search on the preview ground')
  await chip.click()
  await expect(page.getByText(/\d+ of 40 shown/).first()).toBeVisible()

  // Elsewhere, a pick opens its rule.
  await page.getByRole('tab', { name: 'Presets' }).click()
  await box.fill('divine orb')
  await box.press('Enter')
  await expect(page.getByRole('tab', { name: 'Rules' })).toHaveAttribute('aria-selected', 'true')
  await expect(page.locator('[data-back-link]')).toHaveText('Presets')
  await expect(box).toHaveValue('')
})


test('Alt + F: a card alone for the hovered item, a key hides it', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/currency-divine.txt', 'Alt + F')
  const page = overlay.page
  await expect(page.getByText('Filter rule for this item')).toBeVisible()
  // The card shows alone: no editor tabs, no other windows.
  await expect(page.getByRole('tab', { name: 'Rules' })).toHaveCount(0)
  await overlay.snap('alt f card')
  const out = path.join(folder, 'NeverSink (woke).filter')

  // Hide it with the card's key; the file gets an own rule for that base.
  await page.getByRole('toolbar', { name: 'Quick fixes' }).getByRole('button', { name: /Hide/ }).click()
  await expect.poll(() => fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : '').toMatch(/Hide # \$type->woke->own [^\n]*\n(\t[^\n]*\n)*\tBaseType == "Divine Orb"/)
})

test('Alt + F: keys do nothing while the card is hidden behind another window', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/currency-divine.txt', 'Alt + F')
  const page = overlay.page
  const head = page.getByText('Filter rule for this item')
  await expect(head).toBeVisible()
  await head.click({ force: true })
  const hide = page.getByRole('toolbar', { name: 'Quick fixes' }).getByRole('button', { name: /Hide/ })
  await expect(hide).toBeEnabled()
  // The overlay's v-show hides it, still mounted: 1 must not hide the item.
  const win = page.locator('[data-wm-type="woke-loot-filter"]')
  await win.evaluate(e => { (e as HTMLElement).style.display = 'none' })
  await page.keyboard.press('1')
  await page.waitForTimeout(500)
  await win.evaluate(e => { (e as HTMLElement).style.display = '' })
  const out = path.join(folder, 'NeverSink (woke).filter')
  expect(fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : '').not.toMatch(/BaseType == "Divine Orb"[^\n]*\n[^#]*woke->own/)
  expect(fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : '').not.toMatch(/Hide # \$type->woke->own/)
  // On screen, it does.
  await head.click({ force: true })
  await page.keyboard.press('1')
  await expect.poll(() => fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : '').toMatch(/Hide # \$type->woke->own [^\n]*\n(\t[^\n]*\n)*\tBaseType == "Divine Orb"/)
})

test('Alt + F: Whole tier lists its items, picked ones move together, and the look rows switch on and off', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/currency-divine.txt', 'Alt + F')
  const page = overlay.page
  await expect(page.getByText('Filter rule for this item')).toBeVisible()

  await page.getByRole('button', { name: /^Whole tier/ }).click()
  await expect(page.getByText('Items in this tier · 2')).toBeVisible()
  await page.getByText('Mirror of Kalandra', { exact: true }).click()
  await expect(page.getByText('1 picked')).toBeVisible()
  await overlay.snap('alt f whole tier items')
  await page.getByRole('toolbar', { name: 'Picked items' }).getByRole('button', { name: 'Move to' }).click()
  await page.getByRole('menuitem').first().click()
  await expect(page.getByText(/^Moved Mirror of Kalandra to /)).toBeVisible()
  await expect(page.getByText('Items in this tier · 1')).toBeVisible()

  // The beam switch turns it off and back on to what it was.
  const beam = page.getByRole('switch', { name: 'Beam' })
  await expect(beam).toHaveAttribute('aria-checked', 'true')
  await beam.click()
  await expect(beam).toHaveAttribute('aria-checked', 'false')
  await beam.click()
  await expect(beam).toHaveAttribute('aria-checked', 'true')
  await expect(page.getByRole('button', { name: /^Beam.*Red/ })).toBeVisible()
  // A sound off with nothing before it comes on with a plain default.
  const sound = page.getByRole('switch', { name: 'Sound' })
  await sound.click()
  await expect(sound).toHaveAttribute('aria-checked', 'false')
  await sound.click()
  await expect(sound).toHaveAttribute('aria-checked', 'true')

  await page.getByRole('button', { name: /^Save/ }).click()
  const out = path.join(folder, 'NeverSink (woke).filter')
  // Mirror moved; Divine stays with its beam and sound as they were.
  await expect.poll(() => fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : '').toMatch(/\$tier->t1exalted[^\n]*\n(\t[^\n]*\n)*\tBaseType == "Divine Orb"\r?\n/)
  const text = fs.readFileSync(out, 'utf8')
  expect(text).toMatch(/\$tier->t2divine[^\n]*\n(\t[^\n]*\n)*\tBaseType == [^\n]*"Mirror of Kalandra"/)
  expect(text).toMatch(/\$tier->t1exalted[^\n]*\n(\t[^\n]*\n)*\tPlayAlertSound 6 300\r?\n\tPlayEffect Red\r?\n/)
})


test('Alt + F on a unique: a verdict line, plain value tiers, special rules folded', async ({ overlay, fakeApp }) => {
  // NeverSink's real Strict filter.
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/3-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), safetyNet: { on: false, minChaos: 20 } }] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/unique-three-step-assault.txt', 'Alt + F')
  const page = overlay.page
  await expect(page.getByText('Filter rule for this item')).toBeVisible()
  await expect(page.getByText('✓ Shows', { exact: true })).toBeVisible()
  await expect(page.getByText('NeverSink: All uniques › Low, hidden from Very strict up.')).toBeVisible()
  await expect(page.getByText('Value tier')).toBeVisible()
  for (const word of ['Top', 'High', 'Mid', 'Low']) await expect(page.getByRole('button', { name: new RegExp(`^${word}`) })).toBeVisible()
  // NeverSink's own tier names stay out of sight until asked for.
  await expect(page.getByText('Exuberimpresence')).toHaveCount(0)
  await page.getByRole('button', { name: /^Special rules/ }).click()
  await expect(page.getByRole('button', { name: /^Shaper and Elder/ })).toBeVisible()
  await page.getByRole('button', { name: /^By strictness/ }).click()
  await expect(page.locator('table').getByText('U+')).toBeVisible()
  await overlay.snap('alt f unique card')
})


test('Alt + F on a unique off the value ladder: its own tier leads, keys 2 and 3 step aside', async ({ overlay, fakeApp }) => {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/3-STRICT.filter.gz'))))
  await overlay.boot({ widgets: [{ ...lootFilter(folder), safetyNet: { on: false, minChaos: 20 } }] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/unique-prismweave.txt', 'Alt + F')
  const page = overlay.page
  await expect(page.getByText('NeverSink: All uniques › Early league, hidden from Uber plus up.')).toBeVisible()
  await expect(page.getByText('Early leaguenot a value tier')).toBeVisible()
  await expect(page.getByText('Pick a tier below to move it there.')).toBeVisible()
  const keys = page.getByRole('toolbar', { name: 'Quick fixes' })
  await expect(keys.getByRole('button', { name: /Lower/ })).toBeDisabled()
  await expect(keys.getByRole('button', { name: /Raise/ })).toBeDisabled()
  await overlay.snap('alt f off-ladder card')
})

