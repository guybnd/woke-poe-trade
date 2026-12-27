// The native app keeps this page in a browser window that is hidden with no
// tool open. A tool the page opens by itself (a hotkey or an item handed to
// it, a link, a scan with something to say) has to be told at once, also from
// a hidden page: the window shows for it.
import type { Page } from '@playwright/test'
import { test, expect, fixtureText } from './harness'
import type { FakeApp } from '../fake-host/app'
import type { Overlay } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

test.skip(!!process.env.WOKE_NATIVE_HOST, 'plays the native app\'s side by hand, on the fake app')

type Game = 'poe1' | 'poe2'
// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Config = any
interface Opened { id: number, kind: string }

const listen = (page: Page) => page.addInitScript(() => {
  const w = window as unknown as { wokeNative: string[], told: unknown[] }
  w.wokeNative = ['menu', 'price-check']
  w.told = []
  // In the native test run the page's own script sets one too.
  let real: ((what: unknown) => void) | undefined
  Object.defineProperty(w, 'wokeTell', { get: () => (what: unknown) => { w.told.push(what); real?.(what) }, set: f => { real = f } })
})
const opened = (page: Page) => page.evaluate(() => (window as unknown as { told: Array<{ opened?: Opened }> }).told.flatMap(t => t.opened ? [t.opened.kind] : []))
const forget = (page: Page) => page.evaluate(() => { (window as unknown as { told: unknown[] }).told = [] })

const TYPES: Record<Game, string[]> = {
  poe1: ['woke-craft', 'woke-map-check', 'woke-trade-searches', 'woke-challenges', 'woke-essence-scan', 'woke-lab', 'woke-run-timer'],
  poe2: ['woke-craft', 'woke-map-check', 'woke-trade-searches', 'woke-runeshape-scan', 'woke-run-timer']
}

/** Over the game with every tool closed, and no frames as in a hidden window. */
async function boot (overlay: Overlay, page: Page, game: Game, overlayActive = false) {
  await listen(page)
  if (game === 'poe2') await routePoe2(overlay)
  const ids: Record<string, number> = {}
  await overlay.boot({
    game,
    overlayActive,
    patch: (c: Config) => {
      if (game === 'poe2') poe2League(c)
      for (const w of c.widgets) if (w.wmType !== 'menu') w.wmWants = 'hide'
      let next = Math.max(...c.widgets.map((w: Config) => w.wmId))
      for (const wmType of TYPES[game]) {
        let w = c.widgets.find((w: Config) => w.wmType === wmType)
        if (!w) c.widgets.push(w = { wmId: ++next, wmType, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['uninitialized'] })
        ids[wmType] = w.wmId
      }
    }
  })
  // Some open at their first start: all shut again, as the native dock does it.
  await page.waitForTimeout(1500)
  overlay.app.clearReceived()
  overlay.app.sendToOverlay({ name: 'MAIN->CLIENT::config-flush', payload: undefined })
  await overlay.app.waitForReceived('CLIENT->MAIN::config-flushed')
  const now = JSON.parse(overlay.app.lastSavedContents()!)
  for (const w of now.widgets) if (w.wmType !== 'menu') w.wmWants = 'hide'
  overlay.app.sendToOverlay({ name: 'MAIN->CLIENT::config-changed', payload: { contents: JSON.stringify(now) } })
  await page.waitForTimeout(500)
  await page.evaluate(() => { window.requestAnimationFrame = () => 0 })
  await forget(page)
  return ids
}
const key = (app: FakeApp, target: string) => { app.sendToOverlay({ name: 'MAIN->CLIENT::widget-action', payload: { target } }) }
const item = (app: FakeApp, target: string, text: string) => {
  app.sendToOverlay({ name: 'MAIN->CLIENT::item-text', payload: { target, clipboard: text, position: { x: 500, y: 500 }, focusOverlay: true } })
}
const ITEMS: Record<Game, { rare: string, map: string }> = {
  poe1: { rare: 'items/magic-ring.txt', map: 'items/map-rare-t16.txt' },
  poe2: { rare: 'poe2/WandRareItem.txt', map: 'poe2/RareWaystoneT15Corrupted.txt' }
}

for (const game of ['poe1', 'poe2'] as const) {
  test(`keys and items open their tool in a hidden page, and it says so (${game})`, async ({ overlay, fakeApp, page }) => {
    test.setTimeout(90_000)
    const ids = await boot(overlay, page, game)
    const opens = async (kind: string, by: () => void) => {
      await forget(page)
      by()
      await expect.poll(() => opened(page), { message: `${kind} opened` }).toEqual([kind])
    }
    await opens('woke-search', () => { key(fakeApp, 'woke-search-open') })
    await opens('woke-craft', () => { item(fakeApp, 'woke-craft-item', fixtureText(ITEMS[game].rare)) })
    await opens('woke-map-check', () => { item(fakeApp, 'woke-map-mods', fixtureText(ITEMS[game].map)) })
    await opens('item-check', () => { item(fakeApp, 'item-check', fixtureText(ITEMS[game].rare)) })
    if (game === 'poe1') {
      await opens('woke-challenges', () => { key(fakeApp, `woke-challenges:${ids['woke-challenges']}`) })
      // The scan can't start: the tool opens to say why.
      fakeApp.game.screenFile = null
      await opens('woke-essence-scan', () => { key(fakeApp, `woke-essence-scan:${ids['woke-essence-scan']}`) })
    } else {
      await opens('woke-runeshape-scan', () => { key(fakeApp, `woke-runeshape-scan:${ids['woke-runeshape-scan']}`) })
    }

    // Keys that work on the dock while you play open no window.
    await forget(page)
    if (game === 'poe1') key(fakeApp, `woke-lab:${ids['woke-lab']}:overlay`)
    key(fakeApp, `woke-run-timer:${ids['woke-run-timer']}:pause`)
    await page.waitForTimeout(500)
    expect(await opened(page)).toEqual([])
    expect(overlay.errors).toEqual([])
  })

  test(`a tool opened from another, and Settings, say so too (${game})`, async ({ overlay, fakeApp, page }) => {
    await boot(overlay, page, game, true)
    key(fakeApp, 'woke-search-open')
    await expect.poll(() => opened(page)).toEqual(['woke-search'])
    await forget(page)
    const box = overlay.widget('woke-search').getByRole('textbox', { name: 'Search', exact: true })
    await box.fill('Regex library')
    await expect(overlay.widget('woke-search').getByText('Regex library', { exact: true }).first()).toBeVisible()
    await box.press('Enter')
    await expect.poll(() => opened(page)).toContain('woke-regex-library')
    await forget(page)
    await overlay.widget('menu').locator('.fa-cog').click({ force: true })
    await expect.poll(() => opened(page)).toEqual(['settings'])
    expect(overlay.errors).toEqual([])
  })
}
