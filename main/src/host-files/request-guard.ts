// The local server is for this app's own page. Without this check any web page
// open in the player's browser could connect to it and act as the overlay:
// type in chat, overwrite settings, call the toolkit's handlers.
//
// Browsers set Origin and Sec-Fetch-Site themselves and pages can't forge them.
// Host stops DNS rebinding, where a site points its own name at 127.0.0.1 to
// look same-origin. Who asks is the key's business: page-keys.ts.
import fs from 'fs'
import path from 'path'
import type { ServerResponse } from 'http'

// This PC, under a name of our own: browsers take every name ending in
// .localhost for it, and a cookie goes to every port of a name. Another local
// server the player visits is never sent this one's.
export const TAB_HOST = 'woke.localhost'
const LOOPBACK = new Set(['localhost', '127.0.0.1', '[::1]', TAB_HOST])

export interface GuardHeaders {
  host?: string
  origin?: string
  'sec-fetch-site'?: string | string[]
}

function urlOf (host: string): URL | null {
  try {
    return new URL(`http://${host}`)
  } catch {
    return null
  }
}

export interface OwnServer {
  // With --listen, this PC's own addresses count too.
  hosts?: ReadonlySet<string>
  // The ports our page is served at: the server's, and Vite's in dev.
  ports?: readonly number[]
}

// changes: a POST or the socket. A browser always says where those come from,
// so one without an Origin isn't our page.
export function isOwnPageRequest (headers: GuardHeaders, { hosts, ports }: OwnServer = {}, changes = false): boolean {
  const { host, origin } = headers
  const at = host ? urlOf(host) : null
  if (!at || (!LOOPBACK.has(at.hostname) && !hosts?.has(at.hostname))) return false
  if (ports && !ports.includes(Number(at.port || 80))) return false

  const site = headers['sec-fetch-site']
  if (site === 'cross-site' || site === 'same-site') return false

  // No Origin: not a cross-site browser request (those are refused above, or
  // can't read the answer). With one, it must be the page this server serves.
  if (origin == null) return !changes
  return origin === at.origin
}

// Every answer: not to be shown inside another site's page, used by one, or
// read as another kind of file than it says.
export function guardAnswer (res: ServerResponse) {
  res.setHeader('x-frame-options', 'DENY')
  res.setHeader('cross-origin-resource-policy', 'same-origin')
  res.setHeader('x-content-type-options', 'nosniff')
  res.setHeader('referrer-policy', 'same-origin')
}

const TYPES: Record<string, string> = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript',
  '.css': 'text/css',
  '.json': 'application/json',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.webp': 'image/webp',
  '.ico': 'image/x-icon',
  '.woff': 'font/woff',
  '.woff2': 'font/woff2',
  '.ttf': 'font/ttf',
  '.mp3': 'audio/mpeg',
  '.ogg': 'audio/ogg',
  '.wav': 'audio/wav',
  '.wasm': 'application/wasm'
}

// Serves a file below `root`. A missing file is a 404, not an uncaught stream
// error; the URL's query is ignored, and `..` can't climb out of `root`.
export function sendFile (root: string, url: string, res: ServerResponse) {
  const full = resolveInside(root, url)
  if (!full) {
    res.statusCode = 404
    res.end()
    return
  }
  const type = TYPES[path.extname(full).toLowerCase()]
  if (type) res.setHeader('content-type', type)
  const stream = fs.createReadStream(full)
  stream.on('error', () => {
    if (res.headersSent) {
      // Partway through: ending normally would look like a complete file.
      res.destroy()
      return
    }
    res.statusCode = 404
    res.removeHeader('content-type')
    res.end()
  })
  res.on('close', () => { stream.destroy() })
  stream.pipe(res)
}

export function resolveInside (root: string, url: string): string | null {
  // A backslash is a separator on Windows only: treat it as one everywhere, so
  // "..\" can't climb out on the PC and the check is the same in tests.
  const clean = url.split(/[?#]/, 1)[0].replace(/\\/g, '/')
  const base = path.resolve(root)
  const full = path.resolve(base, `.${path.posix.sep}${clean}`)
  return full.startsWith(base + path.sep) ? full : null
}
