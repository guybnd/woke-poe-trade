/* eslint-disable @typescript-eslint/no-explicit-any -- the toolbar's own setup state */
// All tools finds a tool by every name the app gives it: the one shown, its switch
// and page in Settings, its group on the Hotkeys page and its icon in the dock.
import fs from 'fs'
import path from 'path'
import { computed, nextTick, ref } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { mountSetup, settle, stubPage } from '../helpers/mount-setup'

const en = JSON.parse(fs.readFileSync(path.join(__dirname, '../../public/data/en/app_i18n.json'), 'utf8'))
const words = (key: string): string => key.split('.').reduce((at: any, k) => at?.[k], en) ?? key
vi.mock('@/web/i18n', async (orig) => ({ ...(await orig() as object), useI18n: () => ({ t: words }) }))

const OTHER_GAME = { poe1: ['Expedition Solver'], poe2: ['Lab layouts', 'Challenge guide', 'Atlas strategy', 'Soul cores', 'Lab & lab gems'] }

describe.each(['poe1', 'poe2'] as const)('All tools in %s', (game) => {
  let m: { AppConfig: any, MODULES: any[], groupByModule: any, names: Map<string, Set<string>>, defaultConfig: any, updateConfig: any, setModuleOn: any, ensureWokeConfig: any, placed: () => any }
  let bar: any, opened: string[]

  // `config`: the settings it is opened on. Nothing is placed in a new player's.
  async function open (config: any) {
    m.updateConfig(m.ensureWokeConfig(config))
    opened = []
    const widgets = computed(() => m.AppConfig().widgets)
    const typeOf = (id: number) => widgets.value.find((w: any) => w.wmId === id)!.wmType
    const wm = {
      widgets,
      active: ref(true),
      size: ref({ width: 1920, height: 1080 }),
      show: (id: number) => { opened.push(typeOf(id)) },
      hide () {},
      setFlag (_: number, flag: string) { opened.push(flag) },
      create (wmType: string) { m.AppConfig().widgets.push({ wmId: 9000 + m.AppConfig().widgets.length, wmType, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [] }) }
    }
    const TabBar = (await import('@/web/woke/tab-bar/TabBar.vue')).default
    bar = mountSetup(TabBar, { config: widgets.value.find((w: any) => w.wmType === 'menu') }, { wm }).state
    await up()
  }
  async function up () {
    bar.railEl = { getBoundingClientRect: () => ({ left: 0, top: 100, right: 60, bottom: 500, width: 60, height: 400 }) }
    bar.openBesideRail('launcher')
    // The names of the Settings pages come with a file of their own.
    await import('@/web/woke/settings/pages')
    await settle()
  }
  const found = (q: string): any[] => { bar.query = q; return bar.launcherColumns.flat().flatMap((g: any) => g.items) }
  const types = (q: string) => found(q).map(e => e.wmType)

  beforeEach(async () => {
    vi.resetModules()
    stubPage()
    const g = await import('@/web/woke/game')
    g.activeGame.value = game
    g.hideForGame(game)
    ;(await import('@/assets/data')).useGameData(game)
    ;(await import('@/web/background/IPC')).Host.sendEvent = () => {}
    const C = await import('@/web/Config')
    const mods = await import('@/web/woke/modules')
    const { registry } = await import('@/web/overlay/widget-registry')
    const { DOCK_NAMES, DOCK_LIST_NAMES } = await import('@/web/woke/dock/dock')
    const { PAGES, nameOf, pageInGame } = await import('@/web/woke/settings/pages')
    const { hotkeyFields } = await import('@/web/woke/settings/hotkey-fields')
    const tools = await import('@/web/woke/tab-bar/tools')

    const specs = registry.widgets.map(w => w.widget).filter(s => s.instances === 'multi' && s.type !== 'stash-search' && !mods.isRetiredWidgetType(s.type) && !mods.isHiddenByGame(s.type))
    // Every tool as if it had been opened once.
    const placed = () => {
      const c = JSON.parse(JSON.stringify(C.defaultConfig()))
      for (const s of specs) {
        if (c.widgets.some((w: any) => w.wmType === s.type)) continue
        const bare = { wmId: Math.max(...c.widgets.map((w: any) => w.wmId)) + 1, wmType: s.type, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [] } as any
        c.widgets.push({ ...bare, ...((s.initInstance as any)?.(bare) ?? {}), wmId: bare.wmId })
      }
      return c
    }
    // Read from each place that names a tool.
    const own = new Set(mods.MODULES.flatMap(d => d.widgetTypes))
    const names = new Map<string, Set<string>>(registry.widgets.filter(w => own.has(w.widget.type)).map(w => [w.widget.type, new Set([words(w.widget.trNameKey!)])]))
    // Listed by hand while its code isn't loaded.
    names.set('woke-net-worth', new Set(['Net worth', DOCK_NAMES['net-worth']]))
    const add = (type: string, name: string | undefined) => { if (name) names.get(type)?.add(name) }
    for (const mod of mods.MODULES) for (const t of mod.widgetTypes) { add(t, mod.name); add(t, DOCK_NAMES[mod.id] ?? DOCK_LIST_NAMES[mod.id]) }
    for (const p of PAGES.filter(pageInGame)) for (const t of p.widgets ?? []) add(t, nameOf(p, game))
    const all = placed()
    for (const f of hotkeyFields(all)) add(all.widgets.find((w: any) => f.id.startsWith(`${w.wmId}-`))?.wmType, f.group)
    m = { AppConfig: C.AppConfig, MODULES: mods.MODULES, groupByModule: tools.groupByModule, names, defaultConfig: C.defaultConfig, updateConfig: C.updateConfig, setModuleOn: mods.setModuleOn, ensureWokeConfig: mods.ensureWokeConfig, placed }
  }, 60_000)

  // Of the tools it lists with nothing typed.
  const listed = () => new Set(types(''))
  const missed = () => [...m.names].filter(([type]) => listed().has(type)).flatMap(([type, names]) => [...names].filter(n => !types(n).includes(type)).map(n => `${n}: ${type}`))

  it('finds every tool by every name, placed or not, and switched off', async () => {
    await open(m.placed())
    expect([...m.names.keys()].filter(t => !listed().has(t) && t !== 'woke-campaign')).toEqual([])
    expect(missed()).toEqual([])
    await open(m.defaultConfig())
    expect(listed().size).toBeGreaterThan(game === 'poe1' ? 20 : 12)
    expect(missed()).toEqual([])
    const off = m.ensureWokeConfig(m.defaultConfig())
    for (const mod of m.MODULES) m.setModuleOn(off, mod.id, false)
    await open(off)
    expect(missed()).toEqual([])
    expect(found('loot filter editor').map(e => e.state)).toEqual(['off'])
  }, 60_000)

  it('lists no tool the game does not have', async () => {
    await open(m.placed())
    for (const n of OTHER_GAME[game]) expect(found(n), n).toEqual([])
    expect(found('').filter(e => !m.names.has(e.wmType)).map(e => e.wmType)).toEqual([])
  })

  it('keeps what the names shown find first, in its order, and what Enter opens', async () => {
    await open(m.placed())
    const all = found('')
    const typed = new Set(all.flatMap(e => { const n = e.name.toLowerCase(); return [...n].flatMap((_, i) => [n.slice(0, i + 1), n.slice(i)]) }).map(q => q.trim()).filter(Boolean))
    expect(typed.size).toBeGreaterThan(100)
    for (const q of typed) {
      const before = all.filter(e => e.name.toLowerCase().includes(q))
      bar.query = q
      for (const g of m.groupByModule(before)) {
        const now = bar.launcherColumns.flat().find((x: any) => x.label === g.label).items
        expect(now.slice(0, g.items.length).map((e: any) => e.name), `${q}, ${g.label}`).toEqual(g.items.map((e: any) => e.name))
      }
      bar.popup ??= { kind: 'launcher', x: 0, y: 0, above: 0 }
      opened = []
      bar.openFirstMatch()
      await nextTick()
const first = m.groupByModule(before).flatMap((g: any) => g.items)[0].wmType
      // Net worth is off, so Enter goes to its switch.
      expect(opened[0], `Enter on ${q}`).toBe(first === 'woke-net-worth' ? 'settings::page=All modules' : first)
    }
  }, 60_000)

  it('Enter opens the tool found by another name', async () => {
    await open(m.placed())
    found(game === 'poe1' ? 'challenge guide' : 'loot filter editor')
    bar.openFirstMatch()
    expect(opened).toEqual([game === 'poe1' ? 'woke-challenges' : 'woke-loot-filter'])
  })

  it('finds a renamed tool by its label and by its own names', async () => {
    const c = m.placed()
    const w = c.widgets.find((w: any) => w.wmType === 'woke-loot-filter')
    c.widgets.find((w: any) => w.wmType === 'menu').labels = { [w.wmId]: 'Zebra' }
    await open(c)
    for (const n of ['zebra', 'loot filter', 'loot filter editor']) expect(found(n).map(e => e.name), n).toEqual(['Zebra'])
  })

  it('a page of several tools lists them only when nothing else is found', async () => {
    await open(m.placed())
    expect(types('market')).not.toContain('woke-soul-cores')
    expect(types('campaign & run').sort()).toEqual(['woke-campaign', 'woke-run-timer'])
  })
})
