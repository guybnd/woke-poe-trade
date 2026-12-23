// The local server the pages load from and talk to main through. The overlay
// is one of those pages, a browser tab on this PC can be another.
import { EventEmitter } from 'events'
import { createServer, type IncomingMessage, type ServerResponse } from 'http'
import type { AddressInfo } from 'net'
import { networkInterfaces } from 'os'
import { app } from 'electron'
import { WebSocketServer } from 'ws'
import type { HostState } from '../../ipc/types'
import type { AppUpdater } from './AppUpdater'
import type { Logger } from './RemoteLogger'
import { ConfigStore } from './host-files/ConfigStore'
import { addFileUploadRoutes } from './host-files/file-uploads'
import { isOwnPageRequest } from './host-files/request-guard'
import { addPage, eventPipe, offEventAnyClient, onEventAnyClient, sendEventTo } from './server-events'
import { serveLiveData, servePage } from './server-files'

export { eventPipe, onEventAnyClient, sendEventTo, type ServerEvents } from './server-events'

// ---------- Who may talk to it ----------

// Every route hangs off this, so none can be reached without the check.
export const httpRoutes = new EventEmitter()
const listenOpt = process.argv.find(arg => arg.startsWith('--listen'))

// With --listen, this PC's own addresses and the host named in the option.
function extraHosts (): Set<string> | undefined {
  if (!listenOpt) return undefined
  const hosts = new Set<string>()
  const named = listenOpt.split('=')[1]?.split(':')[0]
  if (named) hosts.add(named.toLowerCase())
  for (const addresses of Object.values(networkInterfaces())) {
    for (const a of addresses ?? []) hosts.add(a.family === 'IPv6' ? `[${a.address}]` : a.address)
  }
  return hosts
}

export const server = createServer((req, res) => {
  if (!isOwnPageRequest(req.headers, extraHosts())) {
    res.statusCode = 403
    res.end()
    return
  }
  httpRoutes.emit('request', req, res)
})

addFileUploadRoutes(httpRoutes)
serveLiveData(httpRoutes)
// In development the page comes from Vite. Installed, it lies beside main.js.
if (!process.env.VITE_DEV_SERVER_URL) servePage(httpRoutes, __dirname)

function acceptPages (logger: Logger) {
  const sockets = new WebSocketServer({ noServer: true })
  server.on('upgrade', (req, socket, head) => {
    const isSetupWindow = req.url === '/events?role=setup'
    if ((req.url !== '/events' && !isSetupWindow) || !isOwnPageRequest(req.headers, extraHosts())) {
      socket.destroy()
      return
    }
    sockets.handleUpgrade(req, socket, head, (page) => { addPage(page, isSetupWindow, logger) })
  })
}

// ---------- The settings ----------

let configStore: ConfigStore | undefined
let portWasBusy = false

// Resolves once every save asked for so far is on disk.
export async function configFlushed () {
  await configStore?.flushed()
}

// The settings as they are now, for the setup window to merge its picks
// into. The overlay first saves what it holds (the same step as quitting;
// a page that doesn't answer within `waitMs` is skipped), then the file is
// read once every save is on disk.
export async function freshConfig (waitMs = 3000): Promise<string | null> {
  await new Promise<void>((resolve) => {
    const done = () => { clearTimeout(timer); offEventAnyClient('CLIENT->MAIN::config-flushed', done); resolve() }
    const timer = setTimeout(done, Math.min(Math.max(0, waitMs), 10_000))
    onEventAnyClient('CLIENT->MAIN::config-flushed', done)
    sendEventTo('broadcast', { name: 'MAIN->CLIENT::config-flush', payload: undefined })
  })
  if (!configStore) return null
  await configStore.flushed()
  return await configStore.load()
}

export function startConfigOver () {
  configStore?.startOver()
}

// The first thing a page asks for.
function serveConfig (store: ConfigStore, appUpdater: AppUpdater) {
  httpRoutes.on('request', (req: IncomingMessage, res: ServerResponse) => {
    if (req.method !== 'GET' || req.url !== '/config') return
    void store.load().then((contents) => {
      const state: HostState = {
        version: app.getVersion(),
        updater: appUpdater.info,
        contents,
        configNotice: store.notice ?? (portWasBusy ? 'port-busy' : null)
      }
      res.setHeader('content-type', 'application/json')
      res.end(JSON.stringify(state))
    })
  })
}

// ---------- Starting ----------

// A fixed port, because the overlay's saved data (market history) is tied to
// its address. --listen=[host][:port] changes either part.
function listenAddress (): { host: string, port: number } {
  const [host, port] = (listenOpt?.split('=')[1] ?? '').split(':')
  return {
    host: host || '127.0.0.1',
    port: port ? Number(port) : process.env.VITE_DEV_SERVER_URL ? 8584 : 8585
  }
}

/** Resolves with the port it got. */
export async function startServer (appUpdater: AppUpdater, logger: Logger): Promise<number> {
  configStore = new ConfigStore(eventPipe, logger)
  acceptPages(logger)
  serveConfig(configStore, appUpdater)

  const address = listenAddress()
  return await new Promise<number>((resolve, reject) => {
    server.once('listening', () => { resolve((server.address() as AddressInfo).port) })
    server.on('error', (err: NodeJS.ErrnoException) => {
      // Something else has our port: any free one will do.
      if (err.code === 'EADDRINUSE' && !listenOpt && !process.env.VITE_DEV_SERVER_URL && address.port !== 0) {
        // Browser storage belongs to the address, so it looks empty on another port.
        logger.write('warn [server] Port 8585 is in use, so saved window settings will look reset this run.')
        portWasBusy = true
        address.port = 0
        server.listen(address)
      } else {
        reject(err)
      }
    })
    server.listen(address)
  })
}
