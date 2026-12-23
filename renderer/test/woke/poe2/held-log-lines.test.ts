// Log lines that come before a tool's own data is in (PoE 2's lazily loaded
// chunks) are kept and handed over in order once it is (shared/game-log.ts).
import { effectScope } from 'vue'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { heldUntil } from '@/web/woke/shared/game-log'
import type { LogLine } from '@/web/woke/shared/game-log'
import { loadPoe2Drops } from '@/web/woke/drop-counter/poe2/drops'

const areas = vi.hoisted(() => ({ load: null as null | (() => Promise<unknown>) }))
vi.mock('@/assets/data/poe2/areas', () => ({ loadPoe2Areas: () => areas.load!() }))
vi.mock('@/web/woke/search/poe2/items', () => ({ readIndex: () => null }))
vi.mock('@/web/background/Prices', () => ({ usePoeninja: () => ({ queuePricesFetch () {} }) }))

const batch = (line: string): LogLine[] => [{ line, at: 0, ev: null }]
function gate () {
  let open = () => {}
  let fail = () => {}
  const ready = new Promise<void>((resolve, reject) => { open = resolve; fail = () => { reject(new Error('no')) } })
  return { ready, open, fail }
}
const settle = () => new Promise(resolve => setTimeout(resolve))
afterEach(() => { vi.restoreAllMocks() })

describe('heldUntil', () => {
  it('keeps lines until ready, then hands each over once and in order', async () => {
    const { ready, open } = gate()
    const seen: string[] = []
    const read = heldUntil(ready, lines => { seen.push(...lines.map(l => l.line)) })
    read(batch('a'))
    read(batch('b'))
    expect(seen).toEqual([])
    open()
    await settle()
    read(batch('c'))
    expect(seen).toEqual(['a', 'b', 'c'])
  })

  it('lets them through when the data fails to load', async () => {
    const { ready, fail } = gate()
    const seen: string[] = []
    const read = heldUntil(ready, lines => { seen.push(lines[0].line) })
    read(batch('a'))
    fail()
    await settle()
    expect(seen).toEqual(['a'])
  })

  it('a batch that fails costs only itself', async () => {
    vi.spyOn(console, 'warn').mockImplementation(() => {})
    const { ready, open } = gate()
    const seen: string[] = []
    const read = heldUntil(ready, lines => { if (lines[0].line === 'a') throw new Error('x'); seen.push(lines[0].line) })
    read(batch('a'))
    read(batch('b'))
    open()
    await settle()
    expect(seen).toEqual(['b'])
  })

  it('drops what it kept when its tool closes first', async () => {
    const { ready, open } = gate()
    const seen: string[] = []
    const scope = effectScope()
    const read = scope.run(() => heldUntil(ready, lines => { seen.push(lines[0].line) }))!
    read(batch('a'))
    scope.stop()
    open()
    await settle()
    expect(seen).toEqual([])
  })
})

describe('Drop counter in PoE 2', () => {
  const CASTLE = 'Conquerors_Castle_Karui'

  it('is ready once the area table is in, so a map without Map in its id counts', async () => {
    let give: (table: unknown) => void = () => {}
    areas.load = () => new Promise(resolve => { give = resolve })
    const drops = loadPoe2Drops()
    expect(drops.isMap(CASTLE)).toBe(false)
    let ready = false
    drops.ready.then(() => { ready = true })
    await settle()
    expect(ready).toBe(false)
    give({ kind: (id: string) => id === CASTLE ? 'map' : undefined })
    await drops.ready
    expect(drops.isMap(CASTLE)).toBe(true)
  })

  it('is ready too when the table fails to load', async () => {
    areas.load = () => Promise.reject(new Error('offline'))
    await expect(loadPoe2Drops().ready).resolves.toBeUndefined()
  })
})
