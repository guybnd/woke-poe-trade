// With nothing switched on that needs it (spike/native/PAGE-NEEDS.md), the
// native app starts the tools' page only for a tool: opened from the dock, or
// by a key or an item, which wait until the page listens. None may be lost,
// also when the code of its tool isn't there yet. How long that takes from the
// start of the page is in the output.
import type { Page } from '@playwright/test'
import { test, expect, fixtureText } from './harness'
import type { Overlay } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

test.skip(!!process.env.WOKE_NATIVE_HOST, 'plays the native app\'s side by hand, on the fake app')

type Game = 'poe1' | 'poe2'
// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Any = any

/** What waits is said as soon as the page listens (crates/app/src/tools.rs, `Said::Ready`). */
const APP = `if (location.host) {
  window.wokeNative = ['menu', 'price-check', 'woke-loot-filter', 'big-hit', 'tree-marks', 'scan-marks', 'notices']
  window.wokeTell = () => {}
  // The dock's part of the page listens only then, once its code is there.
  window.chrome = Object.assign(window.chrome ?? {}, { webview: Object.assign(new EventTarget(), { postMessage () {} }) })
  const Real = window.WebSocket, words = JSON.parse(sessionStorage.getItem('waits') ?? '[]')
  window.WebSocket = class extends Real {
    send (text) {
      super.send(text)
      if (!String(text).includes('CLIENT->MAIN::used-recently') || window.listensAt) return
      window.listensAt = performance.now()
      for (const w of words) this.dispatchEvent(new MessageEvent('message', { data: JSON.stringify(w) }))
    }
  }
  const look = () => {
    const kind = sessionStorage.getItem('for')
    const e = kind && document.querySelector('#overlay-window > [data-wm-type="' + kind + '"]')
    if (e && getComputedStyle(e).display !== 'none' && [...e.querySelectorAll('*')].some(x => { const r = x.getBoundingClientRect(); return r.width > 90 && r.height > 18 })) window.drawnAt = performance.now()
    else requestAnimationFrame(look)
  }
  requestAnimationFrame(look)
}`
const drawn = (page: Page) => page.evaluate(() => ({ at: (window as Any).drawnAt as number | undefined, listens: (window as Any).listensAt as number | undefined }))

const key = (target: string) => ({ name: 'MAIN->CLIENT::widget-action', payload: { target, focusOverlay: true } })
const item = (target: string, file: string) => ({ name: 'MAIN->CLIENT::item-text', payload: { target, clipboard: fixtureText(file), position: { x: 500, y: 500 }, focusOverlay: true, pressedMs: 0 } })
const dock = (id: string, what: string, arg: string) => ({ name: 'MAIN->OVERLAY::woke-dock', payload: { id, do: what, arg } })
const UP = { name: 'MAIN->OVERLAY::focus-change', payload: { game: false, overlay: true, usingHotkey: false } }

const TYPES: Record<Game, string[]> = {
  poe1: ['woke-craft', 'woke-map-check', 'woke-map-mods', 'woke-challenges', 'woke-essence-scan', 'woke-mechanics', 'woke-market-tracker', 'woke-regex-library', 'woke-disenchant', 'woke-soul-cores', 'woke-megalo'],
  poe2: ['woke-craft', 'woke-map-check', 'woke-map-mods', 'woke-runeshape-scan', 'woke-mechanics', 'woke-market-tracker', 'woke-regex-library', 'woke-megalo']
}
const ITEMS: Record<Game, { rare: string, map: string }> = {
  poe1: { rare: 'items/magic-ring.txt', map: 'items/map-rare-t16.txt' },
  poe2: { rare: 'poe2/WandRareItem.txt', map: 'poe2/RareWaystoneT15Corrupted.txt' }
}

