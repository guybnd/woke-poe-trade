// The page's line to the main process: events both ways over a socket, and a
// few plain requests to the little server main runs for it.
import { shallowRef } from 'vue'
import type { ConfigNotice, HostState, IpcEvent, IpcEventPayload, UpdateInfo } from '@ipc/types'
import { LastingSocket } from '@/util/socket'

// The log lasts as long as the app does. Past this, the older half goes.
const MAX_LOG = 256 * 1024

class HostTransport {
  /** What main has said of itself so far. */
  logs = shallowRef('')
  version = shallowRef('0.0.00000')
  updateInfo = shallowRef<UpdateInfo>({ state: 'initial' })
  configNotice = shallowRef<ConfigNotice | null>(null)

  // A tool can ask main for something while the page is still loading, before
  // there is a line: it waits for `whenConnected`.
  connected = false
  readonly whenConnected: Promise<void>

  private markConnected!: () => void
  private socket!: LastingSocket
  // An EventTarget, so one listener that throws doesn't stop the others.
  private readonly events = new EventTarget()

  constructor () {
    this.whenConnected = new Promise(resolve => { this.markConnected = resolve })
  }

  /** Its line to main broke and is back: what was said in between may be lost. */
  onLineBack?: () => void

  async init () {
    this.onEvent('MAIN->CLIENT::log-entry', ({ message }) => { this.addLog(message) })
    this.onEvent('MAIN->CLIENT::updater-state', (info) => { this.updateInfo.value = info })

    const { protocol, host, hash } = window.location
    const url = `${protocol === 'https:' ? 'wss' : 'ws'}://${host}/events${hash === '#setup' ? '?role=setup' : ''}`
    await new Promise<void>(resolve => {
      this.socket = new LastingSocket(url, {
        open: () => {
          // A browser tab whose line comes back missed what was said meanwhile,
          // and the app may run for the other game by now.
          if (this.connected && !this.isElectron) window.location.reload()
          else if (this.connected) this.onLineBack?.()
          resolve()
        },
        message: text => { this.selfDispatch(JSON.parse(text)) },
        lost: () => { if (this.connected && !this.isElectron) this.checkLetIn() }
      })
    })
    this.connected = true
    this.markConnected()
  }

  // After the app restarted it wants a new link from a tab: the page says so.
  private checkLetIn () {
    fetch('/config').then(({ status }) => { if (status === 403) window.location.reload() }, () => {})
  }

  private addLog (message: string) {
    let logs = this.logs.value + message
    // From the start of a line.
    if (logs.length > MAX_LOG) logs = logs.slice(logs.indexOf('\n', logs.length - MAX_LOG / 2) + 1)
    this.logs.value = logs
  }

  /** Hands an event to this page's own listeners, as if main had sent it. */
  selfDispatch ({ name, payload }: IpcEvent) {
    this.events.dispatchEvent(new CustomEvent(name, { detail: payload }))
  }

  sendEvent (event: IpcEvent) {
    this.socket.send(JSON.stringify(event))
  }

  /** Abort what it returns to stop listening. */
  onEvent<Name extends IpcEvent['name']> (name: Name, listener: (payload: IpcEventPayload<Name>) => void): AbortController {
    const stop = new AbortController()
    // A browser tab isn't the overlay.
    if (this.isElectron || !name.startsWith('MAIN->OVERLAY')) {
      this.events.addEventListener(name, (e) => { listener((e as CustomEvent).detail) }, { signal: stop.signal })
    }
    return stop
  }

  /** The settings file's text, null on a first start. Main's own state comes along with it. */
  async getConfig (): Promise<string | null> {
    const state: HostState = await (await fetch('/config')).json()
    this.version.value = state.version
    this.updateInfo.value = state.updater
    this.configNotice.value = state.configNotice ?? null
    return state.contents
  }

  /** `fetch` through main, for sites that don't answer a page. The address goes without its protocol. */
  proxy: typeof window['fetch'] = (url, init) => window.fetch(`/proxy/${url as string}`, init)

  /** Whether this page is the overlay or one of the app's windows, not a browser tab. */
  get isElectron () {
    return navigator.userAgent.includes('Electron')
  }
}

export const Host = new HostTransport()
export const MainProcess = Host
