// Where the memory of a running browser page is, by process and by part. For
// the native app's tools on Windows, where the page holds more than the same
// page on Linux (page-memory.spec.ts).
//   set WOKE_WEB_FLAGS=--disable-gpu --disable-software-rasterizer --remote-debugging-port=9333
//   (start the app, get it into the state to look at)
//   node perf/live-memory.mjs [port=9333] [collect] [save=<file>]
// collect: the page's garbage is collected first, twice.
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

const events = []
all.on('Tracing.dataCollected', e => events.push(...e.value))
await all.send('Tracing.start', { traceConfig: { includedCategories: ['disabled-by-default-memory-infra'], excludedCategories: ['*'], memoryDumpConfig: { triggers: [] } }, transferMode: 'ReportEvents' })
await all.send('Tracing.requestMemoryDump', { deterministic: false, levelOfDetail: 'detailed' })
const done = new Promise(resolve => all.once('Tracing.tracingComplete', resolve))
await all.send('Tracing.end')
await done
if (save) fs.writeFileSync(save, JSON.stringify(events))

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
