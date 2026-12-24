// Run by hand: node e2e/page-crash.mjs. Does sessionStorage survive a real crash of the page? Raw devtools, since
// Playwright gives a crashed page up.
import { createRequire } from 'module'; import http from 'http'
const { chromium } = createRequire(import.meta.url)('@playwright/test')
const srv = http.createServer((q, r) => { r.setHeader('content-type', 'text/html'); r.end('<p>x') }).listen(0, '127.0.0.1')
await new Promise(r => srv.on('listening', r)); const url = `http://127.0.0.1:${srv.address().port}/`
const b = await chromium.launch({ args: ['--remote-debugging-port=9477'] })
const t = await (await fetch('http://127.0.0.1:9477/json/new?' + url, { method: 'PUT' })).json()
const ws = new WebSocket(t.webSocketDebuggerUrl); await new Promise(r => { ws.onopen = r })
let id = 0; const wait = new Map(); let crashed = 0
ws.onmessage = m => { const d = JSON.parse(m.data); if (d.method === 'Inspector.targetCrashed') crashed++; wait.get(d.id)?.(d) }
const send = (method, params = {}) => new Promise(r => { wait.set(++id, r); ws.send(JSON.stringify({ id, method, params })) })
const ev = async e => (await send('Runtime.evaluate', { expression: e })).result?.result?.value
await send('Inspector.enable'); await send('Page.enable'); await new Promise(r => setTimeout(r, 500))
for (const age of [1000, 200, 50, 10, 0]) {
  await ev(`sessionStorage.setItem('k','${age}')`); await new Promise(r => setTimeout(r, age))
  const n = crashed; send('Page.crash'); while (crashed === n) await new Promise(r => setTimeout(r, 5))
  await new Promise(r => setTimeout(r, 300)); await send('Page.reload'); await new Promise(r => setTimeout(r, 800))
  console.log(`stored ${age} ms before the crash: after it`, await ev(`sessionStorage.getItem('k')`))
}
await b.close(); srv.close()
