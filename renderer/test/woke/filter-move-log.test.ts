// The Price updates tab's log of price moves (move-log.ts): per-day files,
// one index, read when asked, never written over a file it couldn't read.
import { describe, it, expect } from 'vitest'
import { dayKey, dayOf, LOG_DAYS, MOVE_LOG_KEY, useMoveLog } from '@/web/woke/loot-filter/move-log'
import type { LoggedMove } from '@/web/woke/loot-filter/move-log'

const AT = new Date(2026, 11, 22, 14, 0).getTime()
const DAY = dayOf(AT)
const move = (k: string, over: Partial<LoggedMove> = {}): LoggedMove => ({ k: `orbs|${k}`, n: k, c: 'orbs', f: 2, t: 3, a: 1, b: 3, w: 'auto', at: AT, ...over })

function fakeDocs () {
  const docs = new Map<string, unknown>()
  let fail = false
  let failDelete = false
  const slow: Array<() => void> = []
  let slowNext = false
  const request = async (op: string, args: Record<string, unknown>) => {
    const id = `${String(args.collection)}/${String(args.key)}`
    if (op === 'doc-get' || op === 'doc-get-strict') {
      if (fail) throw new Error('timed out')
      const v = docs.get(id) ?? null
      if (slowNext) { slowNext = false; await new Promise<void>(resolve => slow.push(resolve)) }
      return v == null ? null : JSON.parse(JSON.stringify(v))
    }
    if (op === 'doc-put') { docs.set(id, JSON.parse(JSON.stringify(args.value))); return true }
    if (op === 'doc-delete') { if (failDelete) throw new Error('locked'); docs.delete(id); return true }
    throw new Error(op)
  }
  return { docs, request, setFail: (v: boolean) => { fail = v }, setFailDelete: (v: boolean) => { failDelete = v }, slowRead: () => { slowNext = true }, release: () => { slow.splice(0).forEach(r => { r() }) } }
}

