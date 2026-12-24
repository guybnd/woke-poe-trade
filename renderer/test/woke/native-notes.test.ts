// In the native app the dock's icons are drawn by the app: a note about one
// says which, so the app can show it there.
import { afterEach, describe, expect, it, vi } from 'vitest'

const BOX = { left: 0, top: 0, width: 0, height: 0 }
describe('a note about a dock icon, in the native app', () => {
  afterEach(() => { vi.unstubAllGlobals(); vi.resetModules() })
  it('names its icon', async () => {
    vi.stubGlobal('window', { chrome: { webview: {} }, addEventListener: () => {}, innerWidth: 1920, innerHeight: 1080 })
    vi.stubGlobal('document', { documentElement: { style: { setProperty: () => {} }, dataset: {}, classList: { toggle: () => {}, add: () => {}, remove: () => {} } }, addEventListener: () => {}, createElement: () => { const el = { dataset: {}, getBoundingClientRect: () => BOX, closest: () => el }; return el }, querySelector: () => null })
    const { dockIconEl } = await import('@/web/woke/dock/dock')
    const { toast, toasts } = await import('@/web/woke/ui/layer')
    toast('Cleared 2 offers', { anchor: dockIconEl('trade'), dock: true, undo: () => {} })
    expect(toasts.value.at(-1)).toMatchObject({ icon: 'trade', beside: undefined })
    toast('Copied', { anchor: { getBoundingClientRect: () => BOX, closest: () => ({ dataset: { nativeCard: 'scarab-flip' } }) } as never, ms: 1800 })
    expect(toasts.value.at(-1)!.icon).toBe('scarab-flip')
    toast('Saved')
    expect(toasts.value.at(-1)!.icon).toBeUndefined()
  })
})
