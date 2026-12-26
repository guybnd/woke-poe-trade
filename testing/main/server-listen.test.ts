// main/src/server.ts with --listen: a page on another device gets the tools,
// this PC's page gets everything, and each hears its own answers only.
import { describe, it, expect, beforeAll, afterAll } from 'vitest'
import type { Socket } from 'node:net'
import WebSocket from '../../main/node_modules/ws'
import type { IpcEvent } from '../../ipc/types'

let port = 0
let mod: typeof import('../../main/src/server')
let far = false
const args = process.argv

beforeAll(async () => {
  process.argv = [...args, '--listen=127.0.0.1:0']
  mod = await import('../../main/src/server')
  // Stands in for another device: the next connection comes from one.
  mod.server.prependListener('connection', (s: Socket) => { if (far) Object.defineProperty(s, 'remoteAddress', { value: '192.168.1.77' }) })
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  port = await mod.startServer({ info: { state: 'initial' } } as any, { history: '', write: () => {} } as any)
  mod.eventPipe.onEventAnyClient('CLIENT->MAIN::woke-request', ({ id, op }) => {
    const answer = mod.eventPipe.answerTo()
    setTimeout(() => { answer({ name: 'MAIN->CLIENT::woke-response', payload: { id, ok: true, data: op } }) }, 20)
  })
})

afterAll(() => {
  process.argv = args
  mod.server.closeAllConnections()
  return new Promise<void>(resolve => { mod.server.close(() => { resolve() }) })
})

async function page (fromAfar: boolean) {
  const { name, value } = mod.appPageCookie()
  far = fromAfar
  const ws = new WebSocket(`ws://127.0.0.1:${port}/events`, { origin: `http://127.0.0.1:${port}`, headers: { cookie: `${name}=${value}` } })
  await new Promise((resolve, reject) => { ws.on('open', resolve); ws.on('error', reject) })
  far = false
  const heard: IpcEvent[] = []
  ws.on('message', (d: Buffer) => { heard.push(JSON.parse(d.toString())) })
  const ask = (id: number, op: string) => { ws.send(JSON.stringify({ name: 'CLIENT->MAIN::woke-request', payload: { id, op, args: null } })) }
  const answers = () => heard.filter(e => e.name === 'MAIN->CLIENT::woke-response').map(e => e.payload)
  return { ws, ask, answers }
}

describe('--listen', () => {
  it('another device can\'t ask for this PC\'s programs, and this PC\'s page can', async () => {
    const [here, there] = [await page(false), await page(true)]
    here.ask(1, 'pob-open')
    there.ask(2, 'pob-open')
    there.ask(3, 'game')
    await expect.poll(() => there.answers().length).toBe(2)
    expect(there.answers()).toMatchObject([{ id: 2, ok: false, error: 'This only works on the PC the app runs on.' }, { id: 3, ok: true, data: 'game' }])
    // Nobody hears another page's answers.
    await expect.poll(() => here.answers()).toMatchObject([{ id: 1, ok: true, data: 'pob-open' }])
    here.ws.close(); there.ws.close()
  })

  it('gets the settings back when it names a file, and the rest is kept in order', async () => {
    const there = await page(true)
    const saves: string[] = []
    mod.eventPipe.onEventAnyClient('CLIENT->MAIN::save-config', ({ contents }) => { saves.push(contents) })
    const save = (extra: object) => { there.ws.send(JSON.stringify({ name: 'CLIENT->MAIN::save-config', payload: { contents: JSON.stringify({ widgets: [], ...extra }), isTemporary: false } })) }
    save({ n: 1 })
    save({ clientLog: 'C:\\other.txt' })
    save({ n: 2 })
    there.ask(9, 'game')
    await expect.poll(() => there.answers().length).toBe(1)
    expect(saves.map(s => JSON.parse(s).n)).toEqual([1, 2])
    there.ws.close()
  })
})
