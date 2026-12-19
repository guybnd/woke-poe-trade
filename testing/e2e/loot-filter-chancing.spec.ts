// Chancing bases from today's prices (WOKEPOET-1045) on the Loot tab's own
// Chancing bases page (Guy 2026-12-18), in PoE 1 and PoE 2: the switch, the
// divine line, each base with the uniques a Chance Orb can make on it and its
// own tick, every name with its item tooltip (tip-audit gate). What's new's
// Show me opens the page.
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
// base is worth chancing.
const WEAPONS = JSON.stringify({ type: 'UniqueWeapon', lines: [{ name: 'Soul Taker', variant: 'Siege Axe', chaos: 2000, graph: FLAT }] })

function neverSinkFolder (): string {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-filters-'))
  fs.writeFileSync(path.join(folder, 'NeverSink.filter'), zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink/3-STRICT.filter.gz'))))
  return folder
}

test('PoE 1 Chancing bases page: bases at 2 div, the line moves the list, a base unticks, the filter has the rule', async ({ overlay, fakeApp }) => {
  test.slow()
  const recorded = fs.readFileSync(DENSE, 'utf8')
  await overlay.page.route('**/dense/overviews*', route => route.fulfill({
    contentType: 'application/json',
    body: recorded.replace(/\[\s*\{"type":"/, () => `[${WEAPONS},{"type":"`)
  }))
  const folder = neverSinkFolder()
  await overlay.boot({ widgets: [{ ...lootFilter(folder), presets: { currency: { on: true } } }] })
  await openEditor(overlay, fakeApp)
  const page = overlay.page
  await page.getByRole('tab', { name: /^Loot/ }).click()
  // Not on the Uniques page any more: a page of its own.
  await page.locator('[data-loot-class="uniques"]').click()
  await expect(page.locator('[data-loot-class="uniques"]')).toHaveAttribute('aria-pressed', 'true', { timeout: 20_000 })
  await expect(page.locator('[data-presets-chancing]')).toHaveCount(0)
  await expect(page.locator('[data-loot-class="chancing"]')).not.toContainText('Off')
  await page.locator('[data-loot-class="chancing"]').click()
  const card = page.locator('[data-presets-chancing]')
  await expect(card).toBeVisible({ timeout: 20_000 })
  await expect(card.getByRole('switch', { name: /bases worth chancing/ })).toHaveAttribute('aria-checked', 'true')
  await expect(card.getByRole('spinbutton', { name: 'Chancing line in divines' })).toHaveValue('2')
  const row = card.locator('[data-chancing-base]', { hasText: 'Siege Axe' })
  await expect(row).toBeVisible({ timeout: 20_000 })
  await expect(row).toContainText('Soul Taker')
  await expect(row).toContainText('100%')
  await card.scrollIntoViewIfNeeded()
  // No Runemastered or Runeforged base on the list.
  await expect(card.locator('[data-chancing-base]', { hasText: /Runemastered|Runeforged/ })).toHaveCount(0)
  await overlay.snap('poe1 chancing bases page at 2 div')

  // A line above Soul Taker's 11 div takes Siege Axe off the list.
  const box = card.getByRole('spinbutton', { name: 'Chancing line in divines' })
  await box.fill('20')
  await box.press('Enter')
  await expect(row).toHaveCount(0)
  await box.fill('2')
  await box.press('Enter')
  await expect(row).toBeVisible()

  // Unticked, Siege Axe stays listed, struck out (the rule leaving it out is
  // filter-chancing.test.ts); ticked again for the save below.
  const tick = row.getByRole('checkbox', { name: 'Show Siege Axe for chancing' })
  await tick.uncheck()
  await expect(row).not.toHaveAttribute('data-chancing-on')
  await expect(card.locator('[data-chancing-note]')).toContainText('1 switched off')
  await overlay.snap('poe1 chancing bases, Siege Axe unticked')
  await tick.check()
  await expect(row).toHaveAttribute('data-chancing-on', '')

  // Saved, the file has our rule with Siege Axe, and its pack sound.
  await page.getByRole('button', { name: /^Save/ }).click()
  const out = path.join(folder, 'NeverSink (woke).filter')
  const rule = () => {
    const text = fs.existsSync(out) ? fs.readFileSync(out, 'utf8') : ''
    return /Show # \$type->woke->chancing[^\n]*\n(\t[^\n]*\n)*/.exec(text)?.[0] ?? ''
  }
  await expect.poll(() => rule().includes('"Siege Axe"') && rule().includes('Rarity Normal'), { timeout: 20_000 }).toBe(true)
  await expect.poll(() => fs.existsSync(path.join(folder, '7chancing.mp3'))).toBe(true)
})

test('PoE 2 Chancing bases page: bases from PoE 2 prices', async ({ overlay, fakeApp }) => {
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
  await page.locator('[data-loot-class="chancing"]').click()
  const card = page.locator('[data-presets-chancing]')
  await expect(card).toBeVisible({ timeout: 20_000 })
  const row = card.locator('[data-chancing-base]', { hasText: 'Amethyst Ring' })
  await expect(row).toBeVisible({ timeout: 20_000 })
  await expect(row).toContainText('Original Sin')
  // Veilpiercer only drops from a boss: a Chance Orb can't make it.
  await expect(row).not.toContainText('Veilpiercer')
  await expect(card.locator('[data-chancing-base]', { hasText: /Runemastered|Runeforged/ })).toHaveCount(0)
  // Its own tick, in PoE 2 too.
  const tick = row.getByRole('checkbox', { name: 'Show Amethyst Ring for chancing' })
  await expect(tick).toBeChecked()
  await tick.uncheck()
  await expect(row).not.toHaveAttribute('data-chancing-on')
  await tick.check()
  await overlay.snap('poe2 chancing bases page')
})

test('What\'s new: Show me opens the Chancing bases page', async ({ overlay }) => {
  const folder = neverSinkFolder()
  await overlay.boot({ overlayActive: true, whatsNew: ['loot-chancing-bases'], widgets: [{ ...lootFilter(folder), presets: { currency: { on: true } } }] })
  const page = overlay.page
  await overlay.dockIcon('whats-new').click()
  await page.mouse.move(5, 5)
  await (await overlay.whatsNewLine('worth chancing')).getByRole('button', { name: 'Show me' }).click()
  const card = page.locator('[data-presets-chancing]')
  await expect(card).toBeVisible({ timeout: 20_000 })
  await expect(page.locator('[data-loot-class="chancing"]')).toHaveAttribute('aria-pressed', 'true')
  await expect(card).toHaveAttribute('data-goto-flashed', '', { timeout: 10_000 })
  await overlay.snap('What\'s new Show me flashes the chancing card')
})
