// Every key a tool registers and every key Settings lists, in PoE 1 and PoE 2,
// from the real config code (getConfigForHost). The pins hold what each game
// registers and lists; the gate fails when Settings lists a key the game
// doesn't have, or misses one it does.
import { beforeAll, describe, expect, it, vi } from 'vitest'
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

type Game = 'poe1' | 'poe2'
type AnyWidget = Record<string, unknown> & { wmId: number, wmType: string }

// The upstream windows' key props, as their components' specs fill them in
// (their .vue files pull in the whole price check).
const base = (wmType: string) => ({ wmId: 0, wmType, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [] })
const APT: WidgetSpec[] = [
  { type: 'price-check', instances: 'single', initInstance: () => ({ ...base('price-check'), hotkey: 'D', hotkeyHold: 'Ctrl', hotkeyLocked: 'Ctrl + Alt + D' }) },
  { type: 'item-check', instances: 'single', initInstance: () => ({ ...base('item-check'), hotkey: null, wikiKey: null, poedbKey: null, craftOfExileKey: null, stashSearchKey: null, bookmarksKey: null }) },
  { type: 'delve-grid', instances: 'single', initInstance: () => ({ ...base('delve-grid'), toggleKey: null }) },
  { type: 'timer', instances: 'multi' }
] as unknown as WidgetSpec[]

// A fresh copy of the app's modules, started in one game as game.ts loadGame does.
async function start (game: Game) {
  vi.resetModules()
  const C = await import('@/web/Config')
  const { registry } = await import('@/web/overlay/widget-registry')
  const specs = Object.values(await import('@/web/woke/widget-specs')) as WidgetSpec[]
  registry.widgets.push(...[...APT, ...specs].map(widget => ({ widget })) as never[])
  const G = await import('@/web/woke/game')
  const D = await import('@/assets/data')
  const M = await import('@/web/woke/modules')
  G.activeGame.value = game
  G.hideForGame(game)
  D.useGameData(game)
  const { hotkeyFields, fieldKey } = await import('@/web/woke/settings/hotkey-fields')

  // A new install's settings, as its second start loads them.
  const defaults = () => C.upgradedConfig(JSON.stringify(C.defaultConfig()))!
  // Every tool switched on and placed, with the keys it starts with.
  const allOn = async (): Promise<Config> => {
    await netWorthOn()
    const c = defaults()
    c.woke!.off = []
    C.updateConfig(c)
    const inits: Record<string, (w: never) => void> = {
      'woke-map-mods': (await import('@/web/woke/map-mods/widget')).initMapModsWidget,
      'woke-loot-filter': (await import('@/web/woke/loot-filter/widget')).initLootFilterWidget,
      'woke-essence-scan': (await import('@/web/woke/essence-scan/widget')).initEssenceScanWidget,
      'woke-runeshape-scan': (await import('@/web/woke/runeshape/widget')).initRuneshapeScanWidget,
      'woke-drop-counter': (await import('@/web/woke/drop-counter/drop-counter')).initDropCounter
    }
    for (const type of ['timer', ...specs.map(s => s.type), 'woke-net-worth']) {
      if (c.widgets.some(w => w.wmType === type)) continue
      const w = { ...base(type), wmId: Math.max(...c.widgets.map(w => w.wmId)) + 1 }
      inits[type]?.(w as never)
      c.widgets.push(w as never)
    }
    return c
  }
  // As net-worth/enable.ts does while the stash reader is on.
  const netWorthOn = async () => {
    const S = await import('@/web/woke/shortcuts')
    const N = await import('@/web/woke/net-worth/widget')
    M.addModule({ id: 'net-worth', name: 'Net worth', description: '', group: 'economy', widgetTypes: ['woke-net-worth'], icon: { fa: '' }, needs: [], optIn: true, games: ['poe1', 'poe2'] })
    S.addWidgetShortcuts('woke-net-worth', game === 'poe2' ? N.netWorthShortcutsPoe2 : N.netWorthShortcuts)
  }
  const registered = (c: Config) => {
    C.updateConfig(c)
    return C.getConfigForHost().shortcuts
  }
  const reload = (c: Config) => C.upgradedConfig(JSON.stringify(c))!
  return { defaults, allOn, registered, reload, fields: hotkeyFields, fieldKey }
}

