// main/src/server.ts, file-uploads.ts and proxy.ts on the wire: the routes, the
// events between main and the pages, and what is sent on to other sites.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { EventEmitter } from 'events'
import fs from 'fs'
import http from 'http'
import os from 'os'
import path from 'path'
import { PassThrough } from 'stream'
import WebSocket from '../../../main/node_modules/ws'
import { pin } from './pin'

const h = vi.hoisted(() => ({ asked: [] as unknown[], replies: [] as unknown[], cookies: null as null | ((d: unknown, next: (r: unknown) => void) => void) }))
vi.mock('electron', async (orig) => {
  const { PassThrough } = await import('stream')
  return {
    ...await orig<object>(),
    session: { defaultSession: { webRequest: { onHeadersReceived: (fn: never) => { h.cookies = fn } } } },
    net: { request (o: unknown) { h.asked.push(o); const r = new PassThrough(); h.replies.push(r); return r } }
  }
})

const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-own-server-'))
process.env.WOKE_FAKE_USER_DATA = dir
// Any free port: 8585 may be the player's own app on this PC.
process.argv.push('--listen=127.0.0.1:0')
const { eventPipe, server, startServer } = await import('../../../main/src/server')
const { HttpProxy } = await import('../../../main/src/proxy')

const log: string[] = []
const updater = { info: { state: 'update-available', version: '9.9.9', noDownloadReason: null } }
let port = 0
beforeAll(async () => {
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  port = await startServer(updater as any, { history: 'earlier lines\n', write: (m: string) => { log.push(m) } } as any)
})
afterAll(async () => {
  for (const p of pages) p.terminate()
  server.closeAllConnections()
  await new Promise<void>(resolve => { server.close(() => { resolve() }) })
  fs.rmSync(dir, { recursive: true, force: true })
})

function ask (method: string, url: string, body?: Buffer): Promise<{ status: number, headers: Record<string, unknown>, body: Buffer }> {
  return new Promise((resolve, reject) => {
    const req = http.request({ host: '127.0.0.1', port, path: url, method, headers: { host: `127.0.0.1:${port}` } }, res => {
      const parts: Buffer[] = []
      res.on('data', d => parts.push(d))
      res.on('end', () => {
        const { date, connection, 'keep-alive': k, ...headers } = res.headers
        resolve({ status: res.statusCode!, headers, body: Buffer.concat(parts) })
      })
    })
    req.on('error', reject)
    req.end(body)
  })
}

type Page = { ws: InstanceType<typeof WebSocket>, got: Array<{ name: string, payload: unknown }> }
const pages: Array<InstanceType<typeof WebSocket>> = []
function page (url = '/events'): Promise<Page> {
  return new Promise((resolve, reject) => {
    const ws = new WebSocket(`ws://127.0.0.1:${port}${url}`)
    pages.push(ws)
    const got: Page['got'] = []
    ws.on('message', (d: Buffer) => { got.push(JSON.parse(String(d))); if (got.length === 1) resolve({ ws, got }) })
    ws.on('error', reject)
  })
}
const settle = () => new Promise(resolve => setTimeout(resolve, 80))
const close = async (p: Page) => { p.ws.close(); await settle() }

