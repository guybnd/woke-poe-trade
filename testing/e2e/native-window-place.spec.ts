// In the native app the tools' windows are a browser window over the app's own. It lies only
// where the page says something is drawn, and takes the mouse there: anywhere else the dock's
// icons, their cards and the game have to get it. Here the app's own page script says it.
import fs from 'fs'
import { fileURLToPath } from 'url'
import type { Page } from '@playwright/test'
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { enter, poe2League, routePoe2 } from './poe2-world'

test.skip(!!process.env.WOKE_NATIVE_HOST, 'has the page script already')
test.use({ viewport: { width: 1707, height: 960 } })

const PARTS = fileURLToPath(new URL('../../spike/native/crates/pages/src/', import.meta.url))
const part = (name: string) => fs.readFileSync(PARTS + name, 'utf8')
const SHIM = part('shim.js').replace('native: [] }', "native: ['menu', 'price-check', 'woke-loot-filter', 'big-hit', 'tree-marks', 'scan-marks', 'notices'] }")
  .replace('/*unsaved*/', () => part('unsaved.js')).replace('/*holds*/', () => part('holds.js'))

type Spot = [number, number, number, number]
/** What the app was told since `from`: null is the whole window. */
const told = (page: Page, from = 0) => page.evaluate(from => (window as unknown as { placed: Array<Spot[] | null> }).placed.slice(from), from)
const native = (page: Page) => page.addInitScript({ content: `
  {
    const app = new EventTarget()
    window.placed = []
    app.postMessage = text => { if (text.startsWith('!{"shown"')) window.placed.push(JSON.parse(text.slice(1)).spots) }
    window.chrome = Object.assign(window.chrome ?? {}, { webview: app })
  }
  ${SHIM}
  new WebSocket('wss://woke.invalid/events')` })
const takes = (spots: Spot[] | null, x: number, y: number) => spots === null || spots.some(([l, t, w, h]) => x >= l && x < l + w && y >= t && y < t + h)

/** A tool's window is opened, as the app does it: by a change of the settings. */
async function openTool (overlay: Overlay) {
  overlay.app.clearReceived()
  overlay.app.sendToOverlay({ name: 'MAIN->CLIENT::config-flush', payload: undefined })
  await overlay.app.waitForReceived('CLIENT->MAIN::config-flushed')
  const now = JSON.parse(overlay.app.lastSavedContents()!)
  Object.assign(now.widgets.find((w: { wmType: string }) => w.wmType === 'woke-regex-library'), { wmWants: 'show', anchor: { pos: 'tl', x: 20, y: 12 } })
  overlay.app.sendToOverlay({ name: 'MAIN->CLIENT::config-changed', payload: { contents: JSON.stringify(now) } })
  await expect(overlay.widget('woke-regex-library').locator('[data-widget-drag]').first()).toBeVisible()
}

interface Icon { id: string, card?: { parts: Array<{ k: string, t?: string, n?: number, r: number[] }> } }
const BOSS = 'boss-runs'
for (const game of ['poe1', 'poe2'] as const) {
  test(`a click in a card the app draws leaves the mouse to the app (${game})`, async ({ overlay, fakeApp, page }) => {
    await native(page)
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({ overlayActive: true, game, patch: game === 'poe2' ? poe2League : undefined, widgets: [{ wmType: 'woke-boss-runs' }] })
    await openTool(overlay)
    await overlay.log(game === 'poe2' ? enter('Abyss_Pinnacle', 'The Well of Souls', 79) : [
      '2026/12/24 10:00:00 1 1186a8a3 [DEBUG Client 4567] Generating level 84 area "MapWorldsShapersRealm" with seed 99',
      "2026/12/24 10:00:01 2 1186a8a3 [INFO Client 4567] : You have entered The Shaper's Realm."
    ])
    const say = (what: object) => { fakeApp.sendToOverlay({ name: 'MAIN->OVERLAY::woke-dock', payload: { id: BOSS, ...what } } as never) }
    const hit = () => (fakeApp.received.filter(e => e.name === 'OVERLAY->MAIN::woke-dock').map(e => (e as unknown as { payload: { icons?: Icon[] } }).payload).filter(p => p.icons).at(-1)?.icons?.find(i => i.id === BOSS))
      ?.card?.parts.find(p => p.k === 'hit')
    await expect.poll(() => { say({ do: 'open', on: true }); return hit() != null }, { timeout: 15_000 }).toBe(true)
    await page.waitForTimeout(500)
    const from = (await told(page)).length
    say({ do: 'click', arg: String(hit()!.n) })
    await page.waitForTimeout(700)
    const since = await told(page, from)
    expect(since.filter(s => s === null), 'never the whole screen').toEqual([])
    expect(takes((await told(page)).at(-1)!, 853, 898), "the dock's icons get the mouse").toBe(false)

    // A real press holds it, so a window can be dragged fast, and its end lets go.
    const bar = (await overlay.widget('woke-regex-library').locator('[data-widget-drag]').first().boundingBox())!
    await page.mouse.move(bar.x + 8, bar.y + bar.height / 2)
    await page.mouse.down()
    await expect.poll(async () => (await told(page)).at(-1)).toBe(null)
    await page.mouse.up()
    await expect.poll(async () => (await told(page)).at(-1)).not.toBe(null)
  })

  test(`a note of the page stands above the app's icons and leaves them the mouse (${game})`, async ({ overlay, page }) => {
    await native(page)
    if (game === 'poe2') await routePoe2(overlay)
    await overlay.boot({ overlayActive: true, game, patch: game === 'poe2' ? poe2League : undefined })
    await expect(page.locator('[data-dock-row]')).toBeHidden()
    await openTool(overlay)
    const row = (await page.evaluate(() => { const r = document.querySelector('[data-dock-row]')!.getBoundingClientRect(); return { top: r.top, bottom: r.bottom } }))
    await overlay.widget('woke-regex-library').locator('[data-widget-drag]').first().click({ button: 'right' })
    await page.getByRole('menu').getByRole('menuitem', { name: 'Hide window' }).click()
    const note = page.getByRole('status').filter({ hasText: 'Window hidden.' })
    await expect(note).toBeVisible()
    await page.waitForTimeout(500)
    const box = (await note.boundingBox())!
    // The icons are in the row's place, less its rim.
    expect(row.bottom - row.top).toBeGreaterThan(25)
    expect(box.y + box.height).toBeLessThanOrEqual(row.top)
    const now = (await told(page)).at(-1)!
    expect(takes(now, box.x + box.width / 2, box.y + box.height / 2), 'the note itself is there').toBe(true)
    for (const y of [row.top + 3, (row.top + row.bottom) / 2]) expect(takes(now, box.x + box.width / 2, y), `the icons get the mouse at ${y}`).toBe(false)
  })
}
