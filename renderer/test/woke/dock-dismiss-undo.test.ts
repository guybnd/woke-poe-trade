// A dismissal's Undo puts back only the icons it dismissed: undoing an older
// one leaves a later dismissal alone. dock-menu.spec.ts undoes the latest note
// only: a note's five seconds can run out there on a busy CI machine.
import { describe, expect, it, vi } from 'vitest'

const config = { woke: {} as Record<string, any> } // eslint-disable-line @typescript-eslint/no-explicit-any
vi.mock('@/web/Config', () => ({ AppConfig: () => config, saveConfig: () => {} }))
vi.mock('@/web/background/IPC', () => ({ Host: { onEvent: () => {}, sendEvent: () => {} } }))
vi.mock('@/web/woke/modules', () => ({ ensureWokeConfig: (c: unknown) => c, isWidgetTypeOn: () => true }))
vi.mock('@/web/woke/pins/pins', () => ({ isPinned: () => false }))
vi.mock('@/web/woke/ui/game-icons', () => ({ moduleIcon: () => '' }))
vi.mock('@/web/woke/shared/zone', () => ({ zone: { areaId: 'HideoutLuxurious', seed: '1', kind: 'hideout' } }))

/* eslint-disable import-x/first */
import { dismissIcons, ensureDockConfig } from '@/web/woke/dock/dock'

describe('dismissal undo', () => {
  it('undoing the older dismissal keeps the later one', () => {
    const now = Date.UTC(2026, 10, 30, 10)
    const trade = dismissIcons(['trade'], '30min', now)
    dismissIcons(['regex-library'], '30min', now)
    trade.restore()
    const d = ensureDockConfig()
    expect(d.dismissed?.trade).toBeUndefined()
    expect(d.dismissed?.['regex-library']).toBe(now + 30 * 60_000)
  })

  it('undoing a dismissal for good puts back only its own icon', () => {
    dismissIcons(['campaign'], 'always')
    const atlas = dismissIcons(['atlas'], 'always')
    atlas.restore()
    expect(ensureDockConfig().hidden).toEqual(['campaign'])
  })
})
