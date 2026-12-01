// The tier table on a price check mod row: over the tier label ("T2") it opens
// at once, over the mod's text after a moment (Guy, 2026-12-01).
import { afterEach, describe, expect, it, vi } from 'vitest'
import type { ParsedItem } from '@/parser'
import type { StatFilter } from '@/web/price-check/filters/interfaces'

const shown: unknown[] = []
const tip: { value: { content: unknown } | null } = { value: null }
let hides = 0
vi.mock('@/web/woke/ui/tooltip/tooltip', () => ({ tip, showTipAt: (_el: unknown, c: unknown) => { shown.push(c); tip.value = { content: c } }, hideTip: () => { hides++; tip.value = null } }))
vi.mock('@/web/woke/price-insight/mod-tip', () => ({ modTipFor: async () => ({ kind: 'mod', steps: [], mine: 2 }), warmModTip: () => {} }))
vi.mock('vue', async (orig) => ({ ...(await orig<typeof import('vue')>()), onBeforeUnmount: () => {} }))

const { useModTipHover } = await import('@/web/woke/price-insight/mod-tip-hover')

const filter = { roll: { value: 1 }, sources: [{}], tag: 'explicit' } as unknown as StatFilter
const item = {} as ParsedItem
const el = { isConnected: true, matches: () => true } as unknown as HTMLElement
const ev = { currentTarget: el } as unknown as MouseEvent
const flush = async () => { for (let i = 0; i < 5; i++) await Promise.resolve() }

afterEach(() => { shown.length = 0; tip.value = null; hides = 0; vi.useRealTimers() })

describe('mod row tier table hover', () => {
  it('opens at once over the tier label', async () => {
    vi.useFakeTimers()
    const h = useModTipHover(() => ({ item, filter }))
    h.enterNow(ev)
    await vi.dynamicImportSettled()
    await flush()
    expect(shown).toHaveLength(1)
  })

  it('waits a moment over the mod text', async () => {
    vi.useFakeTimers()
    const h = useModTipHover(() => ({ item, filter }))
    h.enter(ev)
    await flush()
    expect(shown).toHaveLength(0)
    await vi.advanceTimersByTimeAsync(260)
    await vi.dynamicImportSettled()
    await flush()
    expect(shown).toHaveLength(1)
  })

  it('never shows a table for a hover that already left', async () => {
    const h = useModTipHover(() => ({ item, filter }))
    h.enterNow(ev)
    h.leave()
    await vi.dynamicImportSettled()
    await flush()
    expect(shown).toHaveLength(0)
  })

  it('moves the table from the tier label onto the text without a gap', async () => {
    vi.useFakeTimers()
    const h = useModTipHover(() => ({ item, filter }))
    h.enterNow(ev)
    await vi.dynamicImportSettled()
    await flush()
    h.leave()
    h.enter(ev)
    await vi.dynamicImportSettled()
    await flush()
    expect(shown).toHaveLength(2)
  })
  it("leaves a tooltip another row opened after it, such as a listing's", async () => {
    vi.useFakeTimers()
    const h = useModTipHover(() => ({ item, filter }))
    h.enterNow(ev)
    await vi.dynamicImportSettled()
    await flush()
    h.leave()
    tip.value = { content: { kind: 'item' } }
    await vi.advanceTimersByTimeAsync(10)
    expect(hides).toBe(0)
    expect(tip.value).not.toBeNull()
  })
})
