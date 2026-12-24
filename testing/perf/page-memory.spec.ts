// What each tool's window costs the page's process, in one game: opened once,
// closed again. Run by hand, no budget:
//   GAME=poe2 PAGE_MEMORY=out.json npx playwright test -c playwright.perf.config.ts page-memory
// LAST=collect,critical: what is asked of the page at the end, in that order.
// PRICES=1: a whole league's prices (PoE 1).
// PICTURES=<a png> answers every item picture with it. NATIVE=0 leaves the page as today's app has it. Linux only (reads /proc).
import fs from 'fs'
import path from 'path'
import { test, FIXTURES } from '../e2e/harness'
import { MODULES } from '../../renderer/src/web/woke/modules'
import { poe2League, routePoe2 } from '../e2e/poe2-world'

const GAME = (process.env.GAME ?? 'poe2') as 'poe1' | 'poe2'
const OUT = process.env.PAGE_MEMORY
// crates/app/src/host.rs NATIVE.
const NATIVE = process.env.NATIVE === '0' ? null : ['menu', 'price-check', 'woke-loot-filter', 'big-hit', 'tree-marks', 'scan-marks', 'notices']
// Nothing is collected by hand: what the page keeps by itself.
const ONLY = process.env.ONLY?.split(',')
const LEAVE = process.env.LEAVE === '1'
const ROUNDS = Number(process.env.ROUNDS ?? 1)

const privateMb = (pid: number) => {
  const roll = fs.readFileSync(`/proc/${pid}/smaps_rollup`, 'utf8')
  return [...roll.matchAll(/^Private_Dirty:\s+(\d+)/gm)].reduce((a, m) => a + Number(m[1]), 0) / 1024
}

// Browser arguments to try, one per line. 'whole' is every process of the browser.
if (process.env.ARGS) test.use({ launchOptions: { args: process.env.ARGS.split('\n') } })

