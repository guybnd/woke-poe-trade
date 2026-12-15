// The overlay's trade/poe.ninja proxy: a connection that drops while the
// answer is coming in (net::ERR_CONNECTION_RESET) is logged and ends that one
// call. It used to be an uncaught error, filed as an "Error in the app" crash.
import { describe, it, expect, vi } from 'vitest'
import { EventEmitter } from 'node:events'
import { PassThrough } from 'node:stream'

const requests: EventEmitter[] = []
vi.mock('electron', () => ({
  app: { userAgentFallback: 'test' },
  session: { defaultSession: { webRequest: { onHeadersReceived: vi.fn() } } },
  net: {
    request: vi.fn(() => {
      const r = new PassThrough()
      requests.push(r)
      return r
    })
  }
}))
const { HttpProxy } = await import('../../main/src/proxy')

function call (url: string) {
  const routes = new EventEmitter()
  const logger = { write: vi.fn() }
  // eslint-disable-next-line no-new
  new HttpProxy(routes, logger as never)
  const req = Object.assign(new PassThrough(), { url, method: 'GET', headers: {} })
  const res = Object.assign(new PassThrough(), { writeHead: vi.fn(), destroy: vi.fn() })
  routes.emit('request', req, res)
  return { proxyReq: requests[requests.length - 1], res, logger }
}

describe('proxy: dropped connections', () => {
  it('a reset during the answer is logged once, not thrown', async () => {
    const { proxyReq, res, logger } = call('/proxy/poe.ninja/api/data/x')
    const proxyRes = Object.assign(new PassThrough(), { statusCode: 200, statusMessage: 'OK', headers: {} })
    proxyReq.emit('response', proxyRes)
    const err = new Error('net::ERR_CONNECTION_RESET')
    // As Electron does it: the answer is destroyed (its error comes a tick
    // later), then the request fails with the same error.
    proxyRes.destroy(err)
    proxyReq.emit('error', err)
    expect(() => proxyRes.emit('error', err)).not.toThrow()
    await new Promise(resolve => setImmediate(resolve))
    expect(res.destroy).toHaveBeenCalledWith(err)
    expect(logger.write).toHaveBeenCalledTimes(1)
    expect(logger.write).toHaveBeenCalledWith(expect.stringContaining('net::ERR_CONNECTION_RESET'))
  })

  it('a reset before any answer is logged, not thrown', () => {
    const { proxyReq, res, logger } = call('/proxy/www.pathofexile.com/api/trade/search/x')
    const err = new Error('net::ERR_CONNECTION_RESET')
    expect(() => proxyReq.emit('error', err)).not.toThrow()
    expect(res.destroy).toHaveBeenCalledWith(err)
    expect(logger.write).toHaveBeenCalledWith(expect.stringContaining('net::ERR_CONNECTION_RESET'))
  })
})