// Every tool key set, to its own name ("woke-lab.hotkeyOverlay").
const KEY_PROPS: Record<string, string[]> = {
  'woke-search': ['hotkey'],
  'woke-lab': ['hotkeyOverlay', 'hotkeyExternal'],
  'woke-challenges': ['hotkey'],
  'woke-map-mods': ['hotkey', 'regexHotkey', 'scanHotkey', 'scanRollHotkey'],
  'woke-session-story': ['chipKey'],
  'woke-drop-counter': ['hotkey'],
  'woke-craft': ['hotkey'],
  'woke-runeshape-scan': ['hotkey', 'scanHotkey', 'carryHotkey', 'resetHotkey'],
  'woke-essence-scan': ['hotkey', 'onceHotkey'],
  'woke-loot-filter': ['sampleHotkey', 'editorHotkey', 'reloadHotkey', 'stricterHotkey', 'looserHotkey'],
  'woke-campaign': ['hotkeyCard', 'hotkeyNext', 'hotkeyPrev'],
  'woke-run-timer': ['hotkeyPause', 'hotkeySplits'],
  'woke-trade': ['stepHotkey', 'busyHotkey', 'skipHotkey'],
  'woke-net-worth': ['hotkey', 'listedHotkey'],
  'woke-pob-builds': ['treeHotkey']
}
function everyKey (): Config {
  const widgets: AnyWidget[] = [...APT.slice(0, 3).map(s => s.initInstance!() as unknown as AnyWidget), ...Object.keys(KEY_PROPS).map(base)]
  widgets.forEach((w, i) => {
    w.wmId = i + 1
    for (const p of KEY_PROPS[w.wmType] ?? []) w[p] = `${w.wmType}.${p}`
    // What a key needs before it does anything.
    if (w.wmType === 'woke-map-mods') Object.assign(w, { regexText: 'reflect', poe2: { kind: 'waystone', regexText: { waystone: 'reflect' } } })
    if (w.wmType === 'woke-loot-filter') Object.assign(w, { reloadViaChat: true, ownBase: true })
  })
  return { overlayKey: 'Shift + Space', commands: [], woke: { setupDone: true, off: [] }, widgets } as unknown as Config
}

// The upstream features' keys set too, with one feature's hotkeys switched off.
function aptOff (id: string): Config {
  const c = everyKey()
  c.woke!.off = [id]
  Object.assign(c.widgets[0], { wokePinKey: 'pin' })
  Object.assign(c.widgets[1], { hotkey: 'info', wikiKey: 'wiki', poedbKey: 'poedb', craftOfExileKey: 'coe', stashSearchKey: 'similar', bookmarksKey: 'bookmarks' })
  return c
}

type Started = Awaited<ReturnType<typeof start>>
const isTool = (key: string) => key.startsWith('woke-')
const registeredLines = (g: Started, c: Config) => g.registered(c).filter(s => isTool(s.shortcut)).map(({ shortcut, keepModKeys, action }) => {
  const a = action as { type: string, target?: string, text?: string, focusOverlay?: boolean }
  return [shortcut, a.type, a.target ?? a.text, keepModKeys && 'keep', a.focusOverlay && 'focus'].filter(Boolean).join(' | ')
})
const listedLines = (g: Started, c: Config) => g.fields(c).filter(f => isTool(g.fieldKey(f) ?? ''))
  .map(f => [f.id, g.fieldKey(f), f.label, f.group, f.page, f.off && 'off', f.scan && 'scan'].filter(Boolean).join(' | '))

