// The pages' way to the trade site and the price sites, which only answer
// their own pages: /proxy/<host>/<rest> is fetched as https://<host>/<rest>.
//
// Through Electron's net, not Node's http: Cloudflare turns Node away, and net
// carries the cookies of the app's own browser session (a trade site sign-in).
import type { EventEmitter } from 'events'
import type { IncomingMessage, ServerResponse } from 'http'
import { app, net, session } from 'electron'
import type { Logger } from './RemoteLogger'
import { parseTradeTag, TRADE_TAG_HEADER, tradeKind, tradeTraffic } from './woke/trade-traffic'

type Headers = Record<string, string | string[]>

// The only sites it will fetch from. official: the game's own.
const SITES = new Map<string, { official: boolean }>([
  ['www.pathofexile.com', { official: true }],
  ['ru.pathofexile.com', { official: true }],
  ['pathofexile.tw', { official: true }],
  ['poe.kakaogames.com', { official: true }],
  ['poe.ninja', { official: false }],
  ['www.poeprices.info', { official: false }],
  ['api.poeplanner.com', { official: false }]
])

const PREFIX = '/proxy/'

// These say things about the call from our page to us, not about ours to the site.
const isOurs = (header: string) =>
  header === 'host' || header === 'origin' || header === 'content-length' || header.startsWith('sec-')

function headersToSend (req: IncomingMessage, siteHeaders: Record<string, string>): Headers {
  const headers: Headers = {}
  for (const [name, value] of Object.entries(req.headers)) {
    if (value !== undefined && !isOurs(name)) headers[name] = value
  }
  return { ...headers, 'user-agent': app.userAgentFallback, ...siteHeaders }
}

// The trade site's rate limit headers must get through: the page paces itself by them.
function headersToAnswer (fromSite: Headers): Headers {
  const headers = { ...fromSite }
  // net has decoded the body already, and the site's length counts the encoded
  // bytes (api.poeplanner.com sends gzip with a length), so it would cut the
  // body short.
  if (headers['content-encoding']) {
    delete headers['content-encoding']
    delete headers['content-length']
  }
  // Cookies stay in Electron's store (net.request keeps them); the
  // overlay page never sees one, such as a pathofexile.com login.
  delete headers['set-cookie']
  // Another site's page opened through this address must not run as the
  // app's own page. The app only ever fetches through here.
  headers['content-security-policy'] = 'sandbox'
  return headers
}

// Cloudflare marks its cookies Partitioned, and net can't send such a cookie
// back. Stored without the mark, they are sent.
function keepCookiesUsable () {
  session.defaultSession.webRequest.onHeadersReceived(({ responseHeaders }, next) => {
    const cookies = responseHeaders?.['set-cookie']
    next({
      responseHeaders: cookies
        ? { ...responseHeaders, 'set-cookie': cookies.map(cookie => cookie.replace(/;\s*partitioned\s*(?=;|$)/gi, '')) }
        : responseHeaders
    })
  })
}

export class HttpProxy {
  constructor (
    routes: EventEmitter,
    private readonly logger: Logger
  ) {
    keepCookiesUsable()
    routes.addListener('request', (req: IncomingMessage, res: ServerResponse) => {
      if (req.url?.startsWith(PREFIX)) this.pass(req, res, req.url.slice(PREFIX.length))
    })
  }

  private pass (req: IncomingMessage, res: ServerResponse, address: string) {
    const host = address.split('/', 1)[0]
    const site = SITES.get(host)
    if (!site) {
      req.destroy()
      return
    }

    // Which tool made a trade call (trade-traffic.ts); never sent on.
    const tag = parseTradeTag(req.headers[TRADE_TAG_HEADER])
    delete req.headers[TRADE_TAG_HEADER]

    // The trade site's hideout travel (POST /api/trade/whisper) is
    // refused without the site's own Origin, as its page sends it.
    const path = address.slice(host.length).split('?')[0]
    const siteHeaders: Record<string, string> = site.official && req.method === 'POST' && /^\/api\/trade2?\/whisper$/.test(path)
      ? { origin: `https://${host}`, referer: `https://${host}/trade` }
      : {}

    const request = net.request({
      url: `https://${address}`,
      method: req.method,
      headers: headersToSend(req, siteHeaders),
      useSessionCookies: true,
      ...(siteHeaders.origin ? { origin: siteHeaders.origin } : {}),
      referrerPolicy: 'no-referrer-when-downgrade'
    })

    // The PoE 2 stash sync gives way to the overlay's trade calls. Each is
    // counted as over once: by its answer, or by failing without one.
    const trade = site.official ? tradeKind(path) : null
    const token = trade ? tradeTraffic.started() : undefined
    let tradeOpen = trade != null

    request.on('response', (answer) => {
      if (tradeOpen) { tradeOpen = false; tradeTraffic.ended(trade!, answer.statusCode, answer.headers, token, tag) }
      res.writeHead(answer.statusCode, answer.statusMessage, headersToAnswer(answer.headers as Headers))
      const body = answer as unknown as NodeJS.ReadableStream
      // A connection dropped mid-answer (net::ERR_CONNECTION_RESET)
      // fails the answer as well as the request. The request's listener
      // below logs it and ends the call; pipe() doesn't take the answer's
      // copy, so with no listener here it was an uncaught error and a
      // crash report.
      body.on('error', (err: Error) => { res.destroy(err) })
      body.pipe(res)
    })
    request.on('error', (err) => {
      if (tradeOpen) { tradeOpen = false; tradeTraffic.failed(token) }
      this.logger.write(`error [cors-proxy] ${err.message} (${host})`)
      res.destroy(err)
    })
    req.pipe(request as unknown as NodeJS.WritableStream)
  }
}
