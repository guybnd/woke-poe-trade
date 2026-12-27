// The fake electron, with a site that this comparison answers for: no call
// leaves the PC. Each request goes out on stdout, its reply comes in on stdin.
import { EventEmitter } from 'events'
import { clock } from './clock'
export * from '../../../../testing/fake-host/stubs/electron'

const waiting = new Map<number, (r: any) => void>()
let last = 0
export function replied (r: any) {
  const done = waiting.get(r.id)!
  waiting.delete(r.id)
  clock.asking--
  clock.pass(r.took)
  done(r)
}

export const net = {
  request (o: { url: string, method: string }) {
    const req: any = new EventEmitter()
    let body: string | null = null
    req.abort = () => {}
    req.write = (b: string) => { body = b }
    req.end = () => {
      const id = ++last
      clock.asking++
      waiting.set(id, (r) => {
        if (r.error) { req.emit('error', new Error(r.error)); return }
        if (r.status >= 300 && r.status < 400) { req.emit('redirect', r.status, 'GET', '', r.headers); return }
        const res: any = new EventEmitter()
        res.statusCode = r.status
        res.headers = r.headers
        req.emit('response', res)
        res.emit('data', Buffer.from(r.body, 'utf8'))
        res.emit('end')
      })
      process.stdout.write(JSON.stringify({ request: { id, method: o.method, url: o.url, body } }) + '\n')
    }
    return req
  }
}