for (const game of ['poe1', 'poe2'] as const) {
  describe(`tool hotkeys in ${game}`, () => {
    let g: Started
    beforeAll(async () => {
      g = await start(game)
      await g.allOn()
    }, 60_000)

    it('registers these, in this order', () => {
      expect(registeredLines(g, everyKey())).toMatchSnapshot()
    })

    it('lists these in Settings, in this order', () => {
      // Map scan's keys in PoE 2 are the gate's: they were listed there by mistake.
      const lines = listedLines(g, everyKey()).filter(l => game === 'poe1' || !l.includes('woke-map-mods.scan'))
      expect(lines).toMatchSnapshot()
    })

    it('a key whose switch is off, or with nothing to do, is not registered', () => {
      const c = everyKey()
      const set = (type: string, props: object) => Object.assign(c.widgets.find(w => w.wmType === type)!, props)
      set('woke-map-mods', { regexText: '', poe2: undefined })
      set('woke-loot-filter', { reloadViaChat: false, ownBase: false })
      set('woke-session-story', { chipPlace: 'off' })
      const gone = ['woke-map-mods.regexHotkey', 'woke-session-story.chipKey', 'woke-loot-filter.reloadHotkey',
        // PoE 2's filter always has its levels.
        ...(game === 'poe1' ? ['woke-loot-filter.stricterHotkey', 'woke-loot-filter.looserHotkey'] : [])]
      const before = g.registered(everyKey()).map(s => s.shortcut)
      expect(g.registered(c).map(s => s.shortcut)).toEqual(before.filter(k => !gone.includes(k)))
      // Settings marks only the map chip's key as free.
      const off = (c: Config) => g.fields(c).filter(f => f.off).map(f => g.fieldKey(f))
      expect(off(c).filter(k => !off(everyKey()).includes(k))).toEqual(['woke-session-story.chipKey'])
    })

    it('a key left unset registers nothing, but for the one with a default', () => {
      const c = everyKey()
      for (const w of c.widgets as unknown as AnyWidget[]) for (const p of KEY_PROPS[w.wmType] ?? []) w[p] = undefined
      const tools = g.registered(c).slice(g.registered({ ...c, widgets: c.widgets.slice(0, 3), woke: { setupDone: true, off: ['map-mods'] } } as Config).length)
      expect(tools.map(s => s.shortcut)).toEqual(game === 'poe1' ? ['Alt + T'] : [])
    })

    it('the key that held items for a run is dropped from saved settings', async () => {
      const c = await g.allOn()
      Object.assign(c.widgets.find(w => w.wmType === 'woke-net-worth')!, { hotkey: 'Ctrl + Alt + N', runHotkey: 'Ctrl + Alt + J' })
      const loaded = g.reload(c)
      expect(JSON.stringify(loaded)).not.toContain('Ctrl + Alt + J')
      expect(g.registered(loaded).map(s => s.shortcut)).toContain('Ctrl + Alt + N')
      expect(g.registered(loaded).map(s => s.shortcut)).not.toContain('Alt + H')
    })

    it('the price check that stays open keeps a plain Ctrl held for the copy, never Alt or Shift', () => {
      const kept = (key: string) => {
        const c = everyKey()
        const pc = c.widgets.find(w => w.wmType === 'price-check') as unknown as AnyWidget
        Object.assign(pc, { hotkey: null, hotkeyLocked: key })
        return g.registered(c).find(s => s.shortcut === key)!.keepModKeys
      }
      expect(kept('Ctrl + D')).toBe(true)
      for (const key of ['Ctrl + Alt + D', 'Ctrl + Shift + D', 'Shift + D', 'Alt + D', 'F5']) expect(kept(key), key).toBeUndefined()
    })

    it('only the first Map mods window has the map scan keys', () => {
      const c = everyKey()
      const second = { ...base('woke-map-mods'), wmId: 90, hotkey: 'second.hotkey', scanHotkey: 'second.scan', scanRollHotkey: 'second.roll' }
      c.widgets.push(second as never)
      const isSecond = (k: string | null) => !!k?.startsWith('second.')
      expect(g.registered(c).map(s => s.shortcut).filter(isSecond)).toEqual(['second.hotkey'])
      expect(g.fields(c).map(g.fieldKey).filter(isSecond)).toEqual(['second.hotkey'])
    })

    // Listed keys == registered keys, Settings' switched-off rows aside.
    const mismatches = (c: Config) => {
      const listed = new Set(g.fields(c).filter(f => !f.off && g.fieldKey(f)).map(f => g.fieldKey(f)!))
      const keys = new Set(g.registered(c).map(s => s.shortcut))
      return {
        listedOnly: [...listed].filter(k => !keys.has(k)),
        registeredOnly: [...keys].filter(k => !listed.has(k))
      }
    }
    // Last in each row: listed but not registered today, still open; a fix takes it off here.
    // PoE 1's strictness keys wait for your own filter (levelsOn).
    const strictness = ['Alt + BracketRight', 'Alt + BracketLeft']
    it.each([
      ['a new install', () => g.defaults(), game === 'poe1' ? strictness : []],
      ['every tool on', () => g.allOn(), game === 'poe1' ? strictness : []],
      ['every key set', () => everyKey(), []],
      ['price check hotkeys off', () => aptOff('apt-price-check'), []],
      ['item info hotkeys off', () => aptOff('apt-item-info'), []]
    ] as Array<[string, () => Config | Promise<Config>, string[]]>)('Settings lists exactly the keys the game has: %s', async (_name, config, open) => {
      expect(mismatches(await config())).toEqual({ listedOnly: open, registeredOnly: [] })
    })
  })
}

// map-mods/widget imports Config, which imports the shortcuts, which read the
// key table: whichever loads first, no tool may go missing from it.
it.each([
  ['map-mods/widget', () => import('@/web/woke/map-mods/widget')],
  ['shortcuts', () => import('@/web/woke/shortcuts')],
  ['Config', () => import('@/web/Config')]
] as Array<[string, () => Promise<unknown>]>)('has every tool\'s keys when %s loads first', async (_name, first) => {
  vi.resetModules()
  await first()
  const { wokeShortcutsFor } = await import('@/web/woke/shortcuts')
  const c = everyKey()
  const keys = c.widgets.flatMap(w => wokeShortcutsFor(w, c)).map(s => s.shortcut)
  // PoE 1. Net worth's join with the stash reader; the tree key is a global one.
  const expected = Object.entries(KEY_PROPS)
    .filter(([type]) => !['woke-net-worth', 'woke-pob-builds', 'woke-runeshape-scan'].includes(type))
    .flatMap(([type, props]) => props.map(p => `${type}.${p}`))
  expect(keys).toEqual(expected)
})

// The tab bar shows these beside the tool's name.
it('only keys that open the tool\'s own window count as its opening key', async () => {
  const { toolHotkeysFor } = await import('@/web/woke/hotkey-defs')
  const opens = Object.keys(KEY_PROPS).flatMap(type => (toolHotkeysFor(type)?.keys ?? []).filter(d => d.opensWindow).map(d => `${type}.${d.prop}`))
  expect(opens).toEqual(['woke-search.hotkey', 'woke-lab.hotkeyOverlay', 'woke-challenges.hotkey', 'woke-loot-filter.editorHotkey'])
})
