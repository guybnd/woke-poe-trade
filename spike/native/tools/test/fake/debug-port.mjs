// A browser's debug port for a made-up app: the list of its pages, and what one of them is told.
import { createHash } from 'node:crypto'
import http from 'node:http'

const KEY = '258EAFA5-E914-47DA-95CA-C5AB0DC85B11'
/** One short message of a client, or null: those of the tests come whole. */
function read (b) {
  if (b.length < 6 || (b[0] & 15) !== 1) return null
  const long = (b[1] & 127) === 126, at = long ? 4 : 2, size = long ? b.readUInt16BE(2) : b[1] & 127
  return Buffer.from(b.subarray(at + 4, at + 4 + size).map((c, i) => c ^ b[at + i % 4])).toString()
}
function frame (text) {
  const b = Buffer.from(text)
  return Buffer.concat([b.length < 126 ? Buffer.from([129, b.length]) : Buffer.from([129, 126, b.length >> 8, b.length & 255]), b])
}
/** `pages()`: their addresses now. `told(method, nth page)`: a page was told that; the answer is empty. */
export function debugPort (port, pages, told = () => {}) {
  const open = new Set()
  const server = http.createServer((q, a) => a.end(JSON.stringify(pages().map((url, i) => ({ type: 'page', url, webSocketDebuggerUrl: `ws://127.0.0.1:${port}/page/${i}` })))))
  server.on('upgrade', (q, socket) => {
    open.add(socket)
    socket.on('close', () => open.delete(socket)).on('error', () => {})
    socket.write(`HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ${createHash('sha1').update(q.headers['sec-websocket-key'] + KEY).digest('base64')}\r\n\r\n`)
    socket.on('data', b => {
      const text = read(b)
      if (text === null) return socket.end()
      const { id, method } = JSON.parse(text)
      socket.write(frame(JSON.stringify({ id, result: {} })))
      told(method, +q.url.split('/').at(-1))
    })
  })
  server.shut = () => { for (const s of open) s.destroy(); server.close(); server.closeAllConnections() }
  return new Promise(resolve => server.listen(port, '127.0.0.1', () => resolve(server)).unref())
}
