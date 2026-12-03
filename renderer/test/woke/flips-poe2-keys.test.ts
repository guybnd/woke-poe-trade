// Flips in PoE 2 has only its Sell for tab: the stash outline key (it reads
// PoE 1's stash tabs) isn't registered there, and Settings doesn't list it,
// so it can't take a key and do nothing. PoE 1 keeps both.
import { describe, expect, it, vi } from 'vitest'
import type { Config } from '@/web/Config'

const game = vi.hoisted(() => ({ poe2: false }))
vi.mock('@/assets/data', async (orig) => ({ ...await orig<object>(), isPoe2Data: () => game.poe2 }))
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [] }), saveConfig: () => {}, pushHostConfig: () => {} }))

const { wokeShortcutsFor } = await import('@/web/woke/shortcuts')
const { hotkeyFields } = await import('@/web/woke/settings/hotkey-fields')
const { activeGame } = await import('@/web/woke/game')

const flips = { wmId: 7, wmType: 'woke-scarab-flip', wmTitle: 'Flips', wmWants: 'hide', wmZorder: null, wmFlags: [], stashHotkey: 'Alt + J' }
const config = { overlayKey: 'Shift + Space', commands: [], woke: { setupDone: true, off: [] }, widgets: [flips] } as unknown as Config

function play (g: 'poe1' | 'poe2') {
  game.poe2 = g === 'poe2'
  activeGame.value = g
}

describe('Flips stash key per game', () => {
  it('PoE 1 registers the outline key and lists it in Settings', () => {
    play('poe1')
    expect(wokeShortcutsFor(flips as never, config).map(a => a.shortcut)).toEqual(['Alt + J'])
    expect(hotkeyFields(config).filter(f => f.label.startsWith('Flips'))).toHaveLength(1)
  })

  it('PoE 2 registers nothing and lists nothing', () => {
    play('poe2')
    expect(wokeShortcutsFor(flips as never, config)).toEqual([])
    expect(hotkeyFields(config).filter(f => f.label.startsWith('Flips'))).toHaveLength(0)
    play('poe1')
  })
})
