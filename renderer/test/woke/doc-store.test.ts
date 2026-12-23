// The shared store for one saved document (shared/doc-store.ts): never writes
// over a file it hasn't read, keeps what couldn't be saved, and stays in the
// league and game each change was made for.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { fakeDocs } from '../helpers/fake-docs'

const host = fakeDocs()
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: host.request }))

const { DOC_RETRY_MS, docStore } = await import('@/web/woke/shared/doc-store')
const { activeGame } = await import('@/web/woke/game')
const { netWorthDocs } = await import('@/web/woke/shared/net-worth-docs')

const list = (more: { old?: () => Promise<unknown>, fresh?: boolean } = {}) => docStore<string[]>({
  collection: netWorthDocs,
  parse: (raw) => Array.isArray(raw) ? raw.filter(x => typeof x === 'string') : [],
  empty: () => [],
  ...more
})
const add = (x: string) => (l: string[]) => [...l, x]

beforeEach(() => { host.reset(); vi.useFakeTimers() })
afterEach(() => { vi.useRealTimers(); activeGame.value = 'poe1' })

describe.each([['poe1', 'net-worth'], ['poe2', 'net-worth-poe2']] as const)('a saved document (%s)', (game, col) => {
  beforeEach(() => { activeGame.value = game })

  it('reads the file once, checked, and writes each change', async () => {
    host.set(`${col}/A`, ['a', 5])
    const s = list()
    expect(s.ready.value).toBe(false)
    expect(await Promise.all([s.load('A'), s.load('A')])).toEqual([true, true])
    expect(s.value.value).toEqual(['a'])
    expect(s.ready.value).toBe(true)
    expect(await s.update(add('b'))).toBe(true)
    expect(host.get(`${col}/A`)).toEqual(['a', 'b'])
    expect(await s.update(l => l)).toBe(true)
    expect(host.puts).toHaveLength(1)
  })

  it('no file yet: starts empty, or from where an older version kept it', async () => {
    const s = list()
    expect(await s.load('A')).toBe(true)
    expect(s.value.value).toEqual([])
    const from = list({ old: async () => ['old'] })
    await from.load('A')
    expect(from.value.value).toEqual(['old'])
    expect(host.puts).toEqual([])
    await from.update(add('new'))
    expect(host.get(`${col}/A`)).toEqual(['old', 'new'])
  })

  it('a change made before the read shows at once and goes on top of the file', async () => {
    host.set(`${col}/A`, ['a'])
    const s = list()
    const done = s.update(add('b'), 'A')
    expect(s.value.value).toEqual(['b'])
    expect(await done).toBe(true)
    expect(host.get(`${col}/A`)).toEqual(['a', 'b'])
  })

  it('locked: nothing is written, and the changes go in when it reads a minute later', async () => {
    host.set(`${col}/A`, ['a'])
    host.state.locked = true
    const s = list()
    expect(await s.load('A')).toBe(false)
    expect(s.error.value).toBe('EBUSY')
    expect(await s.update(add('b'))).toBe(false)
    await s.flush()
    expect(host.puts).toEqual([])
    expect(s.ready.value).toBe(false)
    host.state.locked = false
    await vi.advanceTimersByTimeAsync(DOC_RETRY_MS)
    expect(s.ready.value).toBe(true)
    expect(s.error.value).toBe('')
    expect(host.get(`${col}/A`)).toEqual(['a', 'b'])
    expect(s.value.value).toEqual(['a', 'b'])
  })

  it('a failed write is kept: sent again a minute later, or on flush', async () => {
    const s = list()
    await s.load('A')
    host.state.putFails = true
    expect(await s.update(add('b'))).toBe(false)
    expect(s.value.value).toEqual(['b'])
    host.state.putFails = false
    await vi.advanceTimersByTimeAsync(DOC_RETRY_MS)
    expect(host.get(`${col}/A`)).toEqual(['b'])
    host.state.putFails = true
    await s.update(add('c'))
    host.state.putFails = false
    await s.flush()
    expect(host.get(`${col}/A`)).toEqual(['b', 'c'])
  })

  it('two quick changes, the first write fails: both are in the file, neither reports a failure', async () => {
    const s = list()
    await s.load('A')
    host.state.putFails = true
    const first = s.update(add('a'))
    host.state.putFails = false
    const second = s.update(add('b'))
    expect(await Promise.all([first, second])).toEqual([true, true])
    expect(host.get(`${col}/A`)).toEqual(['a', 'b'])
  })

  it('several changes waiting on one locked file all go in, in order, in one write', async () => {
    host.set(`${col}/A`, ['a'])
    host.state.locked = true
    const s = list()
    expect(await Promise.all([s.update(add('b'), 'A'), s.update(add('c'), 'A')])).toEqual([false, false])
    expect(await s.update(l => l.filter(x => x !== 'b'), 'A')).toBe(false)
    expect(await s.update(add('d'), 'A')).toBe(false)
    expect(s.value.value).toEqual(['c', 'd'])
    host.state.locked = false
    await vi.advanceTimersByTimeAsync(DOC_RETRY_MS)
    expect(host.get(`${col}/A`)).toEqual(['a', 'c', 'd'])
    expect(host.puts).toHaveLength(1)
  })

  it('fresh: reads the file again before a change, unless an earlier one is still unsaved', async () => {
    host.set(`${col}/A`, ['a'])
    const s = list({ fresh: true })
    await s.update(add('b'), 'A')
    host.set(`${col}/A`, ['a', 'b', 'theirs'])
    expect(await s.update(add('c'))).toBe(true)
    expect(host.get(`${col}/A`)).toEqual(['a', 'b', 'theirs', 'c'])
    host.state.putFails = true
    expect(await s.update(add('d'))).toBe(false)
    host.state.putFails = false
    expect(await s.update(add('e'))).toBe(true)
    expect(host.get(`${col}/A`)).toEqual(['a', 'b', 'theirs', 'c', 'd', 'e'])
  })

  it('a league switched mid-read: each league keeps its own, only the picked one shows', async () => {
    host.set(`${col}/A`, ['a'])
    host.set(`${col}/B`, ['b'])
    const s = list()
    const a = s.update(add('a2'), 'A')
    await s.load('B')
    expect(await a).toBe(true)
    expect(s.value.value).toEqual(['b'])
    expect(await s.update(add('a3'), 'A')).toBe(true)
    expect(s.value.value).toEqual(['b'])
    expect(host.get(`${col}/A`)).toEqual(['a', 'a2', 'a3'])
    expect(host.get(`${col}/B`)).toEqual(['b'])
  })

  it('a change waiting on a locked file still goes to its own league after a switch', async () => {
    host.set(`${col}/A`, ['a'])
    host.state.locked = true
    const s = list()
    await s.update(add('a2'), 'A')
    host.state.locked = false
    await s.load('B')
    await vi.advanceTimersByTimeAsync(DOC_RETRY_MS)
    expect(host.get(`${col}/A`)).toEqual(['a', 'a2'])
    expect(host.docs.has(`${col}/B`)).toBe(false)
    await s.load('A')
    expect(s.value.value).toEqual(['a', 'a2'])
  })
})

it('a game switch: the same league in the other game is another document', async () => {
  host.set('net-worth/Standard', ['poe1'])
  host.set('net-worth-poe2/Standard', ['poe2'])
  const s = list()
  await s.load('Standard')
  activeGame.value = 'poe2'
  await s.update(add('new'))
  expect(s.value.value).toEqual(['poe2', 'new'])
  expect(host.get('net-worth/Standard')).toEqual(['poe1'])
  expect(host.get('net-worth-poe2/Standard')).toEqual(['poe2', 'new'])
})