describe('pages and events', () => {
  it('greets with the log so far, sends to all or to the page last used, and falls back to the one left', async () => {
    const heard: unknown[] = []
    eventPipe.onEventAnyClient('CLIENT->MAIN::used-recently', (e) => { heard.push(e) })
    // Before any page: dropped, not an error.
    eventPipe.sendEventTo('last-active', { name: 'MAIN->CLIENT::log-entry', payload: { message: 'nobody' } })
    eventPipe.sendEventTo('broadcast', { name: 'MAIN->CLIENT::log-entry', payload: { message: 'nobody' } })
    const a = await page()
    expect(a.got[0]).toEqual({ name: 'MAIN->CLIENT::log-entry', payload: { message: 'earlier lines\n' } })
    const b = await page()
    const setup = await page('/events?role=setup')
    const say = async (message: string, to: 'last-active' | 'broadcast' = 'last-active') => {
      for (const p of [a, b, setup]) p.got.length = 0
      eventPipe.sendEventTo(to, { name: 'MAIN->CLIENT::log-entry', payload: { message } })
      await settle()
      return [a, b, setup].map(p => p.got.length)
    }
    expect(await say('all', 'broadcast')).toEqual([1, 1, 1])
    // The newest page, though never the setup window over another.
    expect(await say('newest')).toEqual([0, 1, 0])
    a.ws.send(JSON.stringify({ name: 'CLIENT->MAIN::used-recently', payload: { isOverlay: false } }))
    await settle()
    expect(await say('used')).toEqual([1, 0, 0])
    expect(heard).toEqual([{ isOverlay: false }])
    await close(setup)
    expect(heard).toHaveLength(1)
    // One page left: it counts as the overlay, in use.
    await close(a)
    expect(heard.slice(1)).toEqual([{ isOverlay: true }])
    expect(await say('left')).toEqual([0, 1, 0])
    b.ws.send(JSON.stringify({ name: 'OVERLAY->MAIN::focus-game' }))
    b.ws.send('not json')
    b.ws.send('{"name":"error"}')
    b.ws.send('{"payload":1}')
    await settle()
    expect(log).toEqual(Array(3).fill('warn [server] Ignored a message it couldn\'t read.'))
    await close(b)
  })

  it('takes the socket at its own address only', async () => {
    for (const url of ['/', '/events2', '/events?role=x', '/events/']) await expect(page(url)).rejects.toThrow()
  })
})

describe('files and settings over HTTP', () => {
  it('/config', async () => {
    const r = await ask('GET', '/config')
    pin('http-config', { status: r.status, headers: r.headers, body: JSON.parse(String(r.body)) })
  })

  it('an uploaded picture is kept by its contents and served back', async () => {
    const out: unknown[] = []
    for (const [url, body] of [['/uploads/My%20Pic.JPG', 'abc'], ['/uploads/other.png', 'abc'], ['/uploads/noext', 'abc'], ['/uploads/empty.txt', '']]) {
      const r = await ask('POST', url, Buffer.from(body))
      out.push([url, r.status, r.headers, JSON.parse(String(r.body))])
    }
    for (const url of ['/uploads/900150983cd24fb0d6963f7d28e17f72.png', '/uploads/900150983cd24fb0d6963f7d28e17f72.png?x=1', '/uploads/none.png']) {
      const r = await ask('GET', url)
      out.push([url, r.status, r.headers, String(r.body)])
    }
    out.push(fs.readdirSync(path.join(dir, 'apt-data', 'files')).sort())
    pin('http-uploads', out)
  })

  it('an upload over 16 MB is cut off, one of 16 MB is not', async () => {
    expect((await ask('POST', '/uploads/ok.bin', Buffer.alloc(16_000_000))).status).toBe(200)
    const before = fs.readdirSync(path.join(dir, 'apt-data', 'files')).length
    await expect(ask('POST', '/uploads/big.bin', Buffer.alloc(18_000_000, 1))).rejects.toThrow()
    expect(fs.readdirSync(path.join(dir, 'apt-data', 'files'))).toHaveLength(before)
  })

  it('names the types a page needs', async () => {
    // main serves the files next to itself, which here is its source folder.
    const at = path.resolve(__dirname, '../../../main/src')
    const names = ['html', 'js', 'json', 'svg', 'png'].map(ext => `own-test-${process.pid}.${ext}`)
    try {
      for (const n of names) fs.writeFileSync(path.join(at, n), 'x')
      const types: Record<string, unknown> = {}
      for (const n of names) types[path.extname(n)] = (await ask('GET', `/${n}?v=1`)).headers['content-type'] ?? null
      pin('http-types', types)
    } finally { for (const n of names) fs.rmSync(path.join(at, n), { force: true }) }
  })
})

