// What still wakes the tools' page of the native app while no tool is open and
// you play: every timer that fires, frame that is asked for and word from the
// app, by where in the page it was started. WOKE_IDLE=1 lists them, with what
// they cost.
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'
import { test, expect } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

test.skip(!!process.env.WOKE_NATIVE_HOST, 'has the page script already')

/* eslint-disable @typescript-eslint/no-explicit-any */
const here = (p: string) => fileURLToPath(new URL(p, import.meta.url))
const PARTS = here('../../spike/native/crates/pages/src/')
const part = (name: string) => fs.readFileSync(PARTS + name, 'utf8')
const SHIM = () => part('shim.js').replace('native: [] }', "native: ['menu', 'price-check', 'woke-loot-filter', 'big-hit', 'tree-marks', 'scan-marks', 'notices'] }")
  .replace('/*unsaved*/', () => part('unsaved.js')).replace('/*holds*/', () => part('holds.js'))
  .replace("'wss://woke.invalid/events'", "'ws://' + location.host + '/events'")
const LIST = !!process.env.WOKE_IDLE
const ROUNDS = Number(process.env.WOKE_ROUNDS ?? 2)

/** Counts what runs, by who asked for it. Before any other script. */
const PROBE = `{
  const all = window.wakes = { live: new Map(), ran: new Map(), at: 0 }
  const from = () => new Error().stack.split('\\n').slice(3).filter(l => !l.includes('__playwright')).map(l => (/([^/ (]+:\\d+:\\d+)\\)?$/.exec(l)?.[1] ?? l.trim())).slice(0, 4).join(' < ')
  const run = (what, who, fn, self, args) => {
    const t = performance.now()
    try { return fn.apply(self, args) } finally {
      const k = what + ' | ' + who, r = all.ran.get(k) ?? { n: 0, ms: 0 }
      r.n++; r.ms += performance.now() - t; all.ran.set(k, r)
    }
  }
  const { setInterval: every, setTimeout: after, clearInterval: stop, clearTimeout: drop, requestAnimationFrame: frame } = window
  window.setInterval = (fn, ms, ...a) => { const who = from(), id = every(function () { run('every ' + ms, who, fn, this, a) }, ms); all.live.set(id, { ms: ms ?? 0, who }); return id }
  window.clearInterval = id => { all.live.delete(id); stop(id) }
  window.setTimeout = (fn, ms, ...a) => { const who = from(); return after(function () { if (typeof fn === 'function') run('after ' + (ms ?? 0), who, fn, this, a) }, ms) }
  window.clearTimeout = id => { all.live.delete(id); drop(id) }
  window.requestAnimationFrame = fn => { const who = from(); return frame(t => { run('frame', who, fn, window, [t]) }) }
  for (const name of ['MutationObserver', 'ResizeObserver', 'IntersectionObserver']) {
    const Real = window[name]
    window[name] = class extends Real { constructor (fn, ...o) { const who = from(); super((...a) => run(name, who, fn, undefined, a), ...o) } }
  }
  window.heardOf = (name, t) => { const k = 'word | ' + name, r = all.ran.get(k) ?? { n: 0, ms: 0 }; r.n++; r.ms += performance.now() - t; all.ran.set(k, r) }
  window.saidTo = name => { const k = 'said | ' + name, r = all.ran.get(k) ?? { n: 0, ms: 0 }; r.n++; all.ran.set(k, r) }
}`
const DATA = here('../../spike/native/crates/settings/data')

