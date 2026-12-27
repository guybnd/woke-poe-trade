// A tool's window that came up in the native app with nothing in it. The app's
// own page script runs here on the real page, and the test plays the app's side
// of its line: settings sent by themselves, words asked for and answered.
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'
import type { Page } from '@playwright/test'
import { test, expect } from './harness'
import { pageScript } from './native-shim'
import type { Overlay } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

test.skip(!!process.env.WOKE_NATIVE_HOST, 'has the page script already')

/* eslint-disable @typescript-eslint/no-explicit-any */
const SHIM = () => pageScript({ line: true })

/** The browser's channel to the app, over the fake app's own line. What the page script says of itself is kept in `told`. */
async function native (page: Page) {
  await page.addInitScript({ content: `if (location.host) {
    {
      const app = new EventTarget(), Real = window.WebSocket, waits = []
      const ws = new Real('ws://' + location.host + '/events')
      ws.onmessage = e => { app.dispatchEvent(new MessageEvent('message', { data: e.data })) }
      ws.onopen = () => { for (const m of waits.splice(0)) ws.send(m) }
      window.told = []
      app.postMessage = text => { if (text[0] === '!') { const t = JSON.parse(text.slice(1)); window.told.push(t); if (t.empty && window.mends) window.breaks = false } else if (ws.readyState === 1) ws.send(text); else waits.push(text) }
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
  for (const wait of [7900, 8100]) {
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

// ---- one that is empty all the same ----

const LIB = 'woke-regex-library'
/** What the page script said of a window since `from`. */
async function said (page: Page, from = 0) {
  return (await told(page)).slice(from).filter(t => t.empty || t.helped || t.stuck || t.showAgain || t.came)
}
/** The regex library, the tool of both games, shut at the start; `open` as the dock does it. Trade searches is open beside it. */
async function rig (overlay: Overlay, page: Page, game: 'poe1' | 'poe2', before: () => Promise<unknown> = async () => {}) {
  await native(page)
  // A tool that can't be drawn while `breaks` is on: any use of its list throws.
  await page.addInitScript(() => {
    const w = window as any
    for (const how of ['filter', 'map', 'find', 'some', 'every', 'forEach', 'sort', 'slice', 'flatMap', 'reduce', 'concat'] as const) {
      const real = Array.prototype[how] as any
      ;(Array.prototype as any)[how] = function (...args: any[]) {
        if (w.breaks && this[0]?.name === 'breaks') throw new Error('made to break')
        return real.apply(this, args)
      }
    }
    const frame = window.requestAnimationFrame
    window.requestAnimationFrame = f => w.still ? 0 : frame.call(window, f)
  })
  await before()
  if (game === 'poe2') await routePoe2(overlay)
  let c: any
  await overlay.boot({
    overlayActive: true,
    game,
    patch: (all: any) => {
      if (game === 'poe2') poe2League(all)
      const lib = all.widgets.find((w: any) => w.wmType === LIB)
      const list = { entries: [{ id: 1, name: 'breaks', text: 'abc', category: '', tags: [], notes: '' }], folders: [] }
      // PoE 2 has a list of its own.
      Object.assign(lib, { wmWants: 'hide', ...list, poe2: { ...list, starters: true }, anchor: { pos: 'tl', x: 4, y: 5 } })
      all.widgets = all.widgets.filter((w: any) => w.wmType !== 'woke-market-tracker')
      all.widgets.push({ wmId: Math.max(...all.widgets.map((w: any) => w.wmId)) + 1, wmType: 'woke-market-tracker', wmTitle: 'Market', wmWants: 'show', wmZorder: 3, wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 50, y: 5 } })
      c = JSON.parse(JSON.stringify(all))
    }
  })
  await expect.poll(async () => ((await text(page, 'woke-market-tracker')) ?? '').length).toBeGreaterThan(5)
  const field = page.locator('[data-wm-type="woke-market-tracker"] input').first()
  await field.fill('mirr')
  let nth = 0
  const from = JSON.stringify(c)
  const set = async (wants: 'show' | 'hide') => {
    c.widgets.find((w: any) => w.wmType === LIB).wmWants = wants
    const at = (await told(page)).length
    send(overlay, c, { nth: ++nth, had: 0, ...nth === 1 ? { from } : {} })
    return at
  }
  return { set, field }
}
const LONG = { timeout: 12_000 }

for (const game of GAMES) {
  test(`a window that failed as it was drawn is mounted again, and the others keep what was typed (${game})`, async ({ overlay, page }) => {
    const { set, field } = await rig(overlay, page, game)
    // What went wrong is over by the time it's mounted again.
    await page.evaluate(() => { Object.assign(window, { breaks: true, mends: true }) })
    const from = await set('show')
    await expect.poll(async () => (await said(page, from)).find(t => t.empty), LONG).toBeTruthy()
    await expect.poll(async () => (await said(page, from)).find(t => t.helped), LONG).toMatchObject({ helped: LIB, step: 'the window mounted again' })
    expect(await text(page, LIB)).toMatch(/breaks/)
    const all = await said(page, from)
    expect(all.filter(t => t.empty)).toHaveLength(1)
    // What there is to find the cause by, and nothing of what is in the settings.
    expect(all[0].why).toMatch(/the page is visible; frames come; its code is there; its contents: .*; its settings have wmId .*entries.*; error: Error: made to break .*s ago/)
    expect(all[0].why).not.toContain('abc')
    expect(all.filter(t => t.stuck)).toEqual([])
    await expect(field).toHaveValue('mirr')
    expect(overlay.errors.filter(e => !e.includes('made to break'))).toEqual([])
    overlay.errors.length = 0
  })

  test(`one that can't be drawn at all asks for a new page once, and tries again when it's opened again (${game})`, async ({ overlay, page }) => {
    test.setTimeout(60_000)
    const { set, field } = await rig(overlay, page, game)
    await page.evaluate(() => { (window as any).breaks = true })
    let from = await set('show')
    await expect.poll(async () => (await said(page, from)).find(t => t.stuck), LONG).toMatchObject({ stuck: LIB, holds: 'something typed' })
    // Nothing more, whatever else happens on the page.
    await field.fill('mirro')
    await page.waitForTimeout(6000)
    const all = await said(page, from)
    expect(all.map(t => t.stuck ? 'stuck' : t.empty ? `empty${t.after ? ` after ${t.after}` : ''}` : 'other')).toEqual(['empty', 'empty after the window mounted again', 'stuck'])
    await expect(field).toHaveValue('mirro')
    await set('hide')
    await page.waitForTimeout(500)
    await page.evaluate(() => { (window as any).breaks = false })
    from = await set('show')
    await expect.poll(async () => await text(page, LIB), LONG).toMatch(/breaks/)
    expect((await said(page, from)).filter(t => t.stuck)).toEqual([])
    overlay.errors.length = 0
  })

  test(`code that failed to load is asked for again (${game})`, async ({ overlay, page }) => {
    test.setTimeout(60_000)
    let asked = 0
    const blocked = async () => !(await told(page)).some(t => t.empty)
    const { set } = await rig(overlay, page, game, () => page.route(/WidgetRegexLibrary-[^/]*\.js(\?|$)/, async r => { asked++; await (await blocked() ? r.abort() : r.continue()) }))
    await expect.poll(() => asked, LONG).toBeGreaterThan(2)
    await page.waitForTimeout(500)
    const from = await set('show')
    await expect.poll(async () => (await said(page, from)).find(t => t.empty)?.why, LONG).toMatch(/its code is failed 3 times.*its contents: not mounted/)
    await expect.poll(async () => (await said(page, from)).find(t => t.helped), LONG).toMatchObject({ helped: LIB, step: 'the window mounted again' })
    expect(await text(page, LIB)).toMatch(/breaks/)
    overlay.errors.length = 0
  })

  test(`code that is late is waited for (${game})`, async ({ overlay, page }) => {
    test.setTimeout(60_000)
    let go = () => {}
    const late = new Promise<void>(resolve => { go = resolve })
    const { set } = await rig(overlay, page, game, () => page.route(/WidgetRegexLibrary-[^/]*\.js(\?|$)/, async r => { await late; await r.continue() }))
    const from = await set('show')
    await expect.poll(async () => (await said(page, from)).find(t => t.empty)?.why, LONG).toMatch(/its code is on its way/)
    go()
    await expect.poll(async () => (await said(page, from)).find(t => t.helped), LONG).toMatchObject({ helped: LIB, step: 'waiting for its code' })
    expect((await said(page, from)).filter(t => t.stuck)).toEqual([])
  })

  test(`a window that lost its contents is mounted again, whatever took them (${game})`, async ({ overlay, page }) => {
    const { set } = await rig(overlay, page, game)
    let from = await set('show')
    await expect.poll(async () => (await said(page, from)).find(t => t.came === LIB), LONG).toBeTruthy()
    from = (await told(page)).length
    await page.evaluate(t => { document.querySelector(`[data-wm-type="${t}"] [data-w-panel]`)!.replaceChildren() }, LIB)
    await expect.poll(async () => (await said(page, from)).find(t => t.helped), LONG).toMatchObject({ helped: LIB, step: 'the window mounted again' })
    expect((await said(page, from))[0].why).toMatch(/its contents: held back/)
    expect(await text(page, LIB)).toMatch(/breaks/)
    overlay.errors.length = 0
  })

  test(`a page without frames has the app show the browser window again (${game})`, async ({ overlay, page }) => {
    const { set } = await rig(overlay, page, game)
    await page.evaluate(() => { (window as any).still = true })
    const from = await set('show')
    await expect.poll(async () => (await said(page, from)).find(t => t.showAgain), LONG).toMatchObject({ showAgain: LIB })
    expect((await said(page, from))[0].why).toMatch(/no frames/)
    // As the app does it: off the screen and back.
    await page.evaluate(() => { (window as any).still = false; document.dispatchEvent(new Event('visibilitychange')) })
    await expect.poll(async () => (await said(page, from)).find(t => t.helped), LONG).toMatchObject({ helped: LIB, step: 'the browser window shown again' })
    expect((await said(page, from)).filter(t => t.stuck)).toEqual([])
  })

  // Rightly without a window, or without anything in one yet: not a fault.
  test(`no tool sets it off, opened with nothing saved (${game})`, async ({ overlay, page }) => {
    test.setTimeout(240_000)
    await native(page)
    if (game === 'poe2') await routePoe2(overlay)
    const types = [...offered(game), 'woke-campaign', 'woke-run-timer', 'woke-map-check', 'woke-search'].filter((t, i, all) => all.indexOf(t) === i)
    let c: any
    await overlay.boot({
      overlayActive: true,
      game,
      patch: (all: any) => {
        if (game === 'poe2') poe2League(all)
        for (const wmType of types) if (!all.widgets.some((w: any) => w.wmType === wmType)) all.widgets.push({ wmId: Math.max(...all.widgets.map((w: any) => w.wmId)) + 1, wmType, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['uninitialized'] })
        c = JSON.parse(JSON.stringify(all))
      }
    })
    const from = JSON.stringify(c)
    // A tool that was never there opens as its code comes, here all of them at once: the last window's own code
    // waits behind that of all the others, on a busy PC for longer than a window may stay empty.
    await expect.poll(async () => {
      overlay.app.sendToOverlay({ name: 'MAIN->CLIENT::config-flush', payload: undefined })
      const all: any[] = JSON.parse(overlay.app.lastSavedContents() ?? '{}').widgets ?? []
      if (types.some(t => !all.some(w => w.wmType === t && !w.wmFlags.includes('uninitialized')))) return 'not all there'
      const open: string[] = await page.evaluate(() => { const w = (window as any).wokeWindows; return w.open().filter((t: string) => w.look(t).sure) })
      for (const t of open) if (types.includes(t) && !await text(page, t)) return `${t} is empty`
      return 'ready'
    }, { timeout: 60_000, intervals: [500] }).toBe('ready')
    await page.waitForTimeout(1500)
    const begun = (await said(page)).length
    let nth = 0
    for (const type of types) {
      for (const w of c.widgets) if (types.includes(w.wmType)) w.wmWants = w.wmType === type ? 'show' : 'hide'
      send(overlay, c, { nth: ++nth, had: 0, ...nth === 1 ? { from } : {} })
      await page.waitForTimeout(2700)
    }
    expect((await said(page, begun)).filter(t => !t.came)).toEqual([])
    expect((await said(page, begun)).length).toBeGreaterThan(8)
  })
}
