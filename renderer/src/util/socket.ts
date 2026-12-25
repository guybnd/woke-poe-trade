// A websocket that comes back: when the connection drops for any reason but a
// normal close, it connects again a second later, for as long as it takes.
const RETRY_MS = 1000
// Closed on purpose: normal close, page going away, no code given.
const NORMAL = new Set([1000, 1001, 1005])

export class LastingSocket {
  private ws!: WebSocket

  constructor (private readonly url: string, private readonly on: { open: () => void, message: (data: string) => void, lost?: () => void }) {
    this.connect()
  }

  private connect () {
    const ws = this.ws = new WebSocket(this.url)
    ws.onopen = () => { this.on.open() }
    ws.onmessage = (e) => { this.on.message(e.data as string) }
    ws.onclose = (e) => {
      if (NORMAL.has(e.code)) return
      this.on.lost?.()
      setTimeout(() => { this.connect() }, RETRY_MS)
    }
  }

  send (text: string) {
    this.ws.send(text)
  }
}
