// The native app puts a new page in the place of one whose tools are all
// closed, once that page says it holds nothing the next can't know. Here the
// app's own page script asks the real page.
import fs from 'fs'
import { fileURLToPath } from 'url'
import type { Page } from '@playwright/test'
import { test, expect } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

test.skip(!!process.env.WOKE_NATIVE_HOST, 'has the page script already')

const PARTS = fileURLToPath(new URL('../../spike/native/crates/pages/src/', import.meta.url))
const part = (name: string) => fs.readFileSync(PARTS + name, 'utf8')
const SHIM = part('shim.js').replace('native: [] }', "native: ['menu', 'price-check', 'woke-loot-filter', 'big-hit', 'tree-marks', 'scan-marks', 'notices'] }")
  .replace('/*unsaved*/', () => part('unsaved.js')).replace('/*holds*/', () => part('holds.js'))

type App = { ask: () => Promise<string | null> }
async function native (page: Page) {
  // The browser's channel to the app, with nobody at the other end.
  await page.addInitScript({ content: `
    {
      const app = new EventTarget()
      let answer = () => {}
      app.postMessage = text => { if (text.startsWith('!{"fresh"')) answer(JSON.parse(text.slice(1)).holds) }
      window.chrome = Object.assign(window.chrome ?? {}, { webview: app })
      window.nativeApp = { ask: () => new Promise(resolve => { answer = resolve; app.dispatchEvent(new MessageEvent('message', { data: '!{"fresh":true}' })) }) }
    }
    ${SHIM}
    new WebSocket('wss://woke.invalid/events')` })
}
const asked = (page: Page) => page.evaluate(() => (window as unknown as { nativeApp: App }).nativeApp.ask())

for (const [game, tool, field] of [['poe1', 'woke-wickerman', /Viscera/], ['poe2', 'woke-regex-library', /Filter|Search/]] as const) {
  test(`a page at rest makes room for a new one, one with a search in it doesn't (${game})`, async ({ overlay, page }) => {
    await native(page)
    if (game === 'poe2') await routePoe2(overlay)
    let id = 0
    await overlay.boot({
      overlayActive: true,
      game,
      patch: c => {
        if (game === 'poe2') poe2League(c)
        const has = c.widgets.find((w: { wmType: string }) => w.wmType === tool)
        id = has?.wmId ?? Math.max(...c.widgets.map((w: { wmId: number }) => w.wmId)) + 1
        if (!has) c.widgets.push({ wmId: id, wmType: tool, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['uninitialized'] })
      }
    })
    const set = async (wants: 'show' | 'hide') => {
      overlay.app.clearReceived()
      overlay.app.sendToOverlay({ name: 'MAIN->CLIENT::config-flush', payload: undefined })
      await overlay.app.waitForReceived('CLIENT->MAIN::config-flushed')
      const now = JSON.parse(overlay.app.lastSavedContents()!)
      now.widgets.find((w: { wmId: number }) => w.wmId === id).wmWants = wants
      overlay.app.sendToOverlay({ name: 'MAIN->CLIENT::config-changed', payload: { contents: JSON.stringify(now) } })
    }
    await set('show')
    const search = page.locator(`#widget-${id} input`).and(page.getByPlaceholder(field)).first()
    await expect(search).toBeVisible()
    await set('hide')
    await expect(search).toBeHidden()
    await expect.poll(() => asked(page), { timeout: 20_000 }).toBe(null)
    await set('show')
    await search.fill('a')
    await set('hide')
    await expect(search).toBeHidden()
    expect(await asked(page)).toBe('something typed')
    expect(overlay.errors).toEqual([])
  })
}
