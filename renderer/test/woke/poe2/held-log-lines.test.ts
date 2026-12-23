// Log lines that come before a tool's own data is in (PoE 2's lazily loaded
// chunks) are kept and handed over in order once it is (shared/game-log.ts).
import { effectScope } from 'vue'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { heldUntil } from '@/web/woke/shared/game-log'
import type { LogLine } from '@/web/woke/shared/game-log'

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
