// The page of another site inside one of the app's own windows, by the browser's debug port: read, and, without
// --live, given a made-up page at the site's own address. No site is asked: the browser is answered before it asks,
// and what the page keeps is kept under the site's name, as the real one's is.
import { NotReached } from '../runner.mjs'

/** The page a tool shows of `host`, once it's there. `html` is answered for each address of it; none: the real one. */
export async function sitePage (p, host, html = null, path = '/') {
  const is = t => { try { return t.type === 'page' && new URL(t.url).host === host } catch { return false } }
  const t = await p.wait(async () => { try { return (await p.pages()).find(is) } catch { return null } }, 20000, 300)
  if (!t) throw new NotReached(`no page of ${host} in the browser: ${await p.pages().then(all => all.map(t => t.url).join(', ') || 'it answers, and has none', e => `it doesn't answer, ${e.cause?.code ?? e.message}`)}`)
  const ws = new WebSocket(t.webSocketDebuggerUrl), asks = new Map()
  let id = 0, body = html
  await new Promise((resolve, reject) => { ws.onopen = resolve; ws.onerror = () => reject(new NotReached(`the page of ${host} can't be asked`)) })
  const tell = (method, params = {}) => new Promise(resolve => { if (ws.readyState !== 1) return resolve({}); asks.set(++id, resolve); ws.send(JSON.stringify({ id, method, params })) })
  ws.onclose = () => { for (const f of asks.values()) f({}); asks.clear() }
  ws.onmessage = m => {
    const d = JSON.parse(m.data)
    if (d.id) { asks.get(d.id)?.(d.result ?? { error: d.error }); asks.delete(d.id) } else if (d.method === 'Fetch.requestPaused') {
      // What the page of ../site.mjs tells of itself.
      const to = new URL(d.params.request.url)
      if (to.pathname === '/said') page.said.push(decodeURIComponent(to.search.slice(1)))
      tell('Fetch.fulfillRequest', { requestId: d.params.requestId, responseCode: d.params.resourceType === 'Document' ? 200 : 404, responseHeaders: [{ name: 'content-type', value: 'text/html; charset=utf-8' }], body: Buffer.from(d.params.resourceType === 'Document' ? body : '').toString('base64') })
    }
  }
  const page = {
    said: [],
    async js (code) {
      const r = await tell('Runtime.evaluate', { expression: code, returnByValue: true, awaitPromise: true })
      if (r.exceptionDetails) throw new Error(`${host}: ${(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text).slice(0, 300)}`)
      return r.result?.value
    },
    /** Goes to an address of the site, with this page there. */
    async show (html, path = '/') {
      body = html
      await page.js("window.wokeWas = true; 0").catch(() => {})
      await tell('Page.navigate', { url: `https://${host}${path}` })
      const up = await p.wait(() => page.js(`location.host === ${JSON.stringify(host)} && !window.wokeWas && document.readyState === 'complete'`).catch(() => false), 10000, 100)
      if (!up) throw new NotReached(`the made-up page of ${host} never came up`)
    },
    /** All that the page keeps. */
    keeps: () => page.js('({ ...localStorage })'),
    shut: () => ws.close()
  }
  if (html !== null) {
    await tell('Fetch.enable', { patterns: [{ urlPattern: '*' }] })
    await page.show(html, path)
  } else if (!await p.wait(() => page.js(`location.host === ${JSON.stringify(host)} && document.readyState === 'complete'`).catch(() => false), 20000, 300)) throw new NotReached(`${host} didn't load: the browser may not ask it, or the site is down`)
  return page
}
