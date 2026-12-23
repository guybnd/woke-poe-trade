// Mouse shortcuts in the overlay (WOKEPOET-1039), both games:
// - Ctrl+click a price check mod line searches it alone, and Ctrl shows a lens;
// - paint to tick: hold on a mod and sweep, the mods glow, release sets them all;
// - middle-click a listing copies the trade site's whisper;
// - the mouse's Back button closes Settings, and over the price check goes back to the game.
import { readFileSync } from 'fs'
import type { Locator, Page } from '@playwright/test'
import { test, expect, pressButton } from './harness'
import { poe2Item, poe2League, routePoe2 } from './poe2-world'

test.describe.configure({ mode: 'parallel' })

// The Tooltip lines layout (PoE mode), where mods are lines and picked rows.
const poe = (config: any) => {
  const pc = config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check')
  pc.wokeWindowStyle = 'poe'
  pc.wokeNinjaInstant = false
}
const poe2 = (config: any) => { poe2League(config); poe(config) }
const bootGame = (game: 'poe1' | 'poe2', extra: Record<string, unknown> = {}) =>
  game === 'poe2' ? { game, patch: poe2, ...extra } : { patch: poe, ...extra }

// PoE 2's price check waits for the trade site's leagues.
const poe2Leagues = (page: Page) => page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))

const ITEM = { poe1: 'items/rare-body-armour-tiers.txt', poe2: 'poe2/ArmourHighValueRareItem.txt' } as const

// Plain mods (not a hybrid's line, not a split's part): all, not picked, picked.
const PLAIN = '[data-stat-row]:not(.w-poe-hybrid):not(.w-poe-child)'
const LINE = `.w-poe-line${PLAIN}`
const ROW = `.w-poe-row${PLAIN}`
// A mod by its place in the list (FiltersBlock's data-stat-row): its line or row.
const mod = (win: Locator, i: string) => win.locator(`[data-stat-row="${i}"]`)
const isPicked = (el: Locator) => el.evaluate(e => e.classList.contains('w-poe-row'))
const textOf = (el: Locator) => el.locator(':is(.w-poe-line-text, .w-poe-row-text)').first()