async function boot (overlay: Overlay, page: Page, game: Game) {
  if (game === 'poe2') await routePoe2(overlay)
  await page.addInitScript({ content: APP })
  const ids: Record<string, number> = {}
  await overlay.boot({
    game,
    overlayActive: true,
    patch: (c: Any) => {
      if (game === 'poe2') poe2League(c)
      let next = Math.max(...c.widgets.map((w: Any) => w.wmId))
      for (const wmType of TYPES[game]) {
        let w = c.widgets.find((w: Any) => w.wmType === wmType)
        if (!w) c.widgets.push(w = { wmId: ++next, wmType, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['uninitialized'] })
        ids[wmType] = w.wmId
      }
    }
  })
  // Some open at their very first start. Every tool shut from here on.
  await expect.poll(() => {
    overlay.app.sendToOverlay({ name: 'MAIN->CLIENT::config-flush', payload: undefined })
    const all: Any[] = JSON.parse(overlay.app.lastSavedContents() ?? '{}').widgets ?? []
    return all.filter(w => ids[w.wmType] === w.wmId && !w.wmFlags.includes('uninitialized')).length
  }, { timeout: 60_000, intervals: [1000] }).toBe(TYPES[game].length)
  await page.waitForTimeout(500)
  return ids
}

for (const game of ['poe1', 'poe2'] as const) {
  test(`what was pressed before there was a page opens its tool once there is one (${game})`, async ({ overlay, page }) => {
    test.setTimeout(240_000)
    const ids = await boot(overlay, page, game)
    const kept = JSON.parse(overlay.app.lastSavedContents()!)
    /** A page that starts for this, with these settings. */
    const cold = async (how: string, kind: string, words: Any[], open: string | null = null) => {
      for (const w of kept.widgets) if (w.wmType !== 'menu') w.wmWants = w.wmType === open ? 'show' : 'hide'
      await page.evaluate(([waits, kind]) => { sessionStorage.setItem('waits', waits); sessionStorage.setItem('for', kind) }, [JSON.stringify([UP, ...words]), kind])
      await page.goto('about:blank')
      await overlay.app.settled(300, 5000)
      await overlay.app.writeConfig(kept)
      await page.goto(overlay.app.url)
      await expect.poll(async () => (await drawn(page)).at, { message: `${kind} by ${how}`, timeout: 15_000 }).toBeTruthy()
      const t = await drawn(page)
      console.log(`${game}: ${kind} by ${how}: listens after ${Math.round(t.listens!)} ms, drawn after ${Math.round(t.at!)} ms`)
      expect(await page.locator('#overlay-window > [data-wm-type]').evaluateAll(all => all.filter(e => getComputedStyle(e).display !== 'none').map(e => (e as HTMLElement).dataset.wmType).filter(t => t !== 'menu'))).toEqual([kind])
    }
    for (const kind of TYPES[game].filter(t => !/map-check|scan/.test(t))) await cold('the dock', kind, [], kind)
    await cold('its key', 'woke-search', [key('woke-search-open')])
    await cold('what was typed on the overlay', 'woke-search', [dock('rail', 'search-typed', 'd')])
    await cold('an item', 'woke-craft', [item('woke-craft-item', ITEMS[game].rare)])
    await cold('a map', 'woke-map-check', [item('woke-map-mods', ITEMS[game].map)])
    await cold('an item', 'item-check', [item('item-check', ITEMS[game].rare)])
    if (game === 'poe1') await cold('its key', 'woke-challenges', [key(`woke-challenges:${ids['woke-challenges']}`)])
    // Show me on the native card, with no line left for the page: What's new is loaded for it alone.
    kept.woke.newsOff = true
    const [line, shows] = game === 'poe1' ? ['timeless-seeds', 'woke-megalo'] : ['map-mods-juice-poe2', 'woke-map-mods']
    await cold("What's new", shows, [dock('whats-new', 'show', line)])
    // The scan can't start: the tool opens to say why.
    overlay.app.game.screenFile = null
    const scan = game === 'poe1' ? 'woke-essence-scan' : 'woke-runeshape-scan'
    await cold('its key', scan, [key(`${scan}:${ids[scan]}`)])
    expect(overlay.errors).toEqual([])
  })
}
