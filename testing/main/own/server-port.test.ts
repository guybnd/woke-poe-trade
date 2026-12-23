// main/src/server.ts: the overlay's saved data belongs to port 8585. With that
// taken, any free port serves, and the page is told.
import { expect, it } from 'vitest'
import http from 'http'
import fs from 'fs'
import net from 'net'
import os from 'os'
import path from 'path'
import { server, startServer } from '../../../main/src/server'

it('falls back to a free port when 8585 is taken', async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-own-port-'))
  process.env.WOKE_FAKE_USER_DATA = dir
  // Taken by this test, or already by an app that runs on this PC.
  const other = net.createServer()
  await new Promise<void>(resolve => { other.once('error', () => { resolve() }); other.listen(8585, '127.0.0.1', () => { resolve() }) })
  const log: string[] = []
  try {
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    const port = await startServer({ info: { state: 'initial' } } as any, { history: '', write: (m: string) => { log.push(m) } } as any)
    expect(port).toBeGreaterThan(0)
    expect(port).not.toBe(8585)
    expect(log).toEqual(['warn [server] Port 8585 is in use, so saved window settings will look reset this run.'])
    const body = await new Promise<string>((resolve, reject) => {
      http.get({ host: '127.0.0.1', port, path: '/config' }, res => { let s = ''; res.on('data', d => { s += d }); res.on('end', () => { resolve(s) }) }).on('error', reject)
    })
    expect(JSON.parse(body)).toEqual({ version: '0.0.0-test', updater: { state: 'initial' }, contents: null, configNotice: 'port-busy' })
  } finally {
    server.closeAllConnections()
    await new Promise<void>(resolve => { server.close(() => { resolve() }) })
    await new Promise<void>(resolve => { other.close(() => { resolve() }) })
    fs.rmSync(dir, { recursive: true, force: true })
  }
})