for (const game of ['poe1', 'poe2'] as const) {
  test(`Ctrl+click a mod line searches it alone, with a lens while Ctrl is held (${game})`, async ({ overlay }) => {
    if (game === 'poe2') await poe2Leagues(overlay.page)
    await overlay.boot(bootGame(game))
    await overlay.copyItem(ITEM[game])
    const win = overlay.page.locator('#price-window')
    await expect(win.locator(PLAIN).nth(2)).toBeVisible({ timeout: 20_000 })
    // Two picked and one not: pick lines, or unpick a row when every mod comes picked.
    while ((await win.locator(ROW).count()) < 2 && (await win.locator(LINE).count()) > 1) await textOf(win.locator(LINE).first()).click()
    if (!(await win.locator(LINE).count())) await textOf(win.locator(ROW).first()).click()
    const i = (await win.locator(LINE).first().getAttribute('data-stat-row'))!
    expect(await win.locator(ROW).count()).toBeGreaterThan(0)

    await overlay.page.keyboard.down('Control')
    await textOf(mod(win, i)).hover()
    await expect.poll(() => textOf(mod(win, i)).evaluate(el => getComputedStyle(el).cursor)).toContain('zoom-in')
    await textOf(mod(win, i)).click({ modifiers: ['Control'] })
    await overlay.page.keyboard.up('Control')

    // Only that mod searches now.
    await expect.poll(() => isPicked(mod(win, i))).toBe(true)
    await expect(win.locator('.w-poe-row:not(.w-poe-child)')).toHaveCount(1)
  })

  test(`paint to tick: hold on a mod, sweep, release sets them all (${game})`, async ({ overlay }) => {
    if (game === 'poe2') await poe2Leagues(overlay.page)
    await overlay.boot(bootGame(game))
    await overlay.copyItem(ITEM[game])
    const win = overlay.page.locator('#price-window')
    const all = win.locator(PLAIN)
    await expect(all.nth(2)).toBeVisible({ timeout: 20_000 })
    // Checked after: plain mods, not a total or the header's local defence (their clicks have rules of their own).
    const plain = win.locator(`${PLAIN}:not(.w-pc-local-row)`, { hasNotText: /\btotal\b/ })
    const first = all.nth(0)
    const startPicked = await isPicked(first)
    const a = (await textOf(first).boundingBox())!
    const c = (await textOf(all.nth(2)).boundingBox())!

    const page = overlay.page
    await page.mouse.move(a.x + 8, a.y + a.height / 2)
    await page.mouse.down()
    await page.mouse.move(c.x + 8, c.y + c.height / 2, { steps: 10 })
    // Mid-sweep: the mods glow with what they will become; nothing has changed yet.
    const swept = win.locator('.w-paint-swept')
    await expect.poll(() => swept.count()).toBeGreaterThan(1)
    await expect(swept.first()).toHaveAttribute('data-paint-to', startPicked ? 'off' : 'on')
    const ids = await swept.evaluateAll(els => els.map(e => (e as HTMLElement).dataset.statRow!))
    expect(await isPicked(first)).toBe(startPicked)
    await page.mouse.up()

    await expect(swept).toHaveCount(0)
    const plainIds = await plain.evaluateAll(els => els.map(e => (e as HTMLElement).dataset.statRow!))
    const checked = ids.filter(i => plainIds.includes(i))
    expect(checked.length).toBeGreaterThan(0)
    for (const i of checked) await expect.poll(() => isPicked(mod(win, i))).toBe(!startPicked)
  })

  test(`middle-click a listing copies its whisper (${game})`, async ({ overlay }) => {
    const whisper = (i: number) => `@Seller${i} Hi, I would like to buy your item listed for ${30 + i} in Standard`
    if (game === 'poe2') {
      await routePoe2(overlay, { listings: [0, 1, 2].map(i => ({ amount: 30 + i, currency: 'exalted', seller: `Seller${i}`, whisper: whisper(i) })) })
    } else {
      await fakeTrade(overlay.page, whisper)
    }
    await overlay.boot(game === 'poe2' ? { game, patch: poe2League } : {})
    await overlay.page.evaluate(() => {
      (window as any).__copied = []
      Object.defineProperty(navigator.clipboard, 'writeText', { configurable: true, value: async (t: string) => { (window as any).__copied.push(t) } })
    })
    await overlay.copyItem(game === 'poe2' ? poe2Item('RareRingResLife') : 'items/rare-body-armour-es.txt')
    const panel = overlay.widget('price-check')
    await expect(panel.locator('[data-pc-mod]').first()).toBeVisible({ timeout: 20_000 })
    const search = panel.getByRole('button', { name: 'Search', exact: true })
    if (await search.isVisible()) await pressButton(search)
    const rows = panel.locator('.w-pc-table tbody tr:has([data-seller-hover])')
    await expect(rows).toHaveCount(3, { timeout: 20_000 })
    const row = rows.nth(1)
    await row.locator('td').first().click({ button: 'middle' })
    await expect.poll(() => overlay.page.evaluate(() => (window as any).__copied)).toEqual([whisper(1)])
    await expect(row).toHaveAttribute('data-whisper-copied', '')
  })

  test(`mouse Back closes Settings, as Esc does (${game})`, async ({ overlay }) => {
    await overlay.boot(bootGame(game, { overlayActive: true }))
    await overlay.widget('menu').locator('.fa-cog').click()
    const settings = overlay.widget('settings')
    const inSettings = settings.getByText('Hotkeys', { exact: true }).first()
    await expect(inSettings).toBeVisible()
    await inSettings.evaluate(el => el.setAttribute('data-back-here', ''))
    await back(overlay.page, '[data-back-here]')
    await expect(inSettings).toBeHidden()
  })

  test(`mouse Back closes the price check, and on empty space goes back to the game (${game})`, async ({ overlay }) => {
    if (game === 'poe2') await poe2Leagues(overlay.page)
    await overlay.boot(bootGame(game))
    await overlay.copyItem(ITEM[game])
    const win = overlay.page.locator('#price-window')
    await expect(win).toBeVisible()
    await back(overlay.page, '#price-window')
    await expect(win).toBeHidden()

    // Nothing under the pointer: back to the game, as Esc.
    const sent = () => overlay.app.received.filter(e => e.name === 'OVERLAY->MAIN::focus-game').length
    const was = sent()
    await back(overlay.page, 'body')
    await expect.poll(sent).toBeGreaterThan(was)
  })
}

// The mouse's Back button (XButton1): Playwright's mouse has no side buttons.
const back = (page: Page, sel: string) => page.evaluate((s) => {
  const el = document.querySelector(s)!
  for (const type of ['mousedown', 'mouseup']) el.dispatchEvent(new MouseEvent(type, { button: 3, bubbles: true, cancelable: true }))
}, sel)

const LIMITS = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }
const ITEMS: unknown[] = JSON.parse(readFileSync(new URL('../fixtures/trade/listing-tiers.json', import.meta.url), 'utf-8'))

async function fakeTrade (page: Page, whisper: (i: number) => string) {
  await page.route('**/api/trade/search/**', route => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({ id: 'q', total: ITEMS.length, result: ITEMS.map((_, i) => `r${i}`) })
  }))
  await page.route('**/api/trade/fetch/**', route => route.fulfill({
    contentType: 'application/json',
    headers: LIMITS,
    body: JSON.stringify({
      result: ITEMS.map((item, i) => ({
        id: `r${i}`,
        item,
        listing: {
          indexed: new Date().toISOString(),
          price: { amount: 30 + i, currency: 'chaos' },
          account: { name: `Seller${i}#1`, lastCharacterName: `Seller${i}` },
          whisper: whisper(i)
        }
      }))
    })
  }))
}
