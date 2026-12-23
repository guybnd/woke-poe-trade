// The loot filter editor on our own filter, saved into a temp filter folder.
// Preview, a rule of your own and its look, history, search and the first Alt + F cards.
import fs from 'fs'
import path from 'path'
import { test, expect, FIXTURES } from './harness'
import { filterFolder, lootFilter, openEditor } from './loot-filter-kit'

// Each test boots its own overlay: the file's tests can spread over workers.
test.describe.configure({ mode: 'parallel' })

test('preview drops a pile of loot through the filter, and compares with our base as it came', async ({ overlay, fakeApp }) => {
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
  await overlay.snap('loot shower compared with our base as it came')
})

test('a rule of your own: its conditions, sound, beam and map icon end up in the saved filter', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.locator('[data-loot-class="own"]').click()

  // Rare rings, with a purple beam, a large star and a sound of the pack.
  await page.getByRole('button', { name: 'New rule' }).click()
  const addClass = page.getByLabel('Add Item class')
  await addClass.fill('Rings')
  await addClass.press('Enter')
  await page.getByLabel('Add a condition').selectOption('Rarity')
  await page.getByRole('button', { name: /^Beam/ }).click()
  await page.getByRole('button', { name: 'Purple beam' }).click()
  await page.getByRole('button', { name: /^Map icon/ }).click()
  await page.getByRole('button', { name: 'Large icon', exact: true }).click()
  await page.getByRole('button', { name: 'Star icon' }).click()
  await page.getByRole('button', { name: /^Sound/ }).click()
  await page.getByLabel('Alert sound').selectOption('2currency.mp3')
  await expect(page.getByText(/Catches \d+ of \d+ test items/)).toBeVisible()
  await overlay.snap('rule builder with a rare rings rule')
  // The game plays the pack's sounds from the filter folder.
  await expect.poll(() => fs.existsSync(path.join(folder, '2currency.mp3'))).toBe(true)

  await page.getByRole('button', { name: /^Save/ }).click()
  const out = path.join(folder, 'NeverSink (woke).filter')
  await expect.poll(() => fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : '').toContain('$type->woke->rule')
  const rule = fs.readFileSync(out, 'utf8').split(/\r?\n(?=\S)/).find(b => b.includes('$type->woke->rule'))!
  expect(rule).toContain('Class == "Rings"')
  expect(rule).toContain('PlayEffect Purple')
  expect(rule).toMatch(/MinimapIcon 0 \w+ Star/)
  expect(rule).toContain('CustomAlertSoundOptional "2currency.mp3" 300')
})

// The sliders over the whole filter are gone: what someone set with them keeps
// applying until they press Back to 100%.
test('sliders set earlier still reach every rule in the saved filter, until Back to 100%', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { look: { on: true, size: 80, background: 50, colour: 100 } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  const out = path.join(folder, 'NeverSink (woke).filter')
  const saved = () => (fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : '').split(/\r?\n(?=\S)/).find(b => b.includes('$type->woke->rest $tier->currency')) ?? ''

  await page.getByRole('tab', { name: /^Style/ }).click()
  const old = page.locator('[data-loot-old-look]')
  await expect(old).toContainText('text size 80%, background 50%')
  await overlay.snap('style tab, sliders set earlier')
  await page.getByRole('button', { name: /^Save/ }).click()
  // The Currency rule: 38 -> 30, its background at half alpha.
  await expect.poll(saved).toMatch(/SetFontSize 30\b/)
  expect(saved()).toMatch(/SetBackgroundColor \d+ \d+ \d+ 1\d\d\b/)

  // Save + reload hides the window.
  await openEditor(overlay, fakeApp)
  await page.getByRole('tab', { name: /^Style/ }).click()
  await old.getByRole('button', { name: 'Back to 100%' }).click()
  await expect(old).toHaveCount(0)
  await page.getByRole('button', { name: /^Save/ }).click()
  await expect.poll(saved).toMatch(/SetFontSize 38\b/)
})

test('history: names your last change, and Undo and Redo step over it', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [{ ...lootFilter(folder, 3), presets: { currency: { on: true } } }] })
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
  const steps = page.locator('[data-filter-steps]')
  await expect(steps).toContainText(`Last change: ${card}`)
  await expect(page.locator('[data-filter-step-redo]')).toBeDisabled()
  await overlay.snap('history')
  // Step back, and forward again.
  await page.locator('[data-filter-step-undo]').click()
  await expect(steps).toContainText('Nothing to undo')
  await page.locator('[data-filter-step-redo]').click()
  await expect(steps).toContainText(`Last change: ${card}`)
})

test('pasting a copied item into the search box opens its rule card', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  const box = page.getByPlaceholder(/paste one/)
  await box.evaluate((el, text) => {
    const data = new DataTransfer()
    data.setData('text', text)
    el.dispatchEvent(new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true }))
  }, fs.readFileSync(path.join(FIXTURES, 'items', 'currency-divine.txt'), 'utf8'))
  await expect(page.getByText('Filter rule for this item')).toBeVisible()
})


test('search: any item, drawn by the filter; on Preview it lands on the ground', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: 'Preview' }).click()
  await page.getByRole('button', { name: 'Real pile' }).click()
  const box = page.getByPlaceholder('Find any item, or paste one')
  const options = page.getByRole('listbox').getByRole('option')
  // A unique comes up under its own name.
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
})


test('Alt + F: a card alone for the hovered item, a key hides it', async ({ overlay, fakeApp }) => {
  const folder = filterFolder()
  await overlay.boot({ widgets: [lootFilter(folder)] })
  await expect.poll(() => fakeApp.registeredHotkeys(), { timeout: 20_000 }).toContain('Alt+F')
  await overlay.copyItem('items/currency-divine.txt', 'Alt + F')
  const page = overlay.page
  await expect(page.getByText('Filter rule for this item')).toBeVisible()
  // The card shows alone: no editor tabs, no other windows.
  await expect(page.getByRole('tab', { name: 'Preview' })).toHaveCount(0)
  await overlay.snap('alt f card')
  const out = path.join(folder, 'NeverSink (woke).filter')

  // Hide it with the card's key and save; the file gets an own rule for that base.
  await page.locator('[data-card-key="0"]').click()
  await expect(page.locator('[data-filter-card-status]')).toContainText('Unsaved ·')
  await page.locator('[data-filter-card-save]').click()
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
  const verdict = page.locator('[data-altf-verdict]')
  await expect(page.locator('[data-card-key="0"]')).toBeEnabled()
  // The overlay's v-show hides it, still mounted: 0 must not hide the item.
  const win = page.locator('[data-wm-type="woke-loot-filter"]')
  await win.evaluate(e => { (e as HTMLElement).style.display = 'none' })
  await page.keyboard.press('0')
  await page.waitForTimeout(500)
  await win.evaluate(e => { (e as HTMLElement).style.display = '' })
  await expect(verdict).toContainText('Shows')
  // A new filter says "Unsaved changes"; a change of the card's own is counted after a dot.
  await expect(page.locator('[data-filter-card-status]')).not.toContainText('Unsaved ·')
  // On screen, it does.
  await head.click({ force: true })
  await page.keyboard.press('0')
  await expect(verdict).toHaveText('Hidden')
})
