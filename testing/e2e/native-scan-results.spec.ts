// The native app draws a scan's results over the game: a Stacked decks hit goes
// to it instead of the page's popup, and it says when the read is a one-off.
import type { Page } from '@playwright/test'
import { test, expect, fixtureText } from './harness'
import type { Overlay } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

test.skip(!!process.env.WOKE_NATIVE_HOST, 'plays the native app\'s side by hand, on the fake app')

const DECKS = 'woke-stacked-decks'
let tick = 5725546
const card = (name: string) => `${tick++} 1186a8a3 [INFO Client 4567] : Card drawn from the deck: <divination>{${name}}`
const native = (page: Page) => page.addInitScript(() => { (window as { wokeNative?: string[] }).wokeNative = ['menu', 'price-check', 'big-hit'] })

async function bootDecks (overlay: Overlay, extra: Record<string, unknown> = {}) {
  const dense = JSON.parse(fixtureText('http/poe.ninja/poe1/api/economy/current/dense/overviews.json'))
  dense.currencyOverviews.find((o: { type: string }) => o.type === 'Currency').lines.push({ name: 'Stacked Deck', chaos: 3, graph: [0, 0, 0, 0, 0, 0, 0] })
  await overlay.page.route('**/poe.ninja/poe1/api/economy/current/dense/overviews*', route => route.fulfill({ json: dense }))
  await overlay.boot({
    patch: (config: { widgets: Array<{ wmType: string }> }) => {
      Object.assign(config.widgets.find(w => w.wmType === DECKS)!, { session: null, seenUntil: 0, hitDiv: 1, hitPopup: true, hitSound: false, ...extra })
    }
  })
  // Prices first: a hit is only a hit with them.
  await overlay.log([card('Rain of Chaos')])
  await overlay.hoverDockIcon('stacked-decks')
  await expect(overlay.dockIcon('stacked-decks').locator('[data-stat="spent"]')).toHaveText('3 c', { timeout: 15_000 })
}

test('PoE 1: a big hit goes to the native app, and the page draws none', async ({ overlay, fakeApp, page }) => {
  await native(page)
  await bootDecks(overlay)
  await overlay.log([card('The Doctor')])
  const { hit } = await fakeApp.waitForReceived('OVERLAY->MAIN::woke-dock')
  expect(hit).toMatchObject({ name: 'The Doctor', chaos: 900, deck: 2, chaosText: '5 div', sample: false })
  expect(hit.result).toBeCloseTo(894.5)
  expect(hit.resultText).toBe('+5 div')
  await expect(page.locator('[data-deck="big-hit"]')).toHaveCount(0)

  // The sample stays until you're back in the game.
  fakeApp.clearReceived()
  const icon = overlay.dockIcon('stacked-decks')
  await icon.click({ button: 'right', force: true })
  await icon.getByRole('menuitem', { name: 'Place the big-hit popup' }).click()
  expect((await fakeApp.waitForReceived('OVERLAY->MAIN::woke-dock')).hit).toMatchObject({ name: 'The Doctor', result: null, resultText: '—', sample: true })
  fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::focus-change', payload: { game: false, overlay: true, usingHotkey: false } })
  await page.waitForTimeout(300)
  fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::focus-change', payload: { game: true, overlay: false, usingHotkey: false } })
  await fakeApp.waitForReceived('OVERLAY->MAIN::woke-dock', p => p.hit === null)
  await expect(page.locator('[data-deck="big-hit"]')).toHaveCount(0)
})

test('PoE 1: with the popup off the native app hears nothing', async ({ overlay, fakeApp, page }) => {
  await native(page)
  await bootDecks(overlay, { hitPopup: false })
  await overlay.log([card('The Doctor')])
  await expect(overlay.dockIcon('stacked-decks').locator('[data-stat="opened"]')).toHaveText('2')
  expect(fakeApp.received.filter(e => e.name === 'OVERLAY->MAIN::woke-dock')).toEqual([])
})

test("PoE 1: today's app draws the popup itself and sends nothing", async ({ overlay, fakeApp, page }) => {
  await bootDecks(overlay)
  await overlay.log([card('The Doctor')])
  await expect(page.locator('[data-deck="big-hit"]')).toContainText('Deck 2')
  expect(fakeApp.received.filter(e => e.name === 'OVERLAY->MAIN::woke-dock')).toEqual([])
})

test('PoE 2: a read the native app started shows as Read once, and the page leaves it running', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, overlayActive: true, widgets: [{ wmType: 'woke-runeshape-scan', wmWants: 'show', wmFlags: ['invisible-on-blur'], hotkey: null, scanHotkey: 'Alt + Q', carryHotkey: null, resetHotkey: null }] })
  const win = overlay.widget('woke-runeshape-scan')
  const read = win.getByTestId('runeshape-tile-read')
  const watch = win.getByTestId('runeshape-tile-watch')
  const lit = async (r: boolean, w: boolean) => {
    await expect(read).toHaveAttribute('aria-pressed', String(r))
    await expect(watch).toHaveAttribute('aria-pressed', String(w))
  }
  const say = (data: Record<string, unknown>) => { fakeApp.sendToOverlay({ name: 'MAIN->CLIENT::woke-event', payload: { topic: 'runeshape-scan', data } }) }
  const stops = () => fakeApp.received.filter(e => e.name === 'CLIENT->MAIN::woke-request' && e.payload.op === 'runeshape-scan-stop').length
  await lit(false, false)

  // As in today's app, without the field: running is watching.
  say({ type: 'state', running: true })
  await lit(false, true)
  say({ type: 'state', running: false })
  await lit(false, false)

  say({ type: 'state', running: true, once: true })
  await lit(true, false)
  // A panel that comes and goes would end the page's own read 1.5 s later.
  say({ type: 'reading', reading: { data: { kind: 'rumours', lines: [] } } })
  say({ type: 'clear' })
  await overlay.page.waitForTimeout(3500)
  await lit(true, false)
  expect(stops()).toBe(0)

  // It turned into watching.
  say({ type: 'state', running: true, once: false })
  await lit(false, true)
  say({ type: 'state', running: false, once: false })
  await lit(false, false)
})
