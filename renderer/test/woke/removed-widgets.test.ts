// Settings saved by a version that still had the Drop counter, the Stopwatch,
// the Image strip and the Delve grid: they load in both games, and the removed
// tools' keys are free again.
import { describe, expect, it, vi } from 'vitest'
import type { Config } from '@/web/Config'
import type { WidgetSpec } from '@/web/overlay/interfaces'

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

type AnyWidget = Record<string, unknown> & { wmId: number, wmType: string }
type Saved = Omit<Config, 'widgets'> & { widgets: AnyWidget[] }

// The windows the config code asks for by name (their .vue files pull in the
// whole price check).
const APT = ['menu', 'settings', 'item-search', 'price-check', 'item-check'].map(type => ({
  type, instances: 'single', initInstance: () => ({ wmId: 0, wmType: type, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [] })
})) as unknown as WidgetSpec[]

async function start (game: 'poe1' | 'poe2') {
  vi.resetModules()
  const C = await import('@/web/Config')
  const { registry } = await import('@/web/overlay/widget-registry')
  const specs = Object.values(await import('@/web/woke/widget-specs')) as WidgetSpec[]
  // The mock outlives resetModules: the other game's are still in it.
  registry.widgets.length = 0
  registry.widgets.push(...[...APT, ...specs].map(widget => ({ widget })) as never[])
  const G = await import('@/web/woke/game')
  const D = await import('@/assets/data')
  G.activeGame.value = game
  G.hideForGame(game)
  D.useGameData(game)
  const saved = () => C.upgradedConfig(JSON.stringify(C.defaultConfig())) as unknown as Saved
  const add = (c: Saved, wmType: string, rest: object) => {
    const wmId = Math.max(...c.widgets.map(w => w.wmId)) + 1
    c.widgets.push({ wmId, wmType, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [], ...rest })
    return wmId
  }
  const load = (c: Saved) => C.upgradedConfig(JSON.stringify(c)) as unknown as Saved
  const shortcuts = (c: Saved) => {
    C.updateConfig(c as unknown as Config)
    return C.getConfigForHost().shortcuts.map(s => s.shortcut)
  }
  const listed = async (c: Saved) => {
    const { hotkeyFields } = await import('@/web/woke/settings/hotkey-fields')
    return hotkeyFields(c as unknown as Config).map(f => f.label)
  }
  return { saved, add, load, shortcuts, listed }
}

describe.each(['poe1', 'poe2'] as const)('settings of an older version in %s', game => {
  it('frees the Drop counter\'s key and keeps its counts', async () => {
    const g = await start(game)
    const c = g.saved()
    g.add(c, 'woke-drop-counter', { hotkey: 'Ctrl + Alt + K', session: { counts: { 'Divine Orb': 3 } } })
    const loaded = g.load(c)
    expect(JSON.stringify(loaded)).not.toContain('Ctrl + Alt + K')
    expect(g.shortcuts(loaded)).not.toContain('Ctrl + Alt + K')
    expect(loaded.widgets.find(w => w.wmType === 'woke-drop-counter')!.session).toEqual({ counts: { 'Divine Orb': 3 } })
  })
  it('drops every Stopwatch and Image strip, the Delve grid\'s key, and their rail marks', async () => {
    const g = await start(game)
    const c = g.saved()
    const strip = g.add(c, 'image-strip', { wmTitle: 'Cheat sheets', wmWants: 'show', images: [{ id: 1, url: 'syndicate.jpg' }, { id: 2, url: 'mine.png' }] })
    const kept = g.add(c, 'woke-lab', {})
    const delve = g.add(c, 'delve-grid', { toggleKey: 'Ctrl + Alt + J', wmFlags: ['hide-on-focus', 'menu::skip'] })
    const timers = [1, 2].map(n => g.add(c, 'timer', { toggleKey: `Ctrl + Alt + ${n}`, resetKey: `Shift + Alt + ${n}` }))
    const rail = { pinned: [strip, kept, delve, ...timers], labels: { [strip]: 'Sheets', [kept]: 'My lab', [timers[1]]: 'Boss' } }
    Object.assign(c.widgets.find(w => w.wmType === 'menu')!, rail)

    const loaded = g.load(c)
    expect(loaded.widgets.filter(w => ['timer', 'image-strip'].includes(w.wmType))).toEqual([])
    // Older versions need this entry to register any hotkey.
    expect(loaded.widgets.filter(w => w.wmType === 'delve-grid')).toMatchObject([{ toggleKey: null }])
    expect(loaded.widgets.filter(w => w.wmType === 'woke-lab')).toHaveLength(1)
    expect(loaded.widgets.find(w => w.wmType === 'menu')).toMatchObject({ pinned: [kept] })
    expect(loaded.widgets.find(w => w.wmType === 'menu')!.labels).toEqual({ [kept]: 'My lab' })
    expect(JSON.stringify(loaded)).not.toMatch(/Ctrl \+ Alt \+ [J12]|Shift \+ Alt \+ [12]/)
    expect(g.shortcuts(loaded).filter(k => /Ctrl \+ Alt \+ [J12]|Shift \+ Alt \+ [12]/.test(k))).toEqual([])
    expect((await g.listed(loaded)).filter(l => /Delve|Stopwatch/.test(l))).toEqual([])
    // Loading it again changes nothing.
    expect(g.load(loaded)).toEqual(loaded)
  })
})
