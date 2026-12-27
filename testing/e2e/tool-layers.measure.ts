// Not a test: which layers the page keeps and what the graphics side holds,
// at rest, with each tool open, and after closing them all.
import fs from 'fs'
import { fileURLToPath } from 'url'
import { test } from './harness'
import { poe2League, routePoe2 } from './poe2-world'

// eslint-disable-next-line @typescript-eslint/no-explicit-any
type Any = any
const out = process.env.WOKE_MEMORY_OUT!
const DATA = fileURLToPath(new URL('../../spike/native/crates/settings/data', import.meta.url))
for (const game of ['poe1', 'poe2'] as const) {
  test(`layers ${game}`, async ({ overlay, page, browser }) => {
    test.setTimeout(900_000)
    await page.addInitScript(() => { (window as Any).wokeNative ??= ['menu', 'price-check'] })
    if (game === 'poe2') await routePoe2(overlay)
    const book = JSON.parse(fs.readFileSync(`${DATA}/${game}.json`, 'utf8'))
    const kinds: string[] = ['settings', ...book.tools.filter((t: Any) => t.offered && !book.removed.includes(t.type)).map((t: Any) => t.type)]
      .filter(k => !['woke-campaign', 'woke-loot-filter', 'price-check', 'item-check', 'menu'].includes(k))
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
    await page.evaluate(() => {
      const find = (v: Any): Any => {
        if (v?.component?.provides?.wm) return v.component.provides.wm
        for (const k of [v?.component?.subTree, ...(Array.isArray(v?.children) ? v.children : [])]) { const r = k && find(k); if (r) return r }
      }
      ;(window as Any).testWm = find(([...document.querySelectorAll('*')].find(e => (e as Any)._vnode) as Any)._vnode)
    })
    const cdp = await page.context().newCDPSession(page)
    const root = await browser.newBrowserCDPSession()
    await cdp.send('DOM.enable')
    await cdp.send('DOM.getDocument', { depth: 0 })
    let layers: Any[] = []
    cdp.on('LayerTree.layerTreeDidChange', e => { if (e.layers) layers = e.layers })
    await cdp.send('LayerTree.enable')
    const dump = async () => {
      const found: Record<string, number> = {}
      const events: Any[] = []
      const take = (e: Any) => { events.push(...e.value) }
      root.on('Tracing.dataCollected', take)
      await root.send('Tracing.start', { transferMode: 'ReportEvents', traceConfig: { includedCategories: ['disabled-by-default-memory-infra'], excludedCategories: ['*'], memoryDumpConfig: { triggers: [] } } } as Any)
      await root.send('Tracing.requestMemoryDump', { levelOfDetail: 'detailed' } as Any).catch(() => {})
      const done = new Promise(resolve => root.once('Tracing.tracingComplete', resolve))
      await root.send('Tracing.end')
      await done
      root.off('Tracing.dataCollected', take)
      for (const e of events) {
        const all = e.args?.dumps?.allocators
        if (!all) continue
        for (const [name, d] of Object.entries(all) as Any) {
          const size = d.attrs?.size
          const top = name.split('/').slice(0, name.startsWith('malloc') || name.startsWith('v8') ? 1 : 2).map((p: string) => p.replace(/0x[0-9a-f]+/i, '*')).join('/')
          if (size?.type === 'scalar' && name.split('/').length <= (name.startsWith('malloc') || name.startsWith('v8') ? 1 : 2)) found[top] = (found[top] ?? 0) + parseInt(size.value, 16) / 1048576
        }
      }
      return Object.fromEntries(Object.entries(found).filter(([, v]) => v >= 0.5).sort((a, b) => b[1] - a[1]).slice(0, 16).map(([k, v]) => [k, Math.round(v * 10) / 10]))
    }
    const row = async (step: string, full = false) => {
      await page.waitForTimeout(700)
      const list = []
      for (const l of layers) {
        const mb = Math.round(l.width * l.height * 4 / 104857.6) / 10
        const why = await cdp.send('LayerTree.compositingReasons', { layerId: l.layerId }).then((r: Any) => r.compositingReasonIds?.join(','), () => '')
        let what = ''
        if (l.backendNodeId) what = await cdp.send('DOM.describeNode', { backendNodeId: l.backendNodeId }).then(r => `${r.node.localName}${(r.node.attributes ?? []).join(' ').slice(0, 90)}`, () => '')
        if (l.drawsContent) list.push({ mb, size: `${l.width}x${l.height}`, why, what })
      }
      list.sort((a, b) => b.mb - a.mb)
      fs.appendFileSync(out, JSON.stringify({ game, step, layers: list.length, layerMb: Math.round(list.reduce((n, l) => n + l.mb, 0)), top: list.slice(0, 6), ...full ? { dump: await dump() } : {} }) + '\n')
    }
    await page.waitForTimeout(12_000)
    await row('launch', true)
    for (const [kind, id] of ids) {
      await page.evaluate(id => (window as Any).testWm.show(id), id)
      await page.waitForTimeout(1200)
      await row(`open ${kind}`)
      await page.evaluate(id => (window as Any).testWm.hide(id), id)
      await page.waitForTimeout(150)
    }
    await page.waitForTimeout(2000)
    await row('all closed', true)
  })
}
