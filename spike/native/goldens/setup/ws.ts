// The page's connection without a network: one page, spoken to directly.
import { EventEmitter } from 'events'
export type WebSocket = EventEmitter & { send: (text: string) => void }
export const clients = new Set<WebSocket>()
let server: WebSocketServer
export class WebSocketServer extends EventEmitter {
  clients = clients
  constructor () { super(); server = this }
  handleUpgrade () {}
}
export function connect (hear: (text: string) => void) {
  const page = Object.assign(new EventEmitter(), { send: hear })
  clients.add(page)
  server.emit('connection', page, { url: '/events' })
  return (m: unknown) => { page.emit('message', Buffer.from(JSON.stringify(m))) }
}
