// The page gives up on an answer (or closes): the app's request to the site ends too.
import { EventEmitter } from 'events'
import http from 'http'
import type { AddressInfo } from 'net'
import { PassThrough } from 'stream'
import { afterAll, beforeAll, expect, it, vi } from 'vitest'

const sent = vi.hoisted(() => [] as Array<{ request: NodeJS.ReadWriteStream, abort: ReturnType<typeof vi.fn> }>)
vi.mock('electron', () => ({
  app: { userAgentFallback: 'test' },
  net: {
    request: () => {
      const request = Object.assign(new PassThrough(), { abort: vi.fn() })
      sent.push({ request, abort: request.abort })
      return request
    }
  },
  session: { defaultSession: { webRequest: { onHeadersReceived: () => {} } } }
}))

/* eslint-disable import-x/first */
import { HttpProxy } from '../../../main/src/proxy'
import { tradeTraffic } from '../../../main/src/woke/trade-traffic'
/* eslint-enable import-x/first */

const server = http.createServer()
let base = ''
beforeAll(async () => {
  const routes = new EventEmitter()
  // eslint-disable-next-line no-new
  new HttpProxy(routes, { write: () => {} } as never)
  server.on('request', (req, res) => { routes.emit('request', req, res) })
  await new Promise<void>(resolve => { server.listen(0, '127.0.0.1', resolve) })
  base = `http://127.0.0.1:${(server.address() as AddressInfo).port}/proxy/www.pathofexile.com/api`
})
afterAll(() => { server.closeAllConnections(); server.close() })

const answer = (text: string) => {
  const res = Object.assign(new PassThrough(), { statusCode: 200, statusMessage: 'OK', headers: {} })
  sent.at(-1)!.request.emit('response', res)
  res.end(text)
}

it.each(['trade', 'trade2'])('%s: ended when the page gives up, left alone when it was answered', async (api) => {
  const failed = vi.spyOn(tradeTraffic, 'failed')
  sent.length = 0
  const url = `${base}/${api}/fetch/a?query=q`
  const answered = new Promise<string>((resolve, reject) => {
    http.get(url, (res) => {
      let text = ''
      res.on('data', part => { text += String(part) }).on('end', () => { resolve(text) })
    }).on('error', reject)
  })
  await vi.waitFor(() => { expect(sent).toHaveLength(1) })
  answer('{}')
  expect(await answered).toBe('{}')

  const dropped = http.get(url).on('error', () => {})
  await vi.waitFor(() => { expect(sent).toHaveLength(2) })
  dropped.destroy()
  await vi.waitFor(() => { expect(sent[1].abort).toHaveBeenCalledOnce() })
  // No longer under way, so the stash sync isn't held back by it.
  expect(failed).toHaveBeenCalledOnce()
  expect(sent[0].abort).not.toHaveBeenCalled()
  failed.mockRestore()
})