for (const game of ['poe1', 'poe2'] as const) {
  test(`with no tool open the page is left alone, also after every tool was used (${game})`, async ({ overlay, page }) => {
    test.setTimeout(900_000)
    await page.addInitScript({ content: `if (location.host) {
      ${PROBE}
      {
        const app = new EventTarget(), Real = window.WebSocket, waits = []
        const ws = new Real('ws://' + location.host + '/events')
        const nameOf = t => /"name":"([^"]+)"/.exec(t)?.[1] ?? t.slice(0, 40)
        ws.onmessage = e => { const t = performance.now(); app.dispatchEvent(new MessageEvent('message', { data: e.data })); window.heardOf(nameOf(e.data), t) }
        ws.onopen = () => { for (const m of waits.splice(0)) ws.send(m) }
        app.postMessage = text => { window.saidTo(nameOf(text)); if (text[0] === '!') return; if (ws.readyState === 1) ws.send(text); else waits.push(text) }
        window.chrome = Object.assign(window.chrome ?? {}, { webview: app })
        // As the browser says it of a page whose window is away.
        window.away = false
        Object.defineProperty(document, 'hidden', { get: () => window.away })
        Object.defineProperty(document, 'visibilityState', { get: () => window.away ? 'hidden' : 'visible' })
      }
      ${SHIM()} }` })
    if (game === 'poe2') await routePoe2(overlay)
    const d = JSON.parse(fs.readFileSync(path.join(DATA, `${game}.json`), 'utf8'))
    const types: string[] = d.tools.filter((t: any) => t.offered && !d.removed.includes(t.type) && t.type !== 'woke-loot-filter').map((t: any) => t.type)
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
    let nth = 0
    let rounds = 0
    const show = (type: string | null) => {
      const now = overlay.app.lastSavedContents()
      if (now) c = JSON.parse(now)
      for (const w of c.widgets) if (types.includes(w.wmType)) w.wmWants = w.wmType === type ? 'show' : 'hide'
      overlay.app.sendToOverlay({ name: 'MAIN->CLIENT::config-changed', payload: { contents: JSON.stringify(c), nth: ++nth, ...nth === 1 ? { from } : {} } as any })
    }
    const away = async (on: boolean) => {
      if (on) overlay.app.focusGame(true)
      await page.evaluate(v => { (window as any).away = v; document.dispatchEvent(new Event('visibilitychange')) }, on)
    }
    const cdp = await page.context().newCDPSession(page)
    await cdp.send('Performance.enable')
    const cost = async () => { return Object.fromEntries((await cdp.send('Performance.getMetrics')).metrics.map(m => [m.name, m.value])) }
    const minute = async (when: string) => {
      if (LIST) {
        // As the app does half a minute after the last tool closed (web/src/window.rs, `lean`).
        await page.waitForTimeout(30_000)
        await cdp.send('Memory.simulatePressureNotification', { level: 'critical' })
        await cdp.send('HeapProfiler.collectGarbage')
      }
      await page.waitForTimeout(12_000)
      const live = await page.evaluate(() => [...(window as any).wakes.live.values()] as Array<{ ms: number, who: string }>)
      for (let i = 1; LIST && i <= Number(process.env.WOKE_MINUTES ?? 1); i++) {
        await page.evaluate(() => { (window as any).wakes.ran.clear() })
        const was = await cost()
        const trace = process.env.WOKE_TRACE ? `${process.env.WOKE_TRACE}/${game}-${rounds++}.json` : null
        if (trace) await page.context().browser()!.startTracing(page, { path: trace, categories: ['toplevel', 'toplevel.flow', 'sequence_manager', 'blink.scheduler', 'renderer.scheduler', 'devtools.timeline', 'v8', 'blink', 'disabled-by-default-v8.gc'] })
        await page.waitForTimeout(60_000)
        if (trace) await page.context().browser()!.stopTracing()
        const now = await cost()
        const ran = await page.evaluate(() => [...(window as any).wakes.ran].map(([k, v]: any) => ({ k, ...v }))) as Array<{ k: string, n: number, ms: number }>
        const ms = (k: string) => Math.round((now[k] - was[k]) * 1000)
        console.log(`${game}, ${when}, minute ${i}: tasks ${ms('TaskDuration')} ms, script ${ms('ScriptDuration')}, layout ${ms('LayoutDuration')}, style ${ms('RecalcStyleDuration')}; ${ran.reduce((n, r) => n + r.n, 0)} wakes; animations ${await page.evaluate(() => document.getAnimations().filter(a => a.playState === 'running').length)}\n` +
          ran.sort((a, b) => b.n - a.n).map(r => `  ${r.n} x ${r.ms.toFixed(1)} ms  ${r.k}`).join('\n') + `\n  timers there: ${live.length}\n` + live.map(l => `    every ${l.ms}  ${l.who}`).join('\n'))
      }
      return live
    }
    await away(true)
    const fresh = await minute('after the start')
    await away(false)
    for (let i = 0; i < ROUNDS; i++) for (const t of types) { show(t); await page.waitForTimeout(500) }
    show(null)
    await page.waitForTimeout(1500)
    await away(true)
    const used = await minute(`after ${ROUNDS} rounds of ${types.length} tools`)
    // Whispers, prices and the log come as words from the app: nothing has to look by itself often.
    expect(used.filter(t => t.ms < 30_000)).toEqual([])
    const names = (l: typeof fresh) => l.map(t => `every ${t.ms} ${t.who}`).sort()
    expect(names(used)).toEqual(names(fresh))
    overlay.errors.length = 0
  })
}
