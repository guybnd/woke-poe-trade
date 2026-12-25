import type { EventEmitter } from 'events'
import type { IncomingMessage, ServerResponse } from 'http'
import { app, net, session } from 'electron'
import type { Logger } from './RemoteLogger'
import { parseTradeTag, TRADE_TAG_HEADER, tradeKind, tradeTraffic } from './woke/trade-traffic'

const PROXY_HOSTS = [
  { host: 'www.pathofexile.com', official: true },
  { host: 'poe.ninja', official: false },
  { host: 'api.poeplanner.com', official: false },
]

export class HttpProxy {
  constructor (
    routes: EventEmitter,
    logger: Logger
  ) {
    routes.addListener('request', (req: IncomingMessage, res: ServerResponse) => {
      if (!req.url?.startsWith('/proxy/')) return
      const host = req.url.split('/', 3)[2]

      const official = PROXY_HOSTS.find(entry => entry.host === host)?.official
      if (official === undefined) return req.destroy()

      // woke: which tool made a trade call (trade-traffic.ts); never sent on.
      const tag = parseTradeTag(req.headers[TRADE_TAG_HEADER])
      delete req.headers[TRADE_TAG_HEADER]

      for (const key in req.headers) {
        if (key.startsWith('sec-') || key === 'host' || key === 'origin' || key === 'cookie' || key === 'content-length') {
          delete req.headers[key]
        }
      }

      // woke: the trade site's hideout travel (POST /api/trade/whisper) is
      // refused without the site's own Origin, as its page sends it.
      const path = req.url.slice(('/proxy/' + host).length).split('?')[0]
      const siteHeaders: Record<string, string> = official && req.method === 'POST' && /^\/api\/trade2?\/whisper$/.test(path)
        ? { origin: `https://${host}`, referer: `https://${host}/trade` }
        : {}

      const proxyReq = net.request({
        url: 'https://' + req.url.slice('/proxy/'.length),
        method: req.method,
        headers: {
          ...req.headers,
          ...siteHeaders,
          'user-agent': app.userAgentFallback
        },
        useSessionCookies: true,
        ...(siteHeaders.origin ? { origin: siteHeaders.origin } : {}),
        referrerPolicy: 'no-referrer-when-downgrade'
      })
      // woke: the PoE 2 stash sync gives way to the overlay's trade calls.
      const trade = official ? tradeKind(path) : null
      const token = trade ? tradeTraffic.started() : undefined
      let tradeOpen = trade != null
      proxyReq.addListener('response', (proxyRes) => {
        if (tradeOpen) { tradeOpen = false; tradeTraffic.ended(trade!, proxyRes.statusCode, proxyRes.headers, token, tag) }
        const resHeaders = { ...proxyRes.headers }
        // `net.request` returns an already decoded body
        // and the upstream length counts the encoded bytes (api.poeplanner.com
        // sends gzip with a length), so it would cut the body short.
        if (resHeaders['content-encoding']) delete resHeaders['content-length']
        delete resHeaders['content-encoding']
        // woke: cookies stay in Electron's store (net.request keeps them); the
        // overlay page never sees one, such as a pathofexile.com login.
        delete resHeaders['set-cookie']
        // Another site's page opened through this address must not run as the
        // app's own page. The app only ever fetches through here.
        resHeaders['content-security-policy'] = 'sandbox'
        res.writeHead(proxyRes.statusCode, proxyRes.statusMessage, resHeaders)
        // woke: a connection dropped mid-answer (net::ERR_CONNECTION_RESET)
        // fails the answer as well as the request. The request's listener
        // below logs it and ends the call; pipe() doesn't take the answer's
        // copy, so with no listener here it was an uncaught error and a
        // crash report.
        proxyRes.on('error', (err: Error) => { res.destroy(err) })
        ;(proxyRes as unknown as NodeJS.ReadableStream).pipe(res)
      })
      proxyReq.addListener('error', (err) => {
        if (tradeOpen) { tradeOpen = false; tradeTraffic.failed(token) }
        logger.write(`error [cors-proxy] ${err.message} (${host})`)
        res.destroy(err)
      })
      // woke: the page gave up on the answer (trade/ask-site.ts), or closed: the
      // site's side ends too, or it would stay open for good.
      res.on('close', () => {
        if (res.writableFinished) return
        if (tradeOpen) { tradeOpen = false; tradeTraffic.failed(token) }
        proxyReq.abort()
      })
      req.pipe(proxyReq as unknown as NodeJS.WritableStream)
    })

    session.defaultSession.webRequest.onHeadersReceived((details, next) => {
      // Cloudflare sets cookies with Partitioned attribute, however `net.request` API
      // doesn't provide a way to specify partition key, so we simply remove it.
      const cookies = details.responseHeaders?.['set-cookie']
      if (cookies) {
        details.responseHeaders!['set-cookie'] = cookies.map(cookie => {
          return cookie.split(';')
            .filter(part => part.trim().toLowerCase() !== 'partitioned')
            .join(';')
        })
      }
      next({ responseHeaders: details.responseHeaders })
    })
  }
}