describe('move log', () => {
  it('keeps each day in its own file and counts in the index', async () => {
    const f = fakeDocs()
    const log = useMoveLog(() => 'loot-filter', f.request)
    await log.append('Keepers', [move('Divine Orb'), move('Chaos Orb', { f: 3, t: 2 }), move('Vaal Orb', { w: 'kept' })])
    expect(f.docs.get(`loot-filter/${dayKey(DAY)}`)).toEqual({ Keepers: expect.any(Array) })
    expect(log.daysOf('Keepers')).toEqual([{ day: DAY, count: [1, 1, 1] }])
    expect((await log.loadDay('Keepers', DAY)).map(m => m.n)).toEqual(['Vaal Orb', 'Chaos Orb', 'Divine Orb'])
  })

  it('a move made again (a quit before the hold saved) is logged once', async () => {
    const f = fakeDocs()
    const log = useMoveLog(() => 'loot-filter', f.request)
    await log.append('Keepers', [move('Divine Orb')])
    await log.append('Keepers', [move('Divine Orb', { at: AT + 60_000 })])
    expect(await log.loadDay('Keepers', DAY)).toHaveLength(1)
  })

  it('a day read while a move is written can\'t put the old day back', async () => {
    const f = fakeDocs()
    f.docs.set(`loot-filter/${dayKey(DAY)}`, { Keepers: [move('Exalted Orb')] })
    const log = useMoveLog(() => 'loot-filter', f.request)
    f.slowRead()
    const opened = log.loadDay('Keepers', DAY)
    const wrote = log.append('Keepers', [move('Divine Orb')])
    await new Promise(resolve => setTimeout(resolve, 10))
    f.release()
    await opened
    await wrote
    await log.append('Keepers', [move('Chaos Orb')])
    expect((await log.loadDay('Keepers', DAY)).map(m => m.n)).toEqual(['Chaos Orb', 'Divine Orb', 'Exalted Orb'])
    expect((f.docs.get(`loot-filter/${dayKey(DAY)}`) as { Keepers: LoggedMove[] }).Keepers).toHaveLength(3)
  })

  it('never writes over files it couldn\'t read', async () => {
    const f = fakeDocs()
    f.docs.set(`loot-filter/${MOVE_LOG_KEY}`, { v: 1, leagues: { Keepers: { '2026-12-20': [5, 0, 0] } } })
    f.docs.set(`loot-filter/${dayKey(DAY)}`, { Keepers: [move('Exalted Orb')] })
    const log = useMoveLog(() => 'loot-filter', f.request)
    f.setFail(true)
    await log.append('Keepers', [move('Divine Orb')])
    expect(f.docs.get(`loot-filter/${dayKey(DAY)}`)).toEqual({ Keepers: [move('Exalted Orb')] })
    f.setFail(false)
    await log.append('Keepers', [move('Chaos Orb')])
    expect(log.daysOf('Keepers').map(d => d.day)).toEqual([DAY, '2026-12-20'])
    expect((await log.loadDay('Keepers', DAY)).map(m => m.n)).toEqual(['Chaos Orb', 'Exalted Orb'])
  })

  it('keeps LOG_DAYS days: an older day leaves its file, and a file no league lists is deleted', async () => {
    const f = fakeDocs()
    const old = Array.from({ length: LOG_DAYS }, (_, i) => dayOf(AT - (LOG_DAYS - i) * 86_400_000))
    f.docs.set(`loot-filter/${MOVE_LOG_KEY}`, { v: 1, leagues: { Keepers: Object.fromEntries(old.map(d => [d, [1, 0, 0]])), Standard: { [old[1]]: [1, 0, 0] } } })
    f.docs.set(`loot-filter/${dayKey(old[0])}`, { Keepers: [move('Exalted Orb')] })
    f.docs.set(`loot-filter/${dayKey(old[1])}`, { Keepers: [move('Exalted Orb')], Standard: [move('Chaos Orb')] })
    const log = useMoveLog(() => 'loot-filter', f.request)
    await log.append('Keepers', [move('Divine Orb')])
    expect(log.daysOf('Keepers')).toHaveLength(LOG_DAYS)
    expect(log.daysOf('Keepers').map(d => d.day)).not.toContain(old[0])
    expect(f.docs.has(`loot-filter/${dayKey(old[0])}`)).toBe(false)
    await log.append('Keepers', [move('Vaal Orb', { at: AT + 86_400_000 })])
    // Still Standard's day: only Keepers' moves leave it.
    expect(f.docs.get(`loot-filter/${dayKey(old[1])}`)).toEqual({ Standard: [move('Chaos Orb')] })
  })

  it('a day file it failed to delete is deleted next time (PoE 2 files)', async () => {
    const f = fakeDocs()
    const old = Array.from({ length: LOG_DAYS }, (_, i) => dayOf(AT - (LOG_DAYS - i) * 86_400_000))
    f.docs.set(`loot-filter-poe2/${MOVE_LOG_KEY}`, { v: 1, leagues: { Fate: Object.fromEntries(old.map(d => [d, [1, 0, 0]])) } })
    f.docs.set(`loot-filter-poe2/${dayKey(old[0])}`, { Fate: [move('Exalted Orb')] })
    const log = useMoveLog(() => 'loot-filter-poe2', f.request)
    f.setFailDelete(true)
    await log.append('Fate', [move('Divine Orb')])
    expect(f.docs.has(`loot-filter-poe2/${dayKey(old[0])}`)).toBe(true)
    f.setFailDelete(false)
    await log.append('Fate', [move('Chaos Orb')])
    expect(f.docs.has(`loot-filter-poe2/${dayKey(old[0])}`)).toBe(false)
  })

  it('PoE 2 keeps its own files', async () => {
    const f = fakeDocs()
    const log = useMoveLog(() => 'loot-filter-poe2', f.request)
    await log.append('Conquerors of Wraeclast', [move('Orb of Annulment')])
    expect(f.docs.has(`loot-filter-poe2/${dayKey(DAY)}`)).toBe(true)
    expect(f.docs.has(`loot-filter/${dayKey(DAY)}`)).toBe(false)
  })
})