describe('the proxy to the trade site and price sites', () => {
  const routes = new EventEmitter()
  const lines: string[] = []
  // eslint-disable-next-line no-new
  new HttpProxy(routes, { write: (m: string) => { lines.push(m) } } as never)

  function call (method: string, url: string, headers: Record<string, string> = {}) {
    h.asked.length = 0
    const req = Object.assign(new PassThrough(), { method, url, headers })
    const wrote: unknown[] = []
    const res = Object.assign(new PassThrough(), { writeHead (...a: unknown[]) { wrote.push(a) } })
    routes.emit('request', req, res)
    const asked = h.asked[0] ?? null
    return { req, res, wrote, asked, reply: h.replies[h.replies.length - 1] as PassThrough }
  }

  it('what is asked, and with which headers', () => {
    const browser = {
      host: '127.0.0.1:8585', origin: 'http://127.0.0.1:8585', 'content-length': '12', 'sec-fetch-site': 'same-origin', 'sec-ch-ua': 'x',
      'user-agent': 'page', accept: 'application/json', 'content-type': 'application/json', referer: 'http://127.0.0.1:8585/', 'x-woke-trade': 'price-check;Ring'
    }
    const urls: Array<[string, string]> = [
      ['GET', '/proxy/www.pathofexile.com/api/trade/data/leagues'],
      ['POST', '/proxy/www.pathofexile.com/api/trade/search/Standard'],
      ['POST', '/proxy/www.pathofexile.com/api/trade2/search/poe2/Standard'],
      ['POST', '/proxy/www.pathofexile.com/api/trade/whisper'],
      ['POST', '/proxy/www.pathofexile.com/api/trade2/whisper?x=1'],
      ['GET', '/proxy/www.pathofexile.com/api/trade/whisper'],
      ['GET', '/proxy/ru.pathofexile.com/api/trade/fetch/a,b?query=q'],
      ['GET', '/proxy/pathofexile.tw/x'], ['GET', '/proxy/poe.kakaogames.com/x'], ['GET', '/proxy/poe.ninja/poe2/api/x?y=1'],
      ['POST', '/proxy/poe.ninja/api/trade/whisper'], ['POST', '/proxy/www.poeprices.info/api'], ['GET', '/proxy/api.poeplanner.com/x'],
      ['GET', '/proxy/evil.example/x'], ['GET', '/proxy/pathofexile.com/x'], ['GET', '/proxy/WWW.PATHOFEXILE.COM/x'], ['GET', '/proxy/'], ['GET', '/other']
    ]
    pin('proxy-asked', urls.map(([m, u]) => { const c = call(m, u, { ...browser }); return [m, u, c.asked, c.req.destroyed ? 'cut off' : 'open'] }))
  })

  it('the answer: decoded, without cookies, never run as a page', async () => {
    const replies: unknown[] = []
    for (const headers of [
      { 'content-type': 'application/json', 'content-encoding': 'gzip', 'content-length': '20', 'x-rate-limit-ip': '8:10:60', 'set-cookie': ['a=1'] },
      { 'content-type': 'text/html', 'content-length': '5', 'content-security-policy': 'default-src *' }
    ]) {
      const c = call('GET', '/proxy/poe.ninja/x')
      const proxyRes = Object.assign(new PassThrough(), { statusCode: 429, statusMessage: 'Too Many', headers })
      c.reply.emit('response', proxyRes)
      proxyRes.end('hello')
      let body = ''
      for await (const part of c.res) body += String(part)
      replies.push([c.wrote, body])
    }
    pin('proxy-answer', replies)
  })

  it('a body is passed on, and a failure is logged with the site', async () => {
    const c = call('POST', '/proxy/www.poeprices.info/api')
    c.req.end('body')
    let sent = ''
    for await (const part of c.reply) sent += String(part)
    expect(sent).toBe('body')
    const failed = call('GET', '/proxy/poe.ninja/x')
    failed.res.on('error', () => {})
    failed.reply.emit('error', new Error('net::ERR_X'))
    expect(failed.res.destroyed).toBe(true)
    expect(lines).toEqual(['error [cors-proxy] net::ERR_X (poe.ninja)'])
  })

  it('cookies lose only their Partitioned part', () => {
    const run = (responseHeaders: unknown) => { let out: unknown; h.cookies!({ responseHeaders }, (r) => { out = r }); return out }
    pin('proxy-cookies', [
      run({ 'set-cookie': ['cf=1; Path=/; Secure; Partitioned; HttpOnly', 'a=partitioned; PARTITIONED', 'b=2;Partitioned;SameSite=None', 'c=3'], other: ['x'] }),
      run({ 'Set-Cookie': ['cf=1; Partitioned'] }), run({ other: ['x'] }), run(undefined)
    ])
  })
})
