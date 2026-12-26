import { WebSocketServer, type WebSocket } from 'ws'
import { type AddressInfo } from 'net'
import { createServer, type IncomingMessage, type ServerResponse } from 'http'
import { EventEmitter } from 'events'
import { networkInterfaces } from 'os'
import * as path from 'path'
import { app } from 'electron'
import { IpcEvent, IpcEventPayload, HostState } from '../../ipc/types'
import { ConfigStore } from './host-files/ConfigStore'
import { guardAnswer, isOwnPageRequest, sendFile, TAB_HOST } from './host-files/request-guard'
import { OPEN_PATH, PageKeys } from './host-files/page-keys'
import { refusedFromAfar } from './host-files/other-devices'
import { liveDataRoot } from './woke/live-data'
import type { AppUpdater } from './AppUpdater'
import type { Logger } from './RemoteLogger'

// woke: every route hangs off this, so none can be reached without the check.
export const httpRoutes = new EventEmitter()
const listenOpt = process.argv.find(arg => arg.startsWith('--listen'))

const listenHost = listenOpt?.split('=')[1]?.split(':')[0].toLowerCase() ?? ''
const devServer = process.env.VITE_DEV_SERVER_URL

// woke: with --listen the tabs' key is kept, so another device stays in.
let keys: PageKeys | undefined
const pageKeys = () => keys ??= new PageKeys(listenOpt ? path.join(app.getPath('userData'), 'browser-tab.key') : null)
const portNow = () => (server.address() as AddressInfo | null)?.port ?? 0

// With --listen, this PC's own addresses and the host named in the option.
function extraHosts (): Set<string> | undefined {
  if (!listenOpt) return undefined
  const hosts = new Set<string>()
  if (listenHost) hosts.add(listenHost)
  for (const addresses of Object.values(networkInterfaces())) {
    for (const a of addresses ?? []) hosts.add(a.family === 'IPv6' ? `[${a.address}]` : a.address)
  }
  return hosts
}

function isOwn (req: IncomingMessage, changes: boolean) {
  const ports = [portNow(), ...(devServer ? [Number(new URL(devServer).port || 80)] : [])]
  return isOwnPageRequest(req.headers, { hosts: extraHosts(), ports }, changes)
}

// From this PC, not from another device.
function isNear (req: IncomingMessage) {
  const from = req.socket.remoteAddress ?? ''
  // By one of its own addresses the two ends are the same.
  return from === '::1' || /^(::ffff:)?127\./.test(from) || (from !== '' && from === req.socket.localAddress)
}

// woke: the cookie the app's own windows load the page with.
export function appPageCookie (port = portNow()) {
  return { url: `http://localhost:${port}`, ...pageKeys().appCookie(port), httpOnly: true, sameSite: 'strict' as const }
}

// An address --listen names that isn't this PC's word for itself.
const reachable = (host: string) => host !== '' && host !== '0.0.0.0' && host !== 'localhost' && !host.startsWith('127.')

// woke: a link that lets one browser in (tray › Open in Browser).
export function browserLink (): string {
  // In dev the page is Vite's, at localhost: the cookie has to go there too.
  // So is what a --no-overlay player's browser has stored for the page.
  const atLocalhost = devServer != null || process.argv.includes('--no-overlay')
  const host = reachable(listenHost) ? listenHost : atLocalhost ? 'localhost' : TAB_HOST
  return pageKeys().link(`${host}:${portNow()}`, true)
}

// woke: the same for another device. Null when none can reach this PC.
export function browserLinkFromAfar (): string | null {
  if (reachable(listenHost)) return pageKeys().link(`${listenHost}:${portNow()}`, false)
  if (listenHost !== '0.0.0.0') return null
  // The home network before a VPN's or a virtual machine's.
  const mine = Object.entries(networkInterfaces())
    .flatMap(([name, all]) => (all ?? []).map(a => ({ ...a, virtual: /vethernet|wsl|virtual|vmware|vpn|tun|tap|docker/i.test(name) })))
    .filter(a => a.family === 'IPv4' && !a.internal)
    .sort((a, b) => Number(a.virtual) - Number(b.virtual) || Number(b.address.startsWith('192.168.')) - Number(a.address.startsWith('192.168.')))
  return mine.length ? pageKeys().link(`${mine[0].address}:${portNow()}`, false) : null
}

function sendText (res: ServerResponse, status: number, html: string) {
  res.statusCode = status
  res.setHeader('content-type', 'text/html; charset=utf-8')
  res.setHeader('cache-control', 'no-store')
  res.end(html)
}

