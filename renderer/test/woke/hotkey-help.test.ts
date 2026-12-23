// Settings › Hotkeys: a "?" for every key, and the order of the sections.
import { describe, expect, it, vi } from 'vitest'
import { hotkeyFields, liftGroups } from '@/web/woke/settings/hotkey-fields'
import type { HotkeyField } from '@/web/woke/settings/hotkey-fields'
import { TOOL_KEY_HELP, hotkeyHelp } from '@/web/woke/settings/hotkey-help'
import { helpProblems } from '@/web/woke/ui/help-format'
import { activeGame } from '@/web/woke/game'
import type { Config } from '@/web/Config'

vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [] }), saveConfig: () => {}, pushHostConfig: () => {} }))

const TYPES = [...new Set(Object.keys(TOOL_KEY_HELP).map(k => k.split('.')[0]))]
function config (): Config {
  const widgets = ['price-check', 'item-check', 'delve-grid', 'timer', ...TYPES].map((wmType, i) => ({ wmId: i + 1, wmType, wmTitle: '', wmFlags: [] }))
  widgets.push({ wmId: 90, wmType: 'woke-regex-library', wmTitle: '', wmFlags: [], entries: [{ id: 1, name: 'a', text: 'a', hotkey: null }] } as never)
  widgets.push({ wmId: 91, wmType: 'woke-trade-searches', wmTitle: '', wmFlags: [], entries: [{ id: 1, name: 'a', hotkeyOverlay: null, hotkeyExternal: null }] } as never)
  return { overlayKey: 'Shift + Space', commands: [{ text: '/hideout', hotkey: 'F5', send: true }], woke: { setupDone: true, off: [] }, widgets } as unknown as Config
}

describe.each(['poe1', 'poe2'] as const)('hotkey help in %s', (game) => {
  it('every key says what it does, in the help format', () => {
    activeGame.value = game
    const c = config()
    const fields = hotkeyFields(c)
    expect(fields.length).toBeGreaterThan(30)
    expect(fields.filter(f => !hotkeyHelp(f, c)).map(f => f.label)).toEqual([])
    for (const f of fields) expect(helpProblems(hotkeyHelp(f, c)!), f.label).toEqual([])
  })
})

describe('section order', () => {
  const g = (name: string, off = false) => ({ name, fields: [{ off } as HotkeyField] })
  const names = (l: Array<{ name: string }>) => l.map(x => x.name)
  it('the four sections come right after the price check', () => {
    expect(names(liftGroups([g('Clashes'), g('Overlay'), g('Price check'), g('Item info'), g('Expedition Solver'), g('Loot filter editor'), g('Toolkit'), g('Craft')])))
      .toEqual(['Clashes', 'Overlay', 'Price check', 'Toolkit', 'Craft', 'Loot filter editor', 'Expedition Solver', 'Item info'])
  })
  it('one that is off (Expedition Solver in PoE 1) stays below', () => {
    expect(names(liftGroups([g('Price check'), g('Item info'), g('Expedition Solver', true), g('Craft')])))
      .toEqual(['Price check', 'Craft', 'Item info', 'Expedition Solver'])
  })
  it('uses the names the page gives the sections', () => {
    activeGame.value = 'poe2'
    const groups = new Set(hotkeyFields(config()).map(f => f.group))
    for (const n of ['Overlay', 'Price check', 'Toolkit', 'Craft', 'Loot filter editor', 'Expedition Solver']) expect(groups).toContain(n)
  })
})
