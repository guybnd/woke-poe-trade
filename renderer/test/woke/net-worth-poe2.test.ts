// Net worth in PoE 2 (WOKEPOET-805, pick C): with the stash reader on, the
// tool is offered in PoE 2 as your sales only, with just its own hotkey.
import { describe, it, expect, vi } from 'vitest'

vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ widgets: [], woke: { setupDone: true, off: [] } }),
  pushHostConfig: () => {},
  saveConfig: () => {}
}))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => null }))
vi.mock('@/web/overlay/widget-registry', () => ({ registry: { widgets: [] as unknown[] } }))
vi.mock('@/web/woke/settings/pages', () => {
  const pages = new Map<string, { description: string }>()
  return { PAGE_BY_ID: pages, addPage: (p: { id: string, description: string }) => { pages.set(p.id, p) }, removePage: (id: string) => { pages.delete(id) } }
})
vi.mock('@/web/woke/net-worth/WidgetNetWorth.vue', () => ({ default: { widget: { type: 'woke-net-worth', instances: 'multi' }, which: 'poe1' } }))
vi.mock('@/web/woke/net-worth/WidgetSalesPoe2.vue', () => ({ default: { widget: { type: 'woke-net-worth', instances: 'multi' }, which: 'poe2' } }))
vi.mock('@/web/woke/editors', () => ({ addEditor () {}, removeEditor () {} }))
vi.mock('@/web/woke/net-worth/net-worth-editor.vue', () => ({ default: {} }))
vi.mock('@/web/woke/ui/window-anchor', () => ({ popupAnchor: () => ({ pos: 'cc', x: 50, y: 50 }) }))
vi.mock('@/web/woke/shortcuts', () => {
  const byType = new Map<string, unknown>()
  return { byType, addWidgetShortcuts: (t: string, fn: unknown) => { byType.set(t, fn) }, removeWidgetShortcuts: (t: string) => { byType.delete(t) } }
})

const { activeGame, hideForGame } = await import('@/web/woke/game')
const { MODULES } = await import('@/web/woke/modules')
const { registry } = await import('@/web/overlay/widget-registry')
const { PAGE_BY_ID } = await import('@/web/woke/settings/pages') as unknown as { PAGE_BY_ID: Map<string, { description: string }> }
const { byType } = await import('@/web/woke/shortcuts') as unknown as { byType: Map<string, (w: unknown) => unknown[]> }
const { enableNetWorth, disableNetWorth } = await import('@/web/woke/net-worth/enable')
const { netWorthShortcuts, netWorthShortcutsPoe2 } = await import('@/web/woke/net-worth/widget')

describe('Net worth in PoE 2', () => {
  it('is offered as the sales-only window, with only its own hotkey', () => {
    activeGame.value = 'poe2'
    hideForGame('poe2')
    enableNetWorth(false)
    expect(MODULES.some(m => m.id === 'net-worth')).toBe(true)
    expect((registry.widgets as Array<{ which?: string }>).map(w => w.which)).toEqual(['poe2'])
    expect(PAGE_BY_ID.get('net-worth')?.description).toMatch(/sales/)
    expect(byType.get('woke-net-worth')).toBe(netWorthShortcutsPoe2)
    disableNetWorth()
    expect(registry.widgets).toEqual([])
  })

  it("PoE 2's hotkeys: show / hide only, no run hold or Listed key", () => {
    const w = { wmId: 3, wmType: 'woke-net-worth', hotkey: 'Ctrl + N', listedHotkey: 'Ctrl + L' }
    expect(netWorthShortcutsPoe2(w as never)).toEqual([{ shortcut: 'Ctrl + N', keepModKeys: true, action: { type: 'trigger-event', target: 'woke-net-worth:3', focusOverlay: true } }])
    expect(netWorthShortcutsPoe2({ ...w, hotkey: null } as never)).toEqual([])
    // PoE 1 keeps all three.
    expect(netWorthShortcuts(w as never)).toHaveLength(3)
  })
})
