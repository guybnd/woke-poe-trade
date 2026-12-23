// The events between main and its pages: the overlay, a browser tab (the same
// page opened from the tray) and the setup window. Any number can be connected.
import { EventEmitter } from 'events'
import type { WebSocket } from 'ws'
import type { IpcEvent, IpcEventPayload } from '../../ipc/types'
import type { Logger } from './RemoteLogger'

type EventName = IpcEvent['name']
type Listener<Name extends EventName> = (payload: IpcEventPayload<Name>) => void

const fromPages = new EventEmitter()
const pages = new Set<WebSocket>()
// Where item checks go: the page the player used last.
let lastActive: WebSocket | undefined

export function onEventAnyClient<Name extends EventName> (name: Name, cb: Listener<Name>): void {
  fromPages.on(name, cb)
}

export function offEventAnyClient<Name extends EventName> (name: Name, cb: Listener<Name>): void {
  fromPages.off(name, cb)
}

export function sendEventTo (target: 'last-active' | 'broadcast', event: IpcEvent): void {
  const text = JSON.stringify(event)
  if (target === 'broadcast') {
    for (const page of pages) page.send(text)
  } else {
    // A hotkey can fire before the page has connected.
    lastActive?.send(text)
  }
}

export interface ServerEvents {
  onEventAnyClient: typeof onEventAnyClient
  sendEventTo: typeof sendEventTo
}
export const eventPipe: ServerEvents = { onEventAnyClient, sendEventTo }

function heard (page: WebSocket, event: IpcEvent) {
  if (event.name === 'CLIENT->MAIN::used-recently') lastActive = page
  fromPages.emit(event.name, event.payload)
}

function readEvent (text: string): IpcEvent | null {
  try {
    const event = JSON.parse(text) as IpcEvent | null
    // 'error' is special on an EventEmitter: it throws with no listener.
    return typeof event?.name === 'string' && event.name as string !== 'error' ? event : null
  } catch {
    return null
  }
}

/** A page has connected. The setup window is never where item checks should go. */
export function addPage (page: WebSocket, isSetupWindow: boolean, logger: Logger): void {
  pages.add(page)
  if (!isSetupWindow || !lastActive) lastActive = page

  page.on('message', (data) => {
    const event = readEvent(String(data))
    if (event) heard(page, event)
    else logger.write('warn [server] Ignored a message it couldn\'t read.')
  })

  page.on('close', () => {
    pages.delete(page)
    if (pages.size !== 1) return
    // The one that stays when the browser tabs are closed is the overlay. It
    // doesn't know it is in use again, so that is said for it.
    const [left] = pages
    heard(left, { name: 'CLIENT->MAIN::used-recently', payload: { isOverlay: true } })
  })

  page.send(JSON.stringify({ name: 'MAIN->CLIENT::log-entry', payload: { message: logger.history } } satisfies IpcEvent))
}
