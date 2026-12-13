// The price check's chips under the item name light up while they narrow the
// search and stay dim while they don't (Guy, 14 Dec: "must be highlighted when
// it is applying"). Corrupted Not and Corr both apply; Any doesn't. Checked on a
// magic ring in PoE 1 and PoE 2, where Magic, the corrupted chip and Not
// Catalysed all show.
import type { Locator, Page } from '@playwright/test'
import { test, expect } from './harness'
import type { Overlay } from './harness'

test.describe.configure({ mode: 'parallel' })

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }

async function fakeTrade (page: Page) {
  await page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  await page.route(/\/api\/trade2?\/search\//, (route) => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({ id: 'q', total: 0, result: [] })
  }))
}

// What a glance sees: the chip's background and text colour, with the mouse
// off it (a hovered chip brightens either way).
async function look (chip: Locator) {
  await chip.page().mouse.move(0, 0)
  return await chip.evaluate((el) => {
    const s = getComputedStyle(el)
    return `${s.backgroundColor} ${s.color}`
  })
}

async function checkChips (overlay: Overlay, label: string) {
  const panel = overlay.widget('price-check')
  const corrupted = panel.locator('[data-corrupted-chip]')
  const rarity = panel.locator('[data-rarity-chip]')
  const catalysed = panel.locator('[data-not-catalysed]')

  // A magic ring opens on Magic and Not (uncorrupted): both apply, so both are lit.
  await expect(rarity.locator('span.shown')).toHaveText('Magic')
  await expect(rarity).toHaveClass(/\bon\b/)
  await expect(corrupted.locator('span.shown')).toHaveText('Not')
  await expect(corrupted).toHaveClass(/\bon\b/)
  // Not Catalysed starts off: dim.
  await expect(catalysed).not.toHaveClass(/\bon\b/)
  const dim = await look(catalysed)
  await overlay.snap(`${label} chips as opened`)

  await catalysed.click()
  await expect(catalysed).toHaveClass(/\bon\b/)
  expect(await look(catalysed)).not.toBe(dim)

  // Corrupted: Not → Any (dim) → Corr (lit, red).
  const notLook = await look(corrupted)
  await corrupted.click()
  await expect(corrupted.locator('span.shown')).toHaveText('Any')
  await expect(corrupted).not.toHaveClass(/\bon\b/)
  const anyLook = await look(corrupted)
  expect(anyLook).not.toBe(notLook)
  await corrupted.click()
  await expect(corrupted.locator('span.shown')).toHaveText('Corr')
  await expect(corrupted).toHaveClass(/\bon\b/)
  await expect(corrupted).toHaveAttribute('data-search', 'corrupted')
  expect(await look(corrupted)).not.toBe(anyLook)

  // Rarity: Magic → Rare (lit) → Any (dim).
  const magicLook = await look(rarity)
  await rarity.click()
  await expect(rarity.locator('span.shown')).toHaveText('Rare')
  await expect(rarity).toHaveClass(/\bon\b/)
  await rarity.click()
  await expect(rarity.locator('span.shown')).toHaveText('Any')
  await expect(rarity).not.toHaveClass(/\bon\b/)
  expect(await look(rarity)).not.toBe(magicLook)
  await overlay.snap(`${label} chips flipped`)
}

// Hybrid (the game look) is the default theme; Modern is the plain look.
for (const theme of ['hybrid', 'modern']) {
  test(`PoE 1 magic ring, ${theme}: chips are lit while they apply, dim while they don't`, async ({ overlay }) => {
    await fakeTrade(overlay.page)
    await overlay.page.addInitScript(t => { localStorage.setItem('woke.theme', t) }, theme)
    await overlay.boot()
    await overlay.copyItem('items/magic-ring.txt')
    await checkChips(overlay, `poe1 ${theme}`)
  })

  test(`PoE 2 magic ring, ${theme}: chips are lit while they apply, dim while they don't`, async ({ overlay }) => {
    await fakeTrade(overlay.page)
    await overlay.page.addInitScript(t => { localStorage.setItem('woke.theme', t) }, theme)
    await overlay.boot({ game: 'poe2' })
    await overlay.copyItem('poe2/MagicRingLifeCast.txt')
    await checkChips(overlay, `poe2 ${theme}`)
  })
}

// The window as a rare first opens (Guy's PoE 2 wand, 14 Dec): a resized window
// hugs its filters until there are results, a "click a mod" hint shows while no
// mod is ticked, and the empty affix caps say "any".
const firstLook = (config: any) => { // eslint-disable-line @typescript-eslint/no-explicit-any
  const pc = config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check')
  pc.wokeWindowStyle = 'poe'
  pc.wokeNinjaInstant = false
  pc.wokeWindow = { x: 600, y: 20, h: 1000 }
}

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game} rare ring: the first look hugs its filters and says how to pick mods`, async ({ overlay }) => {
    await fakeTrade(overlay.page)
    await overlay.boot({ patch: firstLook, ...(game === 'poe2' ? { game: 'poe2' } : {}) })
    await overlay.copyItem(game === 'poe2' ? 'poe2/RareRingResLife.txt' : 'items/rare-ring.txt')
    const panel = overlay.widget('price-check')
    const win = overlay.page.locator('#price-window')
    await expect(panel.locator('[data-rarity-chip]')).toBeVisible()

    // No mod ticked: the hint shows. (Untick them all if the check ticked some.)
    const all = panel.locator('[data-all-box]')
    if (await all.getAttribute('aria-checked') !== 'false') await all.click()
    const hint = panel.locator('[data-pick-hint]')
    await expect(hint).toHaveText('click a mod to search for it')
    await expect(panel.locator('[data-affix-cap] input')).toHaveCount(2)
    for (const cap of await panel.locator('[data-affix-cap] input').all()) {
      await expect(cap).toHaveAttribute('placeholder', 'any')
    }
    // The saved 1000px is the most it grows to, not a tall empty frame.
    const height = (await win.boundingBox())!.height
    expect(height).toBeLessThan(900)
    await overlay.snap(`${game} first look`)

    // Ticking a mod drops the hint.
    await panel.locator('[data-stat-row]').filter({ hasText: /Resistance|Life/ }).first().click()
    await expect(hint).toHaveCount(0)
  })
}
