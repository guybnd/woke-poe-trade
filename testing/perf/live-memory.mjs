// Where the memory of a running browser page is, by process and by part. For
// the native app's tools on Windows, where the page holds more than the same
// page on Linux (page-memory.spec.ts).
//   set WOKE_WEB_FLAGS=<those of NO_CARD in spike/native/crates/web/src/loader.rs> --remote-debugging-port=9333
//   (start the app, get it into the state to look at)
//   node perf/live-memory.mjs [port=9333] [collect] [steps] [save=<file>]
// collect: the page's garbage is collected first, twice.
// steps: only what collecting and telling it that memory is short give back, a line for each.
// What the scripts hold, by name: heap-holders.mjs.
import fs from 'node:fs'
import { chromium } from 'playwright'

const args = process.argv.slice(2)
const port = args.find(a => /^\d+$/.test(a)) ?? '9333'
const save = args.find(a => a.startsWith('save='))?.slice(5)
const browser = await chromium.connectOverCDP(`http://127.0.0.1:${port}`)
const all = await browser.newBrowserCDPSession()
const pages = browser.contexts().flatMap(c => c.pages())
for (const page of pages) {
  const cdp = await page.context().newCDPSession(page)
  if (args.includes('collect')) for (let i = 0; i < 2; i++) await cdp.send('HeapProfiler.collectGarbage')
  const heap = await cdp.send('Runtime.getHeapUsage')
  const { nodes } = await cdp.send('Memory.getDOMCounters')
  console.log(`page ${new URL(page.url()).pathname}: scripts ${mb(heap.usedSize)} of ${mb(heap.totalSize)} MB held, ${nodes} nodes`)
}

if (args.includes('steps')) {
  // What each of the two things the app asks for (`lean` in crates/web/src/window.rs) gives back.
  const cdp = await pages.find(isTools).context().newCDPSession(pages.find(isTools))
  const line = async (what) => {
    const { found, names } = look(await dump())
    const [pid, page] = [...found].filter(([p]) => names.get(p) === 'Renderer').sort((a, b) => part(b[1], 'v8') - part(a[1], 'v8'))[0]
    const { usedSize } = await cdp.send('Runtime.getHeapUsage')
    const sum = [...found.values()].reduce((n, p) => n + own(p), 0)
    console.log(`${what.padEnd(24)} all ${mb(sum)} MB; page ${pid} ${mb(own(page))}: scripts in use ${mb(usedSize)}, ${['v8', 'blink_gc', 'malloc', 'partition_alloc', 'skia', 'web_cache'].map(n => `${n} ${mb(part(page, n))}`).join(', ')}`)
  }
  await line('as it is')
  for (let i = 0; i < 2; i++) await cdp.send('HeapProfiler.collectGarbage')
  await wait(3000)
  await line('garbage collected')
  await cdp.send('Memory.simulatePressureNotification', { level: 'critical' })
  await wait(3000)
  await line('told memory is short')
  await cdp.send('HeapProfiler.collectGarbage')
  await wait(3000)
  await line('collected once more')
  process.exit(0)
}

const events = await dump()
if (save) fs.writeFileSync(save, JSON.stringify(events))
const { names, found } = look(events)
for (const [pid, p] of found) {
  const totals = Object.entries(p.totals).filter(([, v]) => typeof v === 'string').map(([k, v]) => `${k} ${mb(parseInt(v, 16))}`)
  console.log(`\n${names.get(pid) ?? 'process'} ${pid}: ${totals.join(', ')}`)
  // Two levels: a part, and its largest halves.
  const rows = [...p.parts].filter(([k, v]) => k.split('/').length <= 2 && v > 1048576).sort((a, b) => b[1] - a[1])
  for (const [k, v] of rows.slice(0, 24)) console.log(`  ${mb(v).toFixed(1).padStart(7)}  ${k}`)
}
// Not `close`: this browser is the app's.
process.exit(0)

function mb (n) { return Math.round(n / 104857.6) / 10 }

function wait (ms) { return new Promise(resolve => setTimeout(resolve, ms)) }
function isTools (page) { return new URL(page.url()).pathname === '/index.html' }
function part (p, name) { return p.parts.get(name) ?? 0 }
function own (p) { return parseInt(p.totals.private_footprint_bytes ?? '0', 16) }
async function dump () {
  const events = []
  const more = e => { events.push(...e.value) }
  all.on('Tracing.dataCollected', more)
  await all.send('Tracing.start', { traceConfig: { includedCategories: ['disabled-by-default-memory-infra'], excludedCategories: ['*'], memoryDumpConfig: { triggers: [] } }, transferMode: 'ReportEvents' })
  await all.send('Tracing.requestMemoryDump', { deterministic: false, levelOfDetail: 'detailed' })
  const done = new Promise(resolve => { all.once('Tracing.tracingComplete', resolve) })
  await all.send('Tracing.end')
  await done
  all.off('Tracing.dataCollected', more)
  return events
}
function look (events) {
  const names = new Map(events.filter(e => e.name === 'process_name').map(e => [e.pid, e.args.name]))
  const found = new Map()
  for (const e of events) {
    if (e.ph !== 'v') continue
    const p = found.get(e.pid) ?? found.set(e.pid, { parts: new Map(), totals: {} }).get(e.pid)
    for (const [name, part] of Object.entries(e.args.dumps.allocators ?? {})) {
      const size = part.attrs?.size ?? part.attrs?.effective_size
      if (size?.units === 'bytes') p.parts.set(name, parseInt(size.value, 16))
    }
    Object.assign(p.totals, e.args.dumps.process_totals)
  }
  return { names, found }
}
