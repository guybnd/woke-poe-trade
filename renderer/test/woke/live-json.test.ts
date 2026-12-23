// The one loader for public/data files (app/live-json.ts).
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { liveJson } from '@/web/woke/app/live-json'

const live = vi.hoisted(() => ({ listeners: new Set<() => void>() }))
vi.mock('@/web/woke/app/live-data', () => ({
  dataFileUrl: (file: string) => `/data/${file}`,
  onSharedDataChange: (fn: () => void) => { live.listeners.add(fn); return () => { live.listeners.delete(fn) } }
}))
const newerData = () => { for (const fn of live.listeners) fn() }

// Each request waits for its answer.
let requests: Array<{ url: string, answer: (body: unknown, status?: number) => void }> = []
beforeEach(() => {
  requests = []
  live.listeners.clear()
  vi.stubGlobal('fetch', async (url: string) => await new Promise<Response>(resolve => {
    requests.push({ url, answer: (body, status = 200) => { resolve(new Response(JSON.stringify(body), { status })) } })
  }))
})
afterEach(() => { vi.unstubAllGlobals() })

describe('liveJson', () => {
  it('reads once for every caller, parsed', async () => {
    const file = liveJson('a.json', (d: { n: number }) => d.n + 1)
    const a = file.load()
    expect(file.load()).toBe(a)
    requests[0].answer({ n: 1 })
    expect(await a).toBe(2)
    expect(file.load()).toBe(a)
    expect(requests.map(r => r.url)).toEqual(['/data/a.json'])
  })

  it('a bad status fails even with a readable body; the next ask reads again', async () => {
    const failed = vi.fn()
    const use = vi.fn()
    const file = liveJson<{ n: number }>('a.json', undefined, { failed, use })
    const a = file.load()
    requests[0].answer({ n: 0 }, 404)
    await expect(a).rejects.toThrow('a.json: HTTP 404')
    expect(failed).toHaveBeenCalledTimes(1)
    const b = file.load()
    requests[1].answer({ n: 1 })
    expect(await b).toEqual({ n: 1 })
    expect(use.mock.calls).toEqual([[{ n: 1 }]])
  })

  it('orNull gives null for a failed read, a failed parse too', async () => {
    const file = liveJson('a.json', () => { throw new Error('not a table') }, { orNull: true })
    const a = file.load()
    requests[0].answer({})
    expect(await a).toBeNull()
    expect(file.load()).not.toBe(a)
  })

  it("each game's file is kept apart", async () => {
    let game = 'poe1'
    const file = liveJson<string>(() => `${game}.json`)
    const one = file.load()
    game = 'poe2'
    const two = file.load()
    requests[0].answer('one')
    requests[1].answer('two')
    expect(await two).toBe('two')
    game = 'poe1'
    expect(file.load()).toBe(one)
    expect(await one).toBe('one')
    expect(requests).toHaveLength(2)
  })

  it('newer data drops the read; one it overtook, done or failed, follows the newest', async () => {
    const use = vi.fn()
    const failed = vi.fn()
    const changed = vi.fn()
    const file = liveJson<string>('a.json', undefined, { use, failed, changed })
    newerData()
    expect(changed.mock.calls).toEqual([[false]])
    const old = file.load()
    newerData()
    const older = file.load()
    newerData()
    expect(changed.mock.calls).toEqual([[false], [true], [true]])
    const now = file.load()
    requests[2].answer('new')
    expect(await now).toBe('new')
    requests[0].answer('old')
    requests[1].answer('', 500)
    expect(await old).toBe('new')
    expect(await older).toBe('new')
    expect(use.mock.calls).toEqual([['new']])
    expect(failed).not.toHaveBeenCalled()
    expect(file.load()).toBe(now)
  })

  it('an overtaken read waits for the newer one, and fails only if that does', async () => {
    const seen: string[] = []
    const file = liveJson<string>('a.json', undefined, { use: v => { seen.push(v) }, changed: was => { if (was) file.load().catch(() => {}) } })
    const first = file.load().then(() => [...seen])
    newerData()
    requests[0].answer('old')
    await new Promise(resolve => setTimeout(resolve, 0))
    requests[1].answer('new')
    expect(await first).toEqual(['new'])
    newerData()
    const second = file.load()
    newerData()
    requests[2].answer('older')
    await new Promise(resolve => setTimeout(resolve, 0))
    requests[3].answer('', 500)
    await expect(second).rejects.toThrow('500')
  })

  it('overtaken with nobody asking again: its own data', async () => {
    const use = vi.fn()
    const file = liveJson<string>('a.json', undefined, { use })
    const old = file.load()
    newerData()
    requests[0].answer('old')
    expect(await old).toBe('old')
    expect(use).not.toHaveBeenCalled()
  })

  it('a bundled file is kept through newer data, a read still running too', async () => {
    const use = vi.fn()
    const file = liveJson<string>('a.json', undefined, { bundled: true, use })
    const a = file.load()
    newerData()
    expect(file.load()).toBe(a)
    requests[0].answer('own')
    await a
    expect(use.mock.calls).toEqual([['own']])
  })

  it('forget drops the read without new data', async () => {
    const file = liveJson<number>('a.json')
    const a = file.load()
    file.forget()
    expect(file.load()).not.toBe(a)
    expect(requests).toHaveLength(2)
  })
})
