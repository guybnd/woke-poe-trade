// Not a test: how much memory the tool windows take, opened and closed for
// some rounds. spike/native/goldens/pages/README.md says how to run it.
import fs from 'fs'
import { fileURLToPath } from 'url'
import { test } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

const env = process.env
const out = env.WOKE_MEMORY_OUT!
const rounds = Number(env.WOKE_MEMORY_ROUNDS ?? 1)
const stay = Number(env.WOKE_MEMORY_STAY ?? 1200)
// Each step, or each round only.
const each = !!env.WOKE_MEMORY_EACH
const only = env.WOKE_MEMORY_ONLY?.split(',')
// How a window opens: as the native app does it (settings both ways), or in the page alone.
const talk = env.WOKE_MEMORY_TALK !== '0'
const DATA = fileURLToPath(new URL('../../spike/native/crates/settings/data', import.meta.url))
// What belongs to it alone, on disk or not, so a full box doesn't change it.
const own = (pid: number) => {
  const t = fs.readFileSync(`/proc/${pid}/smaps_rollup`, 'utf8')
  return ['Private_Dirty', 'SwapPss'].reduce((n, k) => n + Number(new RegExp(`${k}:\\s+(\\d+)`).exec(t)![1]), 0) / 1024
}
// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Any = any

for (const game of ['poe1', 'poe2'] as const) {
  test(`memory ${game}`, async ({ overlay, fakeApp, page, browser }, info) => {
    test.setTimeout(3_000_000)
    if (env.WOKE_AS_NATIVE) await page.addInitScript(() => { (window as Any).wokeNative ??= ['menu', 'price-check'] })
    if (env.WOKE_KEEP_CLOSED) await page.addInitScript(n => { (window as Any).wokeKeepClosed = n }, Number(env.WOKE_KEEP_CLOSED))
    if (game === 'poe2') await routePoe2(overlay)
    const book = JSON.parse(fs.readFileSync(`${DATA}/${game}.json`, 'utf8'))
    const kinds: string[] = ['settings', ...book.tools.filter((t: Any) => t.offered && !book.removed.includes(t.type)).map((t: Any) => t.type)]
      .filter(k => !['woke-campaign', 'woke-loot-filter', 'price-check', 'item-check', 'menu'].includes(k) && (!only || only.includes(k)))
    const ids = new Map<string, number>()
    await overlay.boot({
      overlayActive: true,
      game,
      patch: (c: Any) => {
        if (game === 'poe2') poe2League(c)
        let id = Math.max(...c.widgets.map((w: Any) => w.wmId))
        for (const k of kinds) {
          const w = c.widgets.find((w: Any) => w.wmType === k)
          if (!w) c.widgets.push({ wmId: ++id, wmType: k, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['uninitialized'] })
          ids.set(k, w?.wmId ?? id)
        }
      }
    })
    const root = await browser.newBrowserCDPSession()
    const cdp = await page.context().newCDPSession(page)
    await cdp.send('HeapProfiler.enable')
    const mb = (n: number) => Math.round(n / 104857.6) / 10
    const row = async (step: string, more: object = {}) => {
      const before = await cdp.send('Runtime.getHeapUsage')
      const { processInfo } = await root.send('SystemInfo.getProcessInfo')
      const sum = (type?: string) => Math.round(processInfo.filter(p => !type || p.type === type).reduce((n, p) => n + own(p.id), 0))
      const page0 = sum('renderer')
      for (let i = 0; i < 2; i++) await cdp.send('HeapProfiler.collectGarbage')
      await page.waitForTimeout(500)
      const heap = await cdp.send('Runtime.getHeapUsage') as Any
      const dom = await cdp.send('Memory.getDOMCounters')
      const live = await page.evaluate(() => document.getElementsByTagName('*').length)
      const r = { game, run: info.repeatEachIndex, step, heapBefore: mb(before.usedSize), heap: mb(heap.usedSize), heapHeld: mb(heap.totalSize), buffers: mb(heap.backingStorageSize ?? 0), nodes: dom.nodes, live, documents: dom.documents, listeners: dom.jsEventListeners, pageBefore: page0, page: sum('renderer'), gpu: sum('GPU'), all: sum(), ...more }
      fs.appendFileSync(out, JSON.stringify(r) + '\n')
    }
    // The native parts' own, of a host built with WOKE_HEAP=1.
    const native = async (name: string) => {
      const dir = env.WOKE_HEAP_OUT
      if (!dir) return
      fs.writeFileSync(`${dir}/ask.new`, `${game}-${info.repeatEachIndex}-${name}`)
      fs.renameSync(`${dir}/ask.new`, `${dir}/ask`)
      for (let i = 0; i < 600 && fs.existsSync(`${dir}/ask`); i++) await page.waitForTimeout(100)
    }
    const snapshot = async (name: string) => {
      if (!env.WOKE_MEMORY_SNAPS) return
      const f = fs.createWriteStream(`${env.WOKE_MEMORY_SNAPS}/${game}-${info.repeatEachIndex}-${name}.heapsnapshot`)
      const add = (e: { chunk: string }) => { f.write(e.chunk) }
      cdp.on('HeapProfiler.addHeapSnapshotChunk', add)
      await cdp.send('HeapProfiler.takeHeapSnapshot', { reportProgress: false })
      cdp.off('HeapProfiler.addHeapSnapshotChunk', add)
      await new Promise(resolve => { f.end(resolve) })
    }
    const flush = async (): Promise<Any> => {
      fakeApp.clearReceived()
      fakeApp.sendToOverlay({ name: 'MAIN->CLIENT::config-flush', payload: undefined })
      await fakeApp.waitForReceived('CLIENT->MAIN::config-flushed')
      return JSON.parse(fakeApp.lastSavedContents()!)
    }
    // The page's own window manager, from Vue's tree.
    await page.evaluate(() => {
      const find = (v: Any): Any => {
        if (v?.component?.provides?.wm) return v.component.provides.wm
        for (const k of [v?.component?.subTree, ...(Array.isArray(v?.children) ? v.children : [])]) { const r = k && find(k); if (r) return r }
      }
      const host = [...document.querySelectorAll('*')].find(e => (e as Any)._vnode)
      ;(window as Any).testWm = find((host as Any)._vnode)
    })
    const set = async (id: number, wmWants: 'show' | 'hide') => {
      if (!talk) { await page.evaluate(([id, w]) => { (window as Any).testWm[w](id) }, [id, wmWants] as const); return }
      const c = await flush()
      c.widgets.find((w: Any) => w.wmId === id).wmWants = wmWants
      fakeApp.sendToOverlay({ name: 'MAIN->CLIENT::config-changed', payload: { contents: JSON.stringify(c) } })
    }
    await page.waitForTimeout(12_000)
    await row('launch')
    await native('launch')
    for (let round = 1; round <= rounds; round++) {
      const slow: Record<string, number> = {}
      for (const [kind, id] of ids) {
        const t = Date.now()
        await set(id, 'show')
        await page.waitForFunction(id => { const e = document.querySelector<HTMLElement>(`#widget-${id}`); return e && getComputedStyle(e).display !== 'none' && e.innerText.trim().length > 10 }, id, { timeout: 5000, polling: 'raf' })
          .then(() => { slow[kind] = Date.now() - t }, () => { slow[kind] = -1 })
        await page.waitForTimeout(stay)
        if (each) await row(`open ${kind}`)
        await set(id, 'hide')
        await page.waitForTimeout(200)
        if (each) await row(`closed ${kind}`)
      }
      await page.waitForTimeout(3000)
      await row(`round ${round}`, { opened: slow })
      if ([1, 2, 3, 5, rounds].includes(round)) await native(`round-${round}`)
      if (round === 2 || round === rounds) await snapshot(`r${round}`)
    }
  })
}
