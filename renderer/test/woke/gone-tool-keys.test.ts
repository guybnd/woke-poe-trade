// Keys saved for tools that are gone don't count as taken any more.
import { describe, it, expect, vi } from 'vitest'

vi.hoisted(() => {
  const g = globalThis as Record<string, unknown>
  g.window ??= { innerHeight: 1080, innerWidth: 1920, location: { hash: '' }, addEventListener () {} }
  g.document ??= { createElement: () => ({}), addEventListener () {}, documentElement: { dataset: {}, style: { setProperty () {} } } }
})
vi.mock('@/web/background/IPC', () => ({
  MainProcess: { onEvent () {}, sendEvent () {} },
  Host: { isElectron: false, onEvent () {}, sendEvent () {}, getConfig: async () => null }
}))
vi.mock('@/web/overlay/widget-registry.js', () => ({ registry: { widgets: [] } }))

const { upgradedConfig, defaultConfig } = await import('@/web/Config')

type Saved = { configVersion: number, widgets: Array<Record<string, unknown>> }
const placed = (wmId: number, wmType: string, set: object) => ({ wmId, wmType, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [], ...set })

describe('keys of tools that are gone', () => {
  it('leave the settings on the next start; other keys stay', () => {
    const old: Saved = {
      configVersion: 18,
      widgets: [
        placed(1, 'price-check', { hotkey: 'D', hotkeyHold: 'Ctrl' }),
        placed(2, 'item-check', { hotkey: null, craftOfExileKey: null }),
        placed(3, 'woke-map-scan', { hotkey: 'Alt + S', rollHotkey: 'Alt + R' }),
        placed(4, 'woke-map-mods', { hotkey: 'Alt + M', scanHotkey: 'Alt + 1', scanRollHotkey: 'Alt + 2' })
      ]
    }
    const now = upgradedConfig(JSON.stringify(old)) as unknown as Saved
    const text = JSON.stringify(now)
    for (const key of ['Alt + S', 'Alt + R', 'Alt + 1', 'Alt + 2']) expect(text).not.toContain(`"${key}"`)
    expect(now.widgets.find(w => w.wmType === 'woke-map-mods')!.hotkey).toBe('Alt + M')
  })

  // 1.330.47 registers no hotkeys at all without it.
  it("the Delve grid's entry is always there, without its key, for going back to an older version", () => {
    const base = [placed(1, 'price-check', { hotkey: 'D', hotkeyHold: 'Ctrl' }), placed(2, 'item-check', { hotkey: null, craftOfExileKey: null })]
    for (const extra of [[], [placed(3, 'delve-grid', { toggleKey: 'Alt + G' })]]) {
      const now = upgradedConfig(JSON.stringify({ configVersion: 18, widgets: [...base, ...extra] })) as unknown as Saved
      expect(now.widgets.filter(w => w.wmType === 'delve-grid')).toMatchObject([{ toggleKey: null, wmWants: 'hide' }])
      expect(new Set(now.widgets.map(w => w.wmId)).size).toBe(now.widgets.length)
    }
    expect(defaultConfig().widgets.find(w => w.wmType === 'delve-grid')).toMatchObject({ toggleKey: null })
  })
})
