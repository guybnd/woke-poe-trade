// Mouse shortcuts in the overlay (WOKEPOET-1039), both games:
// - Ctrl+click a price check mod line searches it alone, and Ctrl shows a lens;
// - paint to tick: hold on a line and sweep, the lines glow, release picks them all;
// - middle-click a listing copies the trade site's whisper;
// - the mouse's Back button closes a panel (Settings), else goes back to the game.
import { test, expect, type Page } from './harness'

test.describe.configure({ mode: 'parallel' })

const poe = (config: any) => {
  const pc = config.widgets.find((w: { wmType: string }) => w.wmType === 'price-check')
  pc.wokeWindowStyle = 'poe'
  pc.wokeNinjaInstant = false
}

const ITEM = { poe1: 'items/rare-body-armour-tiers.txt', poe2: 'poe2/RareItem.txt' } as const
const RATE = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:1:0', 'x-rate-limit-ip-state': '1:1:0' }

async function routeTrade (page: Page, game: 'poe1' | 'poe2') {
  const api = game === 'poe2' ? 'trade2' : 'trade'
  if (game === 'poe2') await page.route('**/api/trade2/data/leagues', route => route.fulfill({ json: { result: [{ id: 'Standard', realm: 'poe2', text: 'Standard' }] } }))
  await page.route(`**/api/${api}/search/**`, route => route.fulfill({
    contentType: 'application/json', headers: RATE,
    body: JSON.stringify({ id: 'q1', total: 3, result: ['a1', 'a2', 'a3'] })
  }))
  await page.route(`**/api/${api}/fetch/**`, route => route.fulfill({
    contentType: 'application/json', headers: RATE,
    body: JSON.stringify({
      result: route.request().url().split('/fetch/')[1].split('?')[0].split(',').map((id, i) => ({
        id,
        item: { ilvl: 84, properties: [] },
        listing: {
          indexed: '2026-12-01T00:00:00Z',
          price: { type: '~price', amount: 10 + i, currency: 'chaos' },
          account: { name: `seller${i}#1`, lastCharacterName: `Seller${i}`, online: { league: 'Standard' } },
          whisper: `@Seller${i} Hi, I would like to buy your item listed for ${10 + i} chaos in Standard`
        }
      }))
    })
  }))
}

const pickedRows = (page: Page) => page.locator('#price-window .w-poe-row')

for (const game of ['poe1', 'poe2'] as const) {
  test(`Ctrl+click a mod line searches it alone, with a lens while Ctrl is held (${game})`, async ({ overlay }) => {
    await overlay.boot(game === 'poe2' ? { game, patch: poe } : { patch: poe })
    await overlay.copyItem(ITEM[game])
    const win = overlay.page.locator('#price-window')
    const lines = win.locator('.w-poe-line:not(.w-poe-hybrid)')
    await expect(lines.nth(1)).toBeVisible()
    // Pick one line first: Ctrl+click on another must leave only that one.
    await lines.nth(0).click()
    await expect(pickedRows(overlay.page)).not.toHaveCount(0)
    const target = win.locator('.w-poe-line:not(.w-poe-hybrid)').first()
    const text = (await target.locator('.w-poe-line-text').innerText()).trim()

    await overlay.page.keyboard.down('Control')
    await target.hover()
    await expect.poll(() => target.evaluate(el => getComputedStyle(el).cursor)).toContain('zoom-in')
    await target.click({ modifiers: ['Control'] })
    await overlay.page.keyboard.up('Control')

    await expect(pickedRows(overlay.page)).toHaveCount(1)
    await expect(pickedRows(overlay.page).first()).toContainText(text.split('\n')[0].slice(0, 12))
  })

  test(`paint to tick: hold on a line, sweep, release picks them all (${game})`, async ({ overlay }) => {
    await overlay.boot(game === 'poe2' ? { game, patch: poe } : { patch: poe })
    await overlay.copyItem(ITEM[game])
    const win = overlay.page.locator('#price-window')
    const lines = win.locator('.w-poe-line:not(.w-poe-hybrid)')
    await expect(lines.nth(2)).toBeVisible()
    const before = await pickedRows(overlay.page).count()
    const a = (await lines.nth(0).boundingBox())!
    const c = (await lines.nth(2).boundingBox())!

    await overlay.page.mouse.move(a.x + a.width / 2, a.y + a.height / 2)
    await overlay.page.mouse.down()
    await overlay.page.mouse.move(c.x + c.width / 2, c.y + c.height / 2, { steps: 8 })
    // Mid-sweep: the three lines are framed, nothing is picked yet.
    await expect(win.locator('.w-paint-swept[data-paint-to="on"]')).toHaveCount(3)
    expect(await pickedRows(overlay.page).count()).toBe(before)
    await overlay.page.mouse.up()

    await expect(win.locator('.w-paint-swept')).toHaveCount(0)
    await expect(pickedRows(overlay.page)).toHaveCount(before + 3)
  })

  test(`middle-click a listing copies its whisper (${game})`, async ({ overlay }) => {
    await routeTrade(overlay.page, game)
    await overlay.boot(game === 'poe2' ? { game, patch: poe } : { patch: poe })
    await overlay.page.evaluate(() => {
      (window as any).__copied = []
      Object.defineProperty(navigator.clipboard, 'writeText', { configurable: true, value: async (t: string) => { (window as any).__copied.push(t) } })
    })
    await overlay.copyItem(ITEM[game])
    const row = overlay.page.locator('#price-window .w-pc-table tbody tr', { hasText: '10' }).first()
    await expect(row).toBeVisible({ timeout: 20_000 })
    await row.click({ button: 'middle' })
    await expect.poll(() => overlay.page.evaluate(() => (window as any).__copied)).toEqual(['@Seller0 Hi, I would like to buy your item listed for 10 chaos in Standard'])
    await expect(row).toHaveAttribute('data-whisper-copied', '')
  })

  test(`mouse Back closes Settings, and on the price check goes back to the game (${game})`, async ({ overlay }) => {
    await overlay.boot(game === 'poe2' ? { game, overlayActive: true, patch: poe } : { overlayActive: true, patch: poe })
    await overlay.widget('menu').locator('.fa-cog').click()
    const settings = overlay.widget('settings')
    await expect(settings).toBeVisible()
    const back = (sel: string) => overlay.page.evaluate((s) => {
      const el = document.querySelector(s)!
      for (const type of ['mousedown', 'mouseup']) el.dispatchEvent(new MouseEvent(type, { button: 3, bubbles: true, cancelable: true }))
    }, sel)
    await back('[data-wm-type="settings"]')
    await expect(settings).toBeHidden()

    overlay.app.focusGame(true)
    await overlay.copyItem(ITEM[game])
    await expect(overlay.page.locator('#price-window')).toBeVisible()
    const sent = () => overlay.app.received.filter(e => e.name === 'OVERLAY->MAIN::focus-game').length
    const was = sent()
    await back('#price-window')
    await expect.poll(sent).toBeGreaterThan(was)
  })
}