test('each window, opened once', async ({ overlay, page }) => {
  test.skip(!OUT, 'run by hand')
  test.setTimeout(900_000)
  if (NATIVE) await page.addInitScript(n => { Object.assign(window, { wokeNative: n, wokeTell: () => {} }) }, NATIVE)
  if (GAME === 'poe2') await routePoe2(overlay)
  // A league's real prices instead of the few the tests need.
  else if (process.env.PRICES === '1') {
    const saved = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'drops/poe1-prices.json'), 'utf8')) as { items: Array<[string, string, string | null, number]> }
    const all = [...Map.groupBy(saved.items, i => i[0])].map(([type, rows]) => ({ type, lines: rows.map(([, name, variant, chaos]) => ({ name, ...(variant ? { variant } : {}), chaos, graph: [0, 1, 2, 3, 2, 1, 4] })) }))
    const money = (o: { type: string }) => o.type === 'Currency' || o.type === 'Fragment'
    await page.route('**/dense/overviews*', r => r.fulfill({ json: { currencyOverviews: all.filter(money), itemOverviews: all.filter(o => !money(o)) } }))
  }
  // The game's item pictures, which nothing here can load: one that size for each.
  if (process.env.PICTURES) {
    const body = fs.readFileSync(process.env.PICTURES)
    await page.route(/poecdn\.com|\/gen\/image/, r => r.fulfill({ status: 200, contentType: 'image/png', headers: { 'cache-control': 'max-age=86400' }, body }))
  }
  const types = [...new Set(MODULES.flatMap(m => m.widgetTypes))].filter(t => !NATIVE?.includes(t))
  let ids: Array<[string, number]> = []
  await overlay.boot({
    game: GAME,
    // The game in front, as after a real start: what the page readies by itself is in 'after launch'.
    overlayActive: false,
    patch: c => {
      if (GAME === 'poe2') poe2League(c)
      let next = Math.max(...c.widgets.map((w: { wmId: number }) => w.wmId))
      for (const wmType of [...types, 'settings']) if (!c.widgets.some((w: { wmType: string }) => w.wmType === wmType)) c.widgets.push({ wmId: ++next, wmType, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['uninitialized'] })
      for (const w of c.widgets) if (w.wmType !== 'menu') w.wmWants = 'hide'
      ids = c.widgets.filter((w: { wmType: string }) => w.wmType !== 'menu' && !NATIVE?.includes(w.wmType) && (!ONLY || ONLY.includes(w.wmType))).map((w: { wmType: string, wmId: number }) => [w.wmType, w.wmId])
    }
  })
  const browser = page.context().browser()!
  const all = await browser.newBrowserCDPSession()
  const cdp = await page.context().newCDPSession(page)
  const { processInfo } = await all.send('SystemInfo.getProcessInfo')
  const pid = processInfo.filter(p => p.type === 'renderer').map(p => p.id).sort((a, b) => privateMb(b) - privateMb(a))[0]
  const look = async (gc: boolean) => {
    if (gc && !LEAVE) { for (let i = 0; i < 2; i++) await cdp.send('HeapProfiler.collectGarbage') }
    const heap = await cdp.send('Runtime.getHeapUsage') as { usedSize: number, totalSize: number, embedderHeapUsedSize?: number, backingStorageSize?: number }
    const dom = await cdp.send('Memory.getDOMCounters')
    const { processInfo: every } = await all.send('SystemInfo.getProcessInfo')
    const mb = (n = 0) => Math.round(n / 1048576 * 10) / 10
    return { private: Math.round(privateMb(pid) * 10) / 10, whole: Math.round(every.reduce((a, p) => a + privateMb(p.id), 0)), js: mb(heap.usedSize), jsHeld: mb(heap.totalSize), blink: mb(heap.embedderHeapUsedSize), buffers: mb(heap.backingStorageSize), nodes: dom.nodes, listeners: dom.jsEventListeners }
  }
  const dump = async (name: string) => {
    const events: Array<Record<string, unknown>> = []
    all.on('Tracing.dataCollected', e => events.push(...e.value as Array<Record<string, unknown>>))
    await all.send('Tracing.start', { traceConfig: { includedCategories: ['disabled-by-default-memory-infra'], excludedCategories: ['*'], memoryDumpConfig: { triggers: [] } }, transferMode: 'ReportEvents' })
    await all.send('Tracing.requestMemoryDump', { deterministic: false, levelOfDetail: 'detailed' })
    const done = new Promise<void>(resolve => all.once('Tracing.tracingComplete', () => resolve()))
    await all.send('Tracing.end')
    await done
    fs.writeFileSync(`${OUT}.${name}.trace.json`, JSON.stringify({ pid, events }))
    all.removeAllListeners('Tracing.dataCollected')
  }
  const setWants = async (which: (w: { wmId: number, wmType: string }) => boolean, wants: 'show' | 'hide') => {
    overlay.app.clearReceived()
    overlay.app.sendToOverlay({ name: 'MAIN->CLIENT::config-flush', payload: undefined })
    await overlay.app.waitForReceived('CLIENT->MAIN::config-flushed')
    const now = JSON.parse(overlay.app.lastSavedContents()!)
    for (const w of now.widgets.filter(which)) w.wmWants = wants
    overlay.app.sendToOverlay({ name: 'MAIN->CLIENT::config-changed', payload: { contents: JSON.stringify(now) } })
  }
  // Some open at their first start.
  await page.waitForTimeout(2000)
  await setWants(w => w.wmType !== 'menu', 'hide')
  await page.waitForTimeout(8000)
  if (LEAVE) await page.waitForTimeout(50_000)
  const rows: Array<Record<string, unknown>> = [{ what: 'after launch', ...await look(false) }, { what: 'after launch, collected', ...await look(true) }]
  await dump('launch')
  overlay.app.sendToOverlay({ name: 'MAIN->OVERLAY::focus-change', payload: { game: false, overlay: true, usingHotkey: false } })
  for (let round = 1; round <= ROUNDS; round++) {
    for (const [type, id] of ids) {
      try {
        const drawn = page.evaluate((type) => new Promise<number>((resolve) => {
          const from = performance.now()
          const look = () => {
            const box = document.querySelector<HTMLElement>(`[data-wm-type="${type}"] [data-w-panel]`)
            // Its frame is there a moment before what is in it.
            if ((box?.offsetHeight ?? 0) > 60 || performance.now() - from > 5000) requestAnimationFrame(() => { resolve(Math.round(performance.now() - (seen || from))) })
            else requestAnimationFrame(look)
          }
          let seen = 0
          const sent = new MutationObserver(() => { seen ||= performance.now(); sent.disconnect() })
          sent.observe(document.body, { childList: true, subtree: true, attributes: true })
          look()
        }), type)
        await setWants(w => w.wmId === id, 'show')
        await page.waitForTimeout(3000)
        const ms = await drawn
        const open = await look(false)
        if (process.env.SHOTS) await page.screenshot({ path: `${OUT}.${type}.jpg`, type: 'jpeg', quality: 50 })
        await setWants(w => w.wmId === id, 'hide')
        await page.waitForTimeout(700)
        rows.push({ what: type, round, ms, open, ...await look(true) })
      } catch (e) { rows.push({ what: type, round, error: String(e).slice(0, 200) }) }
      fs.writeFileSync(OUT!, JSON.stringify(rows, null, 1))
    }
    await dump(`round${round}`)
  }
  overlay.app.sendToOverlay({ name: 'MAIN->OVERLAY::focus-change', payload: { game: true, overlay: false, usingHotkey: false } })
  await page.waitForTimeout(20_000)
  if (process.env.SNAPSHOT) {
    const file = fs.createWriteStream(`${OUT}.heapsnapshot`)
    cdp.on('HeapProfiler.addHeapSnapshotChunk', e => file.write(e.chunk))
    await cdp.send('HeapProfiler.takeHeapSnapshot', { reportProgress: false })
    await new Promise<void>(resolve => file.end(() => resolve()))
  }
  rows.push({ what: 'end, 20 s later', ...await look(false) }, { what: 'end, collected', ...await look(true) })
  // What the app does once no tool is open, one step at a time.
  for (const step of (process.env.LAST ?? 'critical,collect').split(',')) {
    if (step === 'collect') await cdp.send('HeapProfiler.collectGarbage')
    else await all.send('Memory.simulatePressureNotification' as never, { level: step } as never).catch(async () => { await cdp.send('Memory.simulatePressureNotification', { level: step as 'critical' }) })
    await page.waitForTimeout(3000)
    rows.push({ what: `then ${step}`, ...await look(false) })
  }
  await dump('pressed')
  fs.writeFileSync(OUT!, JSON.stringify(rows, null, 1))
})
