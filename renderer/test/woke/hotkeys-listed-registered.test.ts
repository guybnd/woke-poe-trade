// The Hotkeys page lists as "in use" only keys the app registers in this game.
import { expect, it, vi } from 'vitest'
import { activeGame } from '@/web/woke/game'

let poe2 = false
vi.mock('@/assets/data', async (orig) => ({ ...await orig<object>(), isPoe2Data: () => poe2 }))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [] }), saveConfig: () => {}, pushHostConfig: () => {} }))
const { wokeShortcutsFor, wokeGlobalShortcuts } = await import('@/web/woke/shortcuts')
const { fieldKey, hotkeyFields, hotkeyUses } = await import('@/web/woke/settings/hotkey-fields')
const { normalizeKey } = await import('@/web/woke/ui/hotkey-context')

const w = (wmId: number, wmType: string, o: object) => ({ wmId, wmType, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [], ...o })
function setup (game: 'poe1' | 'poe2') {
  poe2 = game === 'poe2'
  activeGame.value = game
  return {
    overlayKey: 'Shift + Space',
    commands: [],
    woke: { setupDone: true, off: [] },
    // The keys a freshly placed Map mods and PoB builds get.
    widgets: [
      w(1, 'woke-map-mods', { hotkey: 'Alt + M', regexHotkey: null, scanHotkey: 'Alt + S', scanRollHotkey: 'Alt + R' }),
      w(2, 'woke-pob-builds', {}),
      w(3, 'woke-drop-counter', { hotkey: 'Alt + S' })
    ]
  } as never as Parameters<typeof hotkeyFields>[0]
}
const registered = (c: ReturnType<typeof setup>) =>
  [...wokeGlobalShortcuts(c as never), ...c.widgets.flatMap(x => wokeShortcutsFor(x, c as never))].map(a => a.shortcut).sort()
const listed = (c: ReturnType<typeof setup>) =>
  hotkeyFields(c).filter(f => !f.off && f.id !== 'overlay' && fieldKey(f)).map(f => fieldKey(f)!).sort()

it.each(['poe1', 'poe2'] as const)('%s: every listed key is registered', (game) => {
  const c = setup(game)
  expect(listed(c)).toEqual(registered(c))
})
it('poe2: Drop counter on Alt + S clashes with nothing', () => {
  expect(hotkeyUses(hotkeyFields(setup('poe2'))).get(normalizeKey('Alt + S'))).toHaveLength(1)
})