export const server = createServer((req, res) => {
  guardAnswer(res)
  const url = req.url ?? ''
  if (req.method === 'GET' && url.startsWith(OPEN_PATH)) {
    // The code is the key here, so a link in a chat or a mail may lead to it.
    const asPage = isOwn(req, false) || (req.headers['sec-fetch-dest'] === 'document' && req.headers.origin == null &&
      isOwnPageRequest({ host: req.headers.host }, { hosts: extraHosts(), ports: [portNow()] }))
    const cookie = asPage ? pageKeys().trade(url.slice(OPEN_PATH.length), portNow()) : null
    if (cookie || (asPage && pageKeys().who(req.headers.cookie, portNow()))) {
      if (cookie) res.setHeader('set-cookie', cookie)
      // From a page of our own: after a redirect the browser would hold the cookie back.
      sendText(res, 200, `<!doctype html><meta name="color-scheme" content="dark"><meta http-equiv="refresh" content="0;url=${devServer ? new URL(devServer).href : '/'}">`)
      return
    }
  }
  if (!isOwn(req, req.method !== 'GET')) {
    res.statusCode = 403
    res.end()
    return
  }
  // The app's own pictures: main fetches some itself (woke/unid-art.ts).
  const isArt = req.method === 'GET' && /^\/images\/[\w/.-]+$/.test(url) && !url.includes('..')
  if (!isArt && !pageKeys().who(req.headers.cookie, portNow())) {
    const isPage = /^\/(index\.html)?([?#]|$)/.test(url) || url.startsWith(OPEN_PATH)
    if (isPage) {
      sendText(res, 403, '<!doctype html><meta charset="utf-8"><meta name="color-scheme" content="dark"><title>Woke PoE Trade</title><p style="font:16px sans-serif;margin:3em">Open this page from the app: right-click its icon by the clock and pick Open in Browser.')
    } else {
      res.statusCode = 403
      res.end()
    }
    return
  }
  httpRoutes.emit('request', req, res)
})
const websocketServer = new WebSocketServer({ noServer: true })
let lastActiveClient: WebSocket | undefined
let configStore: ConfigStore | undefined
let portWasBusy = false

// woke: resolves once every save asked for so far is on disk.
export async function configFlushed () {
  await configStore?.flushed()
}

// woke: the settings as they are now, for the setup window to merge its picks
// into. The overlay first saves what it holds (the same step as quitting;
// a page that doesn't answer within `waitMs` is skipped), then the file is
// read once every save is on disk.
export async function freshConfig (waitMs = 3000): Promise<string | null> {
  await new Promise<void>((resolve) => {
    const done = () => { clearTimeout(timer); evBus.off('CLIENT->MAIN::config-flushed', done); resolve() }
    const timer = setTimeout(done, Math.min(Math.max(0, waitMs), 10_000))
    evBus.on('CLIENT->MAIN::config-flushed', done)
    sendEventTo('broadcast', { name: 'MAIN->CLIENT::config-flush', payload: undefined })
  })
  if (!configStore) return null
  await configStore.flushed()
  return await configStore.load()
}

export function startConfigOver () {
  configStore?.startOver()
}

// woke: item and stat data downloaded since the last release.
httpRoutes.addListener('request', (req: IncomingMessage, res: ServerResponse) => {
  if (req.method !== 'GET' || !req.url?.startsWith('/live-data/')) return
  sendFile(liveDataRoot(), req.url.slice('/live-data'.length), res)
})

if (!process.env.VITE_DEV_SERVER_URL) {
  httpRoutes.addListener('request', (req: IncomingMessage, res: ServerResponse) => {
    if (req.url?.startsWith('/config') || req.url?.startsWith('/proxy') || req.url?.startsWith('/live-data/')) return

    const urlPath = req.url!.split(/[?#]/, 1)[0]
    const filePath = (urlPath === '/') ? '/index.html' : urlPath
    sendFile(__dirname, filePath, res)
  })
}

const evBus = new EventEmitter()

export function onEventAnyClient<Name extends IpcEvent['name']> (
  name: Name,
  cb: (payload: IpcEventPayload<Name>) => void
) {
  evBus.on(name, cb)
}

export function sendEventTo (
  target: 'last-active' | 'any' | 'broadcast',
  event: IpcEvent
) {
  const msg = JSON.stringify(event)
  if (target === 'broadcast') {
    for (const client of websocketServer.clients) {
      client.send(msg)
    }
  } else {
    // woke: a hotkey can fire before the page has connected.
    lastActiveClient?.send(msg)
  }
}

// woke: the page whose event is being handled, while its listeners run.
let asking: WebSocket | undefined
const farClients = new WeakSet<WebSocket>()

// woke: how to answer the page that asked, taken before anything is awaited.
// Its answer is nobody else's, least of all another device's. If its line
// dropped meanwhile it may be back on a new one, so this PC's pages all hear it.
export function answerTo (): (event: IpcEvent) => void {
  const to = asking
  return (event) => {
    if (!to) { sendEventTo('broadcast', event); return }
    const msg = JSON.stringify(event)
    if (to.readyState === to.OPEN) { to.send(msg); return }
    if (farClients.has(to)) return
    for (const client of websocketServer.clients) if (!farClients.has(client)) client.send(msg)
  }
}

export interface ServerEvents {
  onEventAnyClient: typeof onEventAnyClient
  sendEventTo: typeof sendEventTo
  answerTo: typeof answerTo
}
export const eventPipe = {
  onEventAnyClient,
  sendEventTo,
  answerTo
}

server.on('upgrade', (req, socket, head) => {
  if ((req.url !== '/events' && req.url !== '/events?role=setup') || !isOwn(req, true) ||
    !pageKeys().who(req.headers.cookie, portNow())) {
    return req.destroy()
  }
  websocketServer.handleUpgrade(req, socket, head, (ws) => {
    websocketServer.emit('connection', ws, req)
  })
})

export async function startServer (
  appUpdater: AppUpdater,
  logger: Logger
): Promise<number> {
  const store = new ConfigStore(eventPipe, logger)
  configStore = store

  websocketServer.on('connection', (socket, req: IncomingMessage) => {
    // woke: the setup window is never where item checks should go.
    const isSetupWindow = Boolean(req.url?.includes('role=setup'))
    if (!isSetupWindow || !lastActiveClient) lastActiveClient = socket
    const isFar = !isNear(req)
    if (isFar) farClients.add(socket)
    // Another device's events wait for the settings they're checked against, in turn.
    let turn = Promise.resolve()
    const handle = (event: IpcEvent) => {
      if (event.name === 'CLIENT->MAIN::used-recently') lastActiveClient = socket
      asking = socket
      try { evBus.emit(event.name, event.payload) } finally { asking = undefined }
    }
    const handleFar = async (event: IpcEvent) => {
      const settings = await store.load()
      const refused = refusedFromAfar(event, settings)
      if (!refused) { handle(event); return }
      logger.write(`warn [server] Another device asked for something it can't have: ${event.name}`)
      const reply = (e: IpcEvent) => { if (socket.readyState === socket.OPEN) socket.send(JSON.stringify(e)) }
      if (event.name === 'CLIENT->MAIN::woke-request') {
        reply({ name: 'MAIN->CLIENT::woke-response', payload: { id: event.payload.id, ok: false, error: 'This only works on the PC the app runs on.' } })
      } else if (refused === 'path' && event.name === 'CLIENT->MAIN::save-config' && settings != null) {
        reply({ name: 'MAIN->CLIENT::config-changed', payload: { contents: settings } })
      }
    }
    socket.on('message', (bytes) => {
      let event: IpcEvent
      try {
        event = JSON.parse(bytes.toString('utf-8')) as IpcEvent
      } catch {
        event = null as unknown as IpcEvent
      }
      // 'error' is special on an EventEmitter: it throws with no listener.
      if (typeof event?.name !== 'string' || event.name as string === 'error') {
        logger.write('warn [server] Ignored a message it couldn\'t read.')
        return
      }
      if (!isFar) { handle(event); return }
      turn = turn.then(async () => { await handleFar(event) }).catch((e: unknown) => { logger.write(`error [server] ${String(e)}`) })
    })
    socket.on('close', () => {
      const clients = websocketServer.clients
      if (clients.size === 1) {
        lastActiveClient = clients.values().next().value!
        evBus.emit('CLIENT->MAIN::used-recently', { isOverlay: true })
      }
    })
    socket.send(JSON.stringify({
      name: 'MAIN->CLIENT::log-entry',
      payload: { message: logger.history }
    } satisfies IpcEvent))
  })

  httpRoutes.addListener('request', async (req: IncomingMessage, res: ServerResponse) => {
    if (req.url === '/config') {
      res.setHeader('content-type', 'application/json')
      const resBody: HostState = {
        version: app.getVersion(),
        updater: appUpdater.info,
        contents: await store.load(),
        configNotice: store.notice ?? (portWasBusy ? 'port-busy' : null)
      }
      res.end(JSON.stringify(resBody))
    }
  })

  // A page left open from before saves as soon as it's back: that goes next to
  // what is in the file, also before anyone has asked for it.
  await store.load()

  // woke: a fixed port, because the overlay's saved data (market history) is
  // tied to its address. Falls back to any free port if something else has it.
  let port = (process.env.VITE_DEV_SERVER_URL) ? 8584 : 8585
  let host = '127.0.0.1'
  // --listen=[host][:port]
  if (listenOpt) {
    const [hostArg, portArg] = (listenOpt.split('=')[1] ?? '').split(':')
    if (hostArg) host = hostArg
    if (portArg) port = parseInt(portArg, 10)
  }

  return new Promise((resolve, reject) => {
    server.once('listening', () => {
      resolve((server.address() as AddressInfo).port)
    })
    server.on('error', (err: NodeJS.ErrnoException) => {
      if (err.code === 'EADDRINUSE' && !listenOpt && !process.env.VITE_DEV_SERVER_URL && port !== 0) {
        // woke: browser storage belongs to the address, so it looks empty on another port.
        logger.write('warn [server] Port 8585 is in use, so saved window settings will look reset this run.')
        portWasBusy = true
        port = 0
        server.listen({ port, host })
      } else {
        reject(err)
      }
    })
    server.listen({ port, host })
  })
}
