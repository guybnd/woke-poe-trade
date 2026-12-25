// A tool's window that came up in the native app with nothing in it. The app's
// own page script runs here on the real page, and the test plays the app's side
// of its line: settings sent by themselves, words asked for and answered.
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'
import type { Page } from '@playwright/test'
import { test, expect } from './harness'
import type { Overlay } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

test.skip(!!process.env.WOKE_NATIVE_HOST, 'has the page script already')

/* eslint-disable @typescript-eslint/no-explicit-any */
const PARTS = fileURLToPath(new URL('../../spike/native/crates/pages/src/', import.meta.url))
const part = (name: string) => fs.readFileSync(PARTS + name, 'utf8')
const SHIM = () => part('shim.js').replace('native: [] }', "native: ['menu', 'price-check', 'woke-loot-filter', 'big-hit', 'tree-marks', 'scan-marks', 'notices'] }")
  .replace('/*unsaved*/', () => part('unsaved.js')).replace('/*holds*/', () => part('holds.js'))
  .replace("'wss://woke.invalid/events'", "'ws://' + location.host + '/events'")

/** The browser's channel to the app, over the fake app's own line. What the page script says of itself is kept in `told`. */
async function native (page: Page) {
  await page.addInitScript({ content: `if (location.host) {
    {
      const app = new EventTarget(), Real = window.WebSocket, waits = []
      const ws = new Real('ws://' + location.host + '/events')
      ws.onmessage = e => { app.dispatchEvent(new MessageEvent('message', { data: e.data })) }
      ws.onopen = () => { for (const m of waits.splice(0)) ws.send(m) }
      window.told = []
      app.postMessage = text => { if (text[0] === '!') window.told.push(JSON.parse(text.slice(1))); else if (ws.readyState === 1) ws.send(text); else waits.push(text) }
      window.chrome = Object.assign(window.chrome ?? {}, { webview: app })
    }
    ${SHIM()} }` })
}
const told = (page: Page) => page.evaluate(() => (window as any).told as any[])
/** The app's settings, sent as it sends them (crates/app/src/held.rs): `had` none of the page's saves, and the first ones with what the page loaded with. */
const send = (overlay: Overlay, c: any, of: { nth?: number, had?: number, from?: string } = {}) => { overlay.app.sendToOverlay({ name: 'MAIN->CLIENT::config-changed', payload: { contents: JSON.stringify(c), ...of } as any }) }
const text = (page: Page, type: string) => page.evaluate(t => document.querySelector(`#overlay-window > [data-wm-type="${t}"]`)?.textContent?.trim() ?? null, type)

const DATA = fileURLToPath(new URL('../../spike/native/crates/settings/data', import.meta.url))
/** Every tool of the dock's own list that has a window on the page. */
function offered (game: string): string[] {
  const d = JSON.parse(fs.readFileSync(path.join(DATA, `${game}.json`), 'utf8'))
  return d.tools.filter((t: any) => t.offered && !d.removed.includes(t.type) && !['woke-loot-filter', 'woke-campaign'].includes(t.type)).map((t: any) => t.type)
}
/** Tools as a file has them that lacks all they fill in themselves, as one from before those settings existed. */
function lacking (c: any, types: string[]) {
  c.widgets = c.widgets.filter((w: any) => !types.includes(w.wmType))
  let id = Math.max(...c.widgets.map((w: any) => w.wmId))
  for (const wmType of types) c.widgets.push({ wmId: ++id, wmType, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['invisible-on-blur'] })
}

const GAMES = ['poe1', 'poe2'] as const
for (const game of GAMES) {
  // As the app does at every start: it hands the page its settings again, with
  // one tool open unseen, before the page ever told it what it filled in.
  for (const wait of [0, 300, 2000, 7900, 8100]) {
    test(`Map mods draws, saved without its profiles, with the settings sent anew ${wait} ms after the start (${game})`, async ({ overlay, page }) => {
      test.setTimeout(60_000)
      await native(page)
      if (game === 'poe2') await routePoe2(overlay)
      let c: any
      await overlay.boot({
        overlayActive: true,
        game,
        patch: (all: any) => {
          if (game === 'poe2') poe2League(all)
          lacking(all, ['woke-map-mods'])
          c = JSON.parse(JSON.stringify(all))
        }
      })
      const from = JSON.stringify(c)
      await page.waitForTimeout(wait)
      const wants = (type: string, w: string) => { c.widgets.find((x: any) => x.wmType === type).wmWants = w }
      wants('woke-regex-library', 'show')
      send(overlay, c, { nth: 1, had: 0, from })
      await page.waitForTimeout(300)
      wants('woke-regex-library', 'hide')
      wants('woke-map-mods', 'show')
      send(overlay, c, { nth: 2, had: 0 })
      await expect.poll(() => text(page, 'woke-map-mods')).toMatch(/Map mods/)
      expect((await told(page)).filter(t => t.empty)).toEqual([])
      expect(overlay.errors).toEqual([])
    })
  }

  // Each fills in what it lacks as it starts. Settings that come in later may lack it again.
  for (const [side, setUp] of [["today's app", async () => {}], ['the native app', native]] as const) {
    test(`every tool draws with settings that lack what it filled in, sent anew (${game}, ${side})`, async ({ overlay, page }) => {
      test.setTimeout(120_000)
      await setUp(page)
      if (game === 'poe2') await routePoe2(overlay)
      const types = offered(game)
      let c: any
      await overlay.boot({
        overlayActive: true,
        game,
        patch: (all: any) => {
          if (game === 'poe2') poe2League(all)
          lacking(all, types)
          c = JSON.parse(JSON.stringify(all))
        }
      })
      await page.waitForTimeout(2500)
      const bad: string[] = []
      for (const type of types) {
        for (const w of c.widgets) if (types.includes(w.wmType)) w.wmWants = w.wmType === type ? 'show' : 'hide'
        const errors = overlay.errors.length
        send(overlay, c)
        // Today's app opens a window by a click, never by settings: it has to be there, not in front.
        const said = await expect.poll(async () => ((await text(page, type)) ?? '').length, { timeout: 4000 }).toBeGreaterThan(5).then(() => true, () => false)
        await page.waitForTimeout(150)
        if (!said) bad.push(`${type}: draws nothing`)
        for (const e of overlay.errors.slice(errors)) bad.push(`${type}: ${e.slice(0, 200)}`)
      }
      expect(bad).toEqual([])
    })
  }
}
