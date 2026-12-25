// Which of the overlay's windows show, over the game and with the overlay open.
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { reactive } from 'vue'
import { allowedPoints, anchoredStyle } from '@/web/overlay/anchor'
import type { Widget } from '@/web/overlay/widgets'
import { createWindowManager } from '@/web/overlay/window-manager'

const state = vi.hoisted(() => ({ config: { widgets: [] as unknown[] }, restored: [] as number[] }))
vi.hoisted(() => {
  const g = globalThis as Record<string, unknown>
  g.window ??= { innerWidth: 1920, innerHeight: 1080, addEventListener () {} }
})
vi.mock('@/web/Config', () => ({ AppConfig: () => state.config }))
vi.mock('@/web/background/IPC', () => ({ Host: { isElectron: true } }))
vi.mock('@/web/woke/ui/window-anchor', () => ({ requestRestore: (id: number) => { state.restored.push(id) } }))

const widget = (wmId: number, wmType: string, wmZorder: Widget['wmZorder'], wmWants: Widget['wmWants'], ...wmFlags: string[]): Widget =>
  ({ wmId, wmType, wmTitle: '', wmZorder, wmWants, wmFlags })

function start () {
  state.restored = []
  state.config = reactive({
    widgets: [
      widget(1, 'menu', 1, 'show', 'invisible-on-blur'),
      widget(2, 'timer', 5, 'show', 'ignore-ui-visibility'),
      widget(3, 'price-check', 3, 'hide', 'hide-on-blur'),
      widget(4, 'settings', 'exclusive', 'hide', 'invisible-on-blur')
    ]
  })
  const manager = createWindowManager()
  const shown = () => manager.wm.widgets.value.filter(w => manager.isVisible(w.wmId)).map(w => w.wmType)
  return { ...manager, shown }
}

describe('the overlay windows', () => {
  let o: ReturnType<typeof start>
  beforeEach(() => { o = start() })

  it('leave with the overlay, or stay over the game, by their flags', () => {
    expect(o.shown()).toEqual(['timer'])
    o.setActive(true)
    o.wm.show(3)
    expect(o.shown()).toEqual(['menu', 'timer', 'price-check'])
    o.setActive(false)
    expect(o.shown()).toEqual(['timer'])
    o.setActive(true)
    expect(o.shown()).toEqual(['menu', 'timer'])
  })

  it("follow the game's own hide-UI key", () => {
    o.setActive(true)
    o.setUiHidden(true)
    expect(o.shown()).toEqual(['timer'])
    o.setActive(false)
    expect(o.shown()).toEqual([])
  })

  it('make way for one the native app draws only if the app says it is alone', () => {
    vi.stubGlobal('wokeNative', ['card', 'tool'])
    vi.stubGlobal('wokeAlone', ['card'])
    vi.stubGlobal('wokeTell', () => {})
    try {
      state.config.widgets.push(widget(5, 'card', 'exclusive', 'hide'), widget(6, 'tool', 'exclusive', 'show'))
      o.setActive(true)
      expect(o.shown()).toEqual(['menu', 'timer', 'tool'])
      o.wm.show(5)
      expect(o.shown()).toEqual(['card'])
      o.wm.show(3)
      expect(o.shown()).toEqual(['menu', 'timer', 'price-check', 'tool'])
      expect(o.wm.widgets.value.find(w => w.wmId === 5)!.wmWants).toBe('hide')
      // Those it shuts itself when the overlay goes.
      state.config.widgets.push(widget(7, 'tool', 5, 'show', 'hide-on-blur'))
      o.setActive(false)
      expect(o.wm.widgets.value.filter(w => [3, 7].includes(w.wmId)).map(w => w.wmWants)).toEqual(['hide', 'show'])
    } finally { vi.unstubAllGlobals() }
  })

  it('make way for Settings, which closes when another opens', () => {
    o.setActive(true)
    o.wm.show(4)
    expect(o.shown()).toEqual(['settings'])
    expect(o.front.value.wmType).toBe('settings')
    // Over the game it hides itself, not the rest.
    o.setActive(false)
    expect(o.shown()).toEqual(['timer'])
    o.setActive(true)
    o.wm.show(3)
    expect(o.shown()).toEqual(['menu', 'timer', 'price-check'])
    expect(o.wm.widgets.value.find(w => w.wmId === 4)!.wmWants).toBe('hide')
    expect(o.front.value.wmType).toBe('price-check')
    expect(state.restored).toEqual([4, 3])
  })

  it('come to the front, are added and are removed', () => {
    o.wm.bringToTop(1)
    expect(o.wm.widgets.value[0].wmZorder).toBe(6)
    o.wm.bringToTop(1)
    expect(o.wm.widgets.value[0].wmZorder).toBe(6)
    o.wm.create('image-strip')
    expect(o.wm.widgets.value.at(-1)).toEqual({ wmId: 5, wmType: 'image-strip', wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['uninitialized'] })
    o.wm.remove(5)
    expect(o.wm.widgets.value).toHaveLength(4)
    o.wm.setFlag(1, 'x', true)
    o.wm.setFlag(1, 'x', true)
    expect(o.wm.widgets.value[0].wmFlags).toEqual(['invisible-on-blur', 'x'])
    o.wm.setFlag(1, 'x', false)
    expect(o.wm.widgets.value[0].wmFlags).toEqual(['invisible-on-blur'])
  })
})

describe('where a widget is held', () => {
  const at = (pos: string) => anchoredStyle({ pos, x: 30, y: 80 }, { x: 0, y: 0 }, { w: 240, h: 240 })

  it('grows away from its held point, as far as the screen goes', () => {
    expect(at('tl')).toEqual({ left: '30%', top: '80%', maxWidth: 'max(70%, 240px)', maxHeight: 'max(20%, 240px)', transform: undefined })
    expect(at('br')).toMatchObject({ maxWidth: 'max(30%, 240px)', maxHeight: 'max(80%, 240px)', transform: 'translate(-100%, -100%)' })
    expect(at('tc')).toMatchObject({ maxWidth: 'max(60%, 240px)', maxHeight: 'max(20%, 240px)', transform: 'translate(-50%, 0%)' })
    expect(at('cl')).toMatchObject({ maxWidth: 'max(70%, 240px)', maxHeight: 'max(40%, 240px)', transform: 'translate(0%, -50%)' })
    expect(anchoredStyle({ pos: 'tl', x: 30, y: 80 }, { x: -12, y: 0 }, { w: 1, h: 1 }).left).toBe('calc(30% + -12px)')
  })

  it('offers the points its window allows', () => {
    expect(allowedPoints('corners')).toEqual(['tl', 'tr', 'bl', 'br'])
    expect(allowedPoints('none')).toEqual([])
    expect(allowedPoints(undefined)).toHaveLength(9)
    expect(allowedPoints(['tl'])).toEqual(['tl'])
  })
})
