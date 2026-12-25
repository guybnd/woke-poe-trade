// main/src/server.ts wired up for real: the websocket and every HTTP route sit
// behind the own-page check, and a missing file is a 404 rather than a crash.
import { describe, it, expect, beforeAll, afterAll } from 'vitest'
import http from 'node:http'
import WebSocket from '../../main/node_modules/ws'
import { appPageCookie, browserLink, server, startServer } from '../../main/src/server'

let port = 0

beforeAll(async () => {
  const updater = { info: { state: 'initial' } }
  const logger = { history: '', write: () => {} }
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  port = await startServer(updater as any, logger as any)
})

afterAll(() => new Promise<void>(resolve => {
  server.closeAllConnections()
  server.close(() => resolve())
}))

function status (urlPath: string, headers: Record<string, string>): Promise<number> {
  return new Promise((resolve, reject) => {
    const req = http.request({ host: '127.0.0.1', port, path: urlPath, headers }, res => {
      res.resume()
      resolve(res.statusCode ?? 0)
    })
    req.on('error', reject)
    req.end()
  })
}

const own = () => ({ host: `127.0.0.1:${port}` })
const app = () => { const { name, value } = appPageCookie(); return `${name}=${value}` }

function answer (urlPath: string, headers: Record<string, string>, method = 'GET'): Promise<{ status: number, headers: http.IncomingHttpHeaders, body: string }> {
  return new Promise((resolve, reject) => {
    const req = http.request({ host: '127.0.0.1', port, path: urlPath, headers, method }, res => {
      let body = ''
      res.on('data', d => { body += d })
      res.on('end', () => { resolve({ status: res.statusCode ?? 0, headers: res.headers, body }) })
    })
    req.on('error', reject)
    req.end()
  })
}

function connects (origin: string | undefined, cookie = app()): Promise<boolean> {
  return new Promise(resolve => {
    const ws = new WebSocket(`ws://127.0.0.1:${port}/events`, { origin, headers: { cookie } })
    ws.on('open', () => { ws.close(); resolve(true) })
    ws.on('error', () => resolve(false))
  })
}

describe('the local server', () => {
  it('takes the websocket from its own page only', async () => {
    expect(await connects(`http://127.0.0.1:${port}`)).toBe(true)
    expect(await connects(`http://127.0.0.1:${port}`, '')).toBe(false)
    expect(await connects(undefined)).toBe(false)
    expect(await connects('https://evil.example')).toBe(false)
    expect(await connects('http://localhost:3000')).toBe(false)
  })

  it('answers its own page and refuses other sites', async () => {
    const mine = { ...own(), cookie: app() }
    expect(await status('/config', mine)).toBe(200)
    expect(await status('/config', { ...mine, origin: 'https://evil.example' })).toBe(403)
    expect(await status('/config', { ...mine, 'sec-fetch-site': 'cross-site' })).toBe(403)
    expect(await status('/config', { ...mine, host: `evil.example:${port}` })).toBe(403)
    expect(await status('/config', { ...mine, host: '127.0.0.1:1' })).toBe(403)
    expect((await answer('/config', mine, 'POST')).status).toBe(403)
  })

  it('answers nobody without a key, and says how to get in', async () => {
    for (const what of ['/config', '/proxy/www.pathofexile.com/', '/live-data/x.json', '/uploads/a.png', '/assets/a.js']) {
      expect(await status(what, own()), what).toBe(403)
    }
    for (const page of ['/', '/index.html', '/open?code=nope']) {
      const r = await answer(page, own())
      expect(r.status, page).toBe(403)
      expect(r.body).toContain('Open in Browser')
    }
    // The app's own art, which main fetches too.
    expect(await status('/images/no-such.png', own())).toBe(404)
    expect(await status('/images/../package.json', own())).toBe(403)
    expect(await status('/images/..%2fpackage.json', own())).toBe(403)
  })

  it('no other site can frame it or read it', async () => {
    for (const headers of [own(), { ...own(), cookie: app() }]) {
      const r = await answer('/config', headers)
      expect(r.headers).toMatchObject({ 'x-frame-options': 'DENY', 'cross-origin-resource-policy': 'same-origin', 'x-content-type-options': 'nosniff' })
    }
  })

  it('a link from the tray lets a browser in', async () => {
    const link = new URL(browserLink())
    expect(link.host).toBe(`woke.localhost:${port}`)
    const r = await answer(link.pathname + link.search, { host: link.host, 'sec-fetch-site': 'none', 'sec-fetch-dest': 'document' })
    expect(r.status).toBe(200)
    const cookie = r.headers['set-cookie']![0].split(';')[0]
    expect(await status('/config', { host: link.host, cookie })).toBe(200)
    // An old link, in a browser that's in already.
    expect(await status('/open?code=old', { host: link.host, cookie })).toBe(200)
    // Another site can't open it as a picture or a script.
    const again = new URL(browserLink())
    expect(await status(again.pathname + again.search, { host: link.host, 'sec-fetch-site': 'cross-site', 'sec-fetch-dest': 'image' })).toBe(403)
  })

  it('a missing file is a 404, with or without a query', async () => {
    const mine = { ...own(), cookie: app() }
    expect(await status('/no-such-file.js', mine)).toBe(404)
    expect(await status('/no-such-file.js?v=1', mine)).toBe(404)
    expect(await status('/uploads/no-such-file.png', mine)).toBe(404)
  })
})
