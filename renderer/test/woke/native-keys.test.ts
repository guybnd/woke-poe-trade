// Where the native app draws a tool itself: Ctrl+Space's row for the run timer and
// what you saved in a tool, the game log warning, and trades it writes down.
import { afterEach, describe, expect, it, vi } from 'vitest'
import { defaultConfig, updateConfig } from '@/web/Config'
import { Host } from '@/web/background/IPC'
import { healthProblems } from '@/web/woke/dock/health'
import { commandRows } from '@/web/woke/search/rows/commands'
import type { Widget } from '@/web/overlay/widgets'

await vi.hoisted(async () => { (await import('../helpers/mount-setup')).stubPage() })

const g = globalThis as { wokeNative?: string[] }
const page = window as { chrome?: unknown }
afterEach(() => { delete g.wokeNative; delete page.chrome; vi.restoreAllMocks(); vi.useRealTimers(); healthProblems.clear() })

const timer = { wmId: 7, wmType: 'woke-run-timer', wmWants: 'hide', wmFlags: [] } as unknown as Widget
function pause () {
  const sent = vi.spyOn(Host, 'selfDispatch').mockImplementation(() => {})
  const wm = { widgets: { value: [timer] } } as never
  const all = (commandRows(wm, () => [], () => {}, () => {}).rows!('pause').rest ?? []).flatMap(s => s.entries)
  const row = all.find(e => e.name === 'Pause or resume the run timer') as unknown as { action: () => void }
  row.action()
  return sent
}

describe('the run timer from Ctrl+Space', () => {
  it('is paused by the page that draws it', () => {
    updateConfig(defaultConfig())
    expect(pause()).toHaveBeenCalledWith({ name: 'MAIN->CLIENT::widget-action', payload: { target: 'woke-run-timer:7:pause' } })
  })
  it('is paused by the native app that draws it', () => {
    updateConfig(defaultConfig())
    const post = vi.fn()
    g.wokeNative = ['woke-run-timer']
    page.chrome = { webview: { postMessage: post } }
    expect(pause()).not.toHaveBeenCalled()
    expect(post).toHaveBeenCalledWith('!{"toolKey":"woke-run-timer:7:pause"}')
  })
})

describe('a saved search picked in Ctrl+Space', () => {
  const post = vi.fn()
  afterEach(() => { post.mockClear() })
  it('is left to the page that draws the tool', async () => {
    const { openSavedNatively } = await import('@/web/woke/shared/native')
    g.wokeNative = ['menu']
    page.chrome = { webview: { postMessage: post } }
    expect(openSavedNatively('woke-trade-searches', '4', 9)).toBe(false)
    expect(post).not.toHaveBeenCalled()
  })
  it('is opened by the native app that draws the tool', async () => {
    const { openSavedNatively } = await import('@/web/woke/shared/native')
    g.wokeNative = ['woke-trade-searches']
    page.chrome = { webview: { postMessage: post } }
    expect(openSavedNatively('woke-trade-searches', '4', 9)).toBe(true)
    expect(post).toHaveBeenCalledWith('!{"showMe":"woke-trade-searches","saved":"4","id":9}')
  })
})

describe('the trades that Sessions sums up', () => {
  it('are read again when the native app wrote one down', async () => {
    const host = await import('@/web/woke/shared/host')
    let files = [{ id: 'a', at: 1 }]
    const ask = vi.spyOn(host, 'hostRequest').mockImplementation(async () => files as never)
    const told: Array<(e: { topic: string, data: unknown }) => void> = []
    vi.spyOn(Host, 'onEvent').mockImplementation(((name: string, cb: never) => {
      if (name === 'MAIN->CLIENT::woke-event') told.push(cb)
      return new AbortController()
    }) as never)
    g.wokeNative = ['woke-trade']
    const { useTradeLog } = await import('@/web/woke/trade/log-store')
    const log = useTradeLog()
    // Nobody has looked yet.
    for (const cb of told) cb({ topic: 'trades-changed', data: null })
    expect(ask).not.toHaveBeenCalled()
    await log.load()
    files = [{ id: 'a', at: 1 }, { id: 'b', at: 2 }]
    for (const cb of told) cb({ topic: 'trades-changed', data: null })
    await vi.waitFor(() => { expect(log.trades.value.map(t => t.id)).toEqual(['b', 'a']) })
  })
})

describe('the game log in PoE 1', () => {
  it("is said to be missing where the native app follows it, and no more once it's found", async () => {
    updateConfig({ ...defaultConfig(), widgets: [{ wmId: 3, wmType: 'woke-campaign', wmWants: 'show', wmFlags: [] } as unknown as Widget] })
    const host = await import('@/web/woke/shared/host')
    let log: string | null = null
    vi.spyOn(host, 'hostRequest').mockImplementation(async () => ({ log, config: null }) as never)
    vi.useFakeTimers()
    const { watchCampaignLog } = await import('@/web/woke/campaign/log-health')
    watchCampaignLog()
    await vi.advanceTimersByTimeAsync(31_000)
    expect(healthProblems.get('client-log')).toContain('campaign tracker')
    log = 'C:/PoE/logs/Client.txt'
    await vi.advanceTimersByTimeAsync(60_000)
    expect(healthProblems.has('client-log')).toBe(false)
  })
})
