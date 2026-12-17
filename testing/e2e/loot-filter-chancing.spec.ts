// Chancing bases from today's prices (WOKEPOET-1045) on the Loot tab's
// Uniques page, in PoE 1 and PoE 2: the switch, the divine line, and each
// base with the uniques a Chance Orb can make on it, every name with its
// item tooltip (tip-audit gate). What's new's Show me flashes the card.
import fs from 'fs'
import os from 'os'
import path from 'path'
import zlib from 'zlib'
import { fileURLToPath } from 'url'
import { test, expect, FIXTURES } from './harness'
import { lootFilter, openEditor } from './loot-filter-kit'
import { poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

const DENSE = fileURLToPath(new URL('../fixtures/http/poe.ninja/poe1/api/economy/current/dense/overviews.json', import.meta.url))
const FLAT = [0, 0, 0, 0, 0, 0, 0]
// Soul Taker is the only unique on Siege Axe: at 2,000c (11 div at 180c) the
// base is worth chancing. Mageblood at 150 div still leaves Heavy Belt under
// 2 div: it's well under 1% of chanced Heavy Belts.
const WEAPONS = JSON.stringify({ type: 'UniqueWeapon', lines: [{ name: 'Soul Taker', variant: 'Siege Axe', chaos: 2000, graph: FLAT }] })
const BELTS = JSON.stringify({ type: 'UniqueAccessory', lines: [{ name: 'Mageblood', variant: 'Heavy Belt', chaos: 27000, graph: FLAT }] })

function neverSinkFolder (): string {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/3-STRICT.filter.gz'))))
  return folder
}

test('PoE 1 Uniques page: chancing bases at 2 div, the line moves the list, the filter has the rule', async ({ overlay, fakeApp }) => {
  test.slow()
  const recorded = fs.readFileSync(DENSE, 'utf8')
  await overlay.page.route('**/dense/overviews*', route => route.fulfill({
    contentType: 'application/json',
    body: recorded.replace(/\[\s*\{"type":"/, () => `[${WEAPONS},${BELTS},{"type":"`)
  }))
  const folder = neverSinkFolder()
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^Loot/ }).click()
  await page.locator('[data-loot-class="uniques"]').click()
  const card = page.locator('[data-presets-chancing]')
  await expect(card).toBeVisible({ timeout: 20_000 })
  await expect(card.getByRole('switch', { name: /bases worth chancing/ })).toHaveAttribute('aria-checked', 'true')
  await expect(card.getByRole('spinbutton', { name: 'Chancing line in divines' })).toHaveValue('2')
  const row = card.locator('[data-chancing-base]', { hasText: 'Siege Axe' })
  await expect(row).toBeVisible({ timeout: 20_000 })
  await expect(row).toContainText('Soul Taker')
  await expect(row).toContainText('100%')
  await expect(card.locator('[data-chancing-base]', { hasText: 'Heavy Belt' })).toHaveCount(0)
  await card.scrollIntoViewIfNeeded()
  await overlay.snap('poe1 uniques page, chancing bases at 2 div')

  // A lower line takes in Heavy Belt, Mageblood first among its uniques.
  const box = card.getByRole('spinbutton', { name: 'Chancing line in divines' })
  await box.fill('0.25')
  await box.press('Enter')
  const belt = card.locator('[data-chancing-base]', { hasText: 'Heavy Belt' })
  await expect(belt).toBeVisible()
  await expect(belt.locator('[data-item-tip]').nth(1)).toContainText('Mageblood')
  await overlay.snap('poe1 uniques page, chancing bases at 0.25 div')

  // Saved, the file has our rule and NeverSink's chancing tiers are off.
  await page.getByRole('button', { name: /^Save/ }).click()
  await expect.poll(() => {
    const out = path.join(folder, 'NeverSink (woke).filter')
    const text = fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : ''
    const rule = /Show # \$type->woke->chancing[^\n]*\n(\t[^\n]*\n)*/.exec(text)?.[0] ?? ''
    return rule.includes('"Heavy Belt"') && rule.includes('"Siege Axe"') && rule.includes('Rarity Normal')
  }, { timeout: 20_000 }).toBe(true)
  // Its pack sound is copied next to the filter.
  await expect.poll(() => fs.existsSync(path.join(folder, '7chancing.mp3'))).toBe(true)
})

test('PoE 2 Uniques page: chancing bases from PoE 2 prices', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  // Original Sin on Amethyst Ring at 50 divines (poe.ninja's PoE 2 lines are in divines).
  await overlay.page.route('**/poe.ninja/poe2/api/economy/stash/current/item/overview*', route => {
    const type = new URL(route.request().url()).searchParams.get('type') ?? ''
    if (type !== 'UniqueAccessories') return route.fallback()
    const json = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'poe2-ninja', 'UniqueAccessories.json'), 'utf8'))
    json.lines.push({ id: 9001, name: 'Original Sin', baseType: 'Amethyst Ring', primaryValue: 50, listingCount: 40 })
    return route.fulfill({ json })
  })
  await overlay.page.setViewportSize({ width: 1920, height: 1080 })
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-loot-filter', wmFlags: ['invisible-on-blur'], sampleHotkey: 'Alt + F', editorHotkey: 'Alt + Shift + F' }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await expect(page.locator('[data-loot-class="currency"]')).toHaveAttribute('aria-pressed', 'true', { timeout: 20_000 })
  await page.locator('[data-loot-class="uniques"]').click()
  const card = page.locator('[data-presets-chancing]')
  await expect(card).toBeVisible({ timeout: 20_000 })
  const row = card.locator('[data-chancing-base]', { hasText: 'Amethyst Ring' })
  await expect(row).toBeVisible({ timeout: 20_000 })
  await expect(row).toContainText('Original Sin')
  // Veilpiercer only drops from a boss: a Chance Orb can't make it.
  await expect(row).not.toContainText('Veilpiercer')
  await card.scrollIntoViewIfNeeded()
  await overlay.snap('poe2 uniques page, chancing bases')
})

test('What\'s new: Show me opens the Uniques page and flashes the chancing card', async ({ overlay }) => {
  const folder = neverSinkFolder()
  await overlay.boot({ overlayActive: true, whatsNew: ['loot-chancing-bases'], widgets: [{ ...lootFilter(folder), presets: { currency: { on: true } } }] })
  const page = overlay.page
  await overlay.dockIcon('whats-new').click()
  await page.mouse.move(5, 5)
  await (await overlay.whatsNewLine('worth chancing')).getByRole('button', { name: 'Show me' }).click()
  const card = page.locator('[data-presets-chancing]')
  await expect(card).toBeVisible({ timeout: 20_000 })
  await expect(card).toHaveAttribute('data-goto-flashed', '', { timeout: 10_000 })
  await overlay.snap('What\'s new Show me flashes the chancing card')
})
