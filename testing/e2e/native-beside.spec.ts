// What a tool does without its window in the native app: a price alert goes to
// Windows, a box of the page's own (Report an issue, the scan's area) brings the
// browser window up with no tool open, and the overlay's key works on a site.
// Run on the native side (spike/native/goldens/pages).
import type { Page } from '@playwright/test'
import { test, expect } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

type Told = { box?: boolean, alert?: string, body?: string }
// Before the page script is there: every word to the app, and a way to say one back.
const listen = (page: Page) => page.addInitScript(() => {
  const w = window as unknown as { told: Told[], line?: WebSocket }
  w.told = []
  const send = WebSocket.prototype.send
  WebSocket.prototype.send = function (m) {
    if (typeof m === 'string' && m[0] === '!') { w.line = this; w.told.push(JSON.parse(m.slice(1))) }
    send.call(this, m)
  }
})
const told = (page: Page) => page.evaluate(() => (window as unknown as { told: Told[] }).told)
const boxes = async (page: Page) => (await told(page)).flatMap(t => t.box ?? [])

test.beforeEach(async ({ page }) => {
  test.skip(!process.env.WOKE_NATIVE_HOST, 'the native side only')
  await listen(page)
  await page.setViewportSize({ width: 2560, height: 1440 })
})

for (const game of ['poe1', 'poe2'] as const) {
  const patch = (c: Record<string, unknown>) => { if (game === 'poe2') poe2League(c as never) }

  test(`a price alert goes to Windows once, with its item and price (${game})`, async ({ overlay, page }) => {
    if (game === 'poe2') await routePoe2(overlay)
    const watch = (name: string, below: number) => [{ type: 'Currency', name, variant: '', below }]
    const state = game === 'poe2' ? { poe2: { watchlist: watch('Chaos Orb', 60), minChaos: 5, typeFilter: '' } } : { watchlist: watch('Orb of Alchemy', 45) }
    // Its window is shut: alerts don't need it.
    await overlay.boot({ game, patch, widgets: [{ wmType: 'woke-market-tracker', wmWants: 'hide', wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 20, y: 12 }, view: 'watchlist', period: '24h', minChaos: 5, typeFilter: '', watchlist: [], ...state }] })
    const alerts = async () => (await told(page)).filter(t => t.alert)
    await expect.poll(alerts, { timeout: 20_000 }).toHaveLength(1)
    expect((await alerts())[0]).toEqual({
      alert: game === 'poe2' ? 'Chaos Orb' : 'Orb of Alchemy',
      body: expect.stringMatching(game === 'poe2' ? /^[\d.]+ ?ex is at or below your 60 ?ex alert$/ : /^[\d.]+ ?c is at or below your 45 ?c alert$/)
    })
    await page.waitForTimeout(1000)
    expect(await alerts()).toHaveLength(1)
  })

  test(`Report an issue from search is told while it's up (${game})`, async ({ overlay, page }) => {
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({ game, patch, widgets: [] })
    await overlay.pressHotkey('Ctrl + Space')
    const panel = overlay.widget('woke-search')
    const box = panel.getByRole('textbox', { name: 'Search', exact: true })
    await expect(box).toBeFocused()
    await box.fill('report')
    expect(await boxes(page)).toEqual([])
    await panel.getByRole('button', { name: /\sReport an issue\s*Bug or idea, on GitHub$/ }).click()
    await box.press('Enter')
    const dialog = page.getByRole('dialog', { name: 'Report an issue' })
    await expect(dialog).toBeVisible()
    await expect(panel).toBeHidden()
    expect(await boxes(page)).toEqual([true])
    await dialog.getByRole('button', { name: 'Cancel' }).click()
    await expect(dialog).toBeHidden()
    expect(await boxes(page)).toEqual([true, false])
  })

  test(`the overlay's key pressed on a site goes back to the game (${game})`, async ({ overlay, page, fakeApp }) => {
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({ game, patch, overlayActive: true })
    const away = () => fakeApp.received.filter(e => e.name === 'OVERLAY->MAIN::focus-game').length
    const press = (key: string) => page.evaluate((key) => {
      const { line } = window as unknown as { line: WebSocket }
      line.onmessage!(new MessageEvent('message', { data: '!' + JSON.stringify({ key }) }))
    }, key)
    const before = away()
    await press('Q')
    await page.waitForTimeout(200)
    expect(away()).toBe(before)
    await press('Shift + Space')
    await expect.poll(away).toBe(before + 1)
  })
}

test('PoE 2: Set scan area from the icon is told while its box is up', async ({ overlay, page, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, overlayActive: true, widgets: [{ wmType: 'woke-runeshape-scan', wmWants: 'hide', wmFlags: ['invisible-on-blur'] }] })
  await expect(page.locator('#overlay-window')).toBeAttached()
  fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::woke-dock', payload: { id: 'runeshape-scan', do: 'menu', arg: 'Set scan area' } } as never)
  await expect(page.getByTestId('runeshape-area-box')).toBeVisible()
  expect(await boxes(page)).toEqual([true])
  await page.getByTestId('runeshape-area-save').click()
  await expect.poll(() => boxes(page)).toEqual([true, false])
})
