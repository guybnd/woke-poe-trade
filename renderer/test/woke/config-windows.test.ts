// The tools that keep `const config = props.config` for as long as they're
// mounted: open one, let a setting change elsewhere, then edit in it. The edit
// has to be in the config that gets saved (it went to a detached copy, and was
// gone after a restart).
/* eslint-disable @typescript-eslint/no-explicit-any, @typescript-eslint/no-extraneous-class */
import { describe, it, expect, vi, beforeAll, beforeEach } from 'vitest'

vi.hoisted(() => {
  const g = globalThis as Record<string, unknown>
  g.window ??= { innerHeight: 1080, innerWidth: 1920, location: { hash: '' }, addEventListener () {}, removeEventListener () {}, matchMedia: () => ({ matches: false, addEventListener () {} }) }
  g.HTMLElement ??= class {}
  g.document ??= {
    createElement: () => ({}),
    addEventListener () {},
    removeEventListener () {},
    documentElement: { dataset: {}, style: { setProperty () {} }, setAttribute () {} }
  }
})

type Payload = { contents: string }
const handlers = new Map<string, (payload: Payload) => void>()
const sent: Array<{ name: string, payload: Payload }> = []
vi.mock('@/web/background/IPC', () => ({
  MainProcess: { onEvent: () => ({ abort () {} }), sendEvent () {} },
  Host: {
    isElectron: false,
    version: '0',
    onEvent: (name: string, fn: (payload: Payload) => void) => { if (!handlers.has(name)) handlers.set(name, fn); return { abort () {} } },
    sendEvent: (e: { name: string, payload: Payload }) => { sent.push(e) },
    getConfig: async () => null,
    proxy: async () => { throw new Error('no network in tests') }
  }
}))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => null, onHostEvent: () => () => {} }))
vi.mock('@/web/overlay/widget-registry.js', () => ({ registry: { widgets: [] } }))

/* eslint-disable import-x/first */
import { createSSRApp, effectScope, nextTick, ssrContextKey, type Component, type EffectScope } from 'vue'
import { AppConfig, initConfig, saveConfig, updateConfig } from '@/web/Config'
import type { Config } from '@/web/Config'
import { initMegaloWidget } from '@/web/woke/megalo/widget'
import { initForbiddenWidget } from '@/web/woke/forbidden/widget'
import { initScryingWidget } from '@/web/woke/scrying/widget'
import { initWatchersEyeWidget } from '@/web/woke/watchers-eye/widget'
import { ATLAS_TYPE, emptyStrategy } from '@/web/woke/atlas/widget'
import { initLootFilterWidget } from '@/web/woke/loot-filter/widget'

const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v))
const widget = (type: string) => AppConfig().widgets.find(w => w.wmType === type) as any

// Its setup on its own, live: the test build compiles it for the server, which asks for a server context.
const scopes: EffectScope[] = []
function mount (comp: Component, props: Record<string, unknown>) {
  const scope = effectScope()
  scopes.push(scope)
  const wm = { active: { value: true }, size: { value: { width: 1920, height: 1080 } }, widgets: { value: AppConfig().widgets }, show () {}, hide () {}, bringToTop () {}, setFlag () {} }
  const app = createSSRApp({}).provide(ssrContextKey, {}).provide('wm', wm)
  return scope.run(() => app.runWithContext(() => (comp as unknown as { setup: (p: unknown, c: unknown) => Record<string, any> })
    .setup(props, { emit: () => {}, attrs: {}, slots: {}, expose: () => {} })))!
}

// Another page (Settings, a browser tab) changes one unrelated setting and saves.
function changedElsewhere () {
  const next = copy(AppConfig())
  next.fontSize++
  handlers.get('MAIN->CLIENT::config-changed')!({ contents: JSON.stringify(next) })
}
// Settings on this page changes one unrelated setting.
function changedInSettings () {
  const next = copy(AppConfig())
  next.fontSize++
  updateConfig(next)
}
function savedWidget (type: string) {
  sent.length = 0
  saveConfig()
  const save = sent.find(e => e.name === 'CLIENT->MAIN::save-config')
  expect(save, 'the edit is saved').toBeDefined()
  return (JSON.parse(save!.payload.contents) as Config).widgets.find(w => w.wmType === type) as any
}

// Each window's code loads inside its first test.
vi.setConfig({ testTimeout: 90_000 })
beforeAll(async () => { await initConfig() })
beforeEach(() => {
  while (scopes.length) scopes.pop()!.stop()
  updateConfig({ ...copy(AppConfig()), widgets: [initMegaloWidget(1), initForbiddenWidget(2), initScryingWidget(3), initWatchersEyeWidget(4)] })
  saveConfig()
})

const noop = () => undefined
for (const [how, change] of [['another page saves', changedElsewhere], ['Settings changes something', changedInSettings]] as const) {
  describe(`an edit after ${how} is saved`, () => {
    it("Watcher's Eye finder (PoE 1): an aura ticked", async () => {
      const { default: comp } = await import('@/web/woke/watchers-eye/WatchersEyeWindow.vue')
      const w = mount(comp, { config: widget('woke-watchers-eye') })
      change()
      await nextTick()
      w.toggleAura('Grace')
      expect(savedWidget('woke-watchers-eye').auras).toEqual(['Grace'])
    })

    it('Forbidden pair finder (PoE 1): the class picked', async () => {
      const { default: comp } = await import('@/web/woke/forbidden/ForbiddenWindow.vue')
      const w = mount(comp, { config: widget('woke-forbidden'), shown: false, anchor: noop })
      change()
      await nextTick()
      w.setSource('class')
      expect(savedWidget('woke-forbidden').source).toBe('class')
    })

    it('Scrying (PoE 1): the sort picked', async () => {
      const { default: comp } = await import('@/web/woke/scrying/ScryingWindow.vue')
      const w = mount(comp, { config: widget('woke-scrying') })
      change()
      await nextTick()
      // As the template's sort switch writes it.
      w.config.sort = 'payback'
      expect(savedWidget('woke-scrying').sort).toBe('payback')
    })

    it('Jewel searcher (both games): the minimum weight typed', async () => {
      const { default: comp } = await import('@/web/woke/megalo/MegaloWindow.vue')
      const w = mount(comp, { config: widget('woke-megalo') })
      change()
      await nextTick()
      w.setMin('250')
      expect(savedWidget('woke-megalo').minWeight).toBe(250)
    })

    it('Pale Sovereign tab (PoE 2): a tag picked', async () => {
      const { default: comp } = await import('@/web/woke/megalo/pale/PaleTab.vue')
      const w = mount(comp, { config: widget('woke-megalo'), shown: false, anchor: noop })
      change()
      await nextTick()
      w.toggleTag('fire')
      expect(savedWidget('woke-megalo').pale.tags).toEqual(['fire'])
    })
  })
}

function takeIn (edit: (c: any) => void) {
  const next = copy(AppConfig())
  edit(next)
  handlers.get('MAIN->CLIENT::config-changed')!({ contents: JSON.stringify(next) })
}
const placed = (type: string, init: (w: any) => unknown) => {
  const bare = { wmId: 5, wmType: type, wmTitle: '', wmWants: 'show', wmZorder: 5, wmFlags: ['uninitialized'] }
  const made = init(bare) ?? bare
  updateConfig({ ...copy(AppConfig()), widgets: [{ ...made as any, wmId: 5, wmWants: 'show' }] })
  return widget(type)
}

describe('what has to run when a config comes in', () => {
  it('Atlas (PoE 1): closed by another page, no "unsaved tree" question; closed here, it asks', async () => {
    const { default: comp } = await import('@/web/woke/atlas/AtlasWindow.vue')
    const config = placed(ATLAS_TYPE, w => ({ ...w, wmFlags: [], anchor: { pos: 'cc', x: 50, y: 50 }, strategies: [{ ...emptyStrategy([]), id: 1, name: 'Mine', treeUrl: 'a' }], drafts: { 1: 'b' }, selectedId: null }))
    const w = mount(comp, { config })
    expect(w.unsavedTrees.value).toHaveLength(1)
    // Open for the other page as well.
    saveConfig()
    takeIn(c => { c.widgets[0].wmWants = 'hide' })
    expect(config.wmWants).toBe('hide')
    expect(w.asking.value).toBeNull()
    config.wmWants = 'show'
    config.wmWants = 'hide'
    expect(w.asking.value).toBe('window')
    expect(config.wmWants).toBe('show')
  })

  it('Loot filter (both games): settings missing from what came in are filled again', async () => {
    const { default: comp } = await import('@/web/woke/loot-filter/WidgetLootFilter.vue')
    const config = placed('woke-loot-filter', initLootFilterWidget)
    mount(comp, { config })
    takeIn(c => { delete c.widgets[0].neversink; delete c.widgets[0].safetyNet })
    expect(config.neversink.level).toBeTypeOf('number')
    expect(config.safetyNet.minChaos).toBe(20)
  })

  it.each(['poe1', 'poe2'] as const)('League mechanics (%s): saved without its list of hidden ones, it still shows one, and again after a save', async (game) => {
    const { activeGame } = await import('@/web/woke/game')
    const { default: comp } = await import('@/web/woke/mechanics/WidgetMechanics.vue')
    const was = activeGame.value
    activeGame.value = game
    try {
      const config = placed('woke-mechanics', w => ({ ...w, wmFlags: ['invisible-on-blur'], expanded: true }))
      const w = mount(comp, { config })
      expect(w.dockMech.value.label).toBeTruthy()
      expect(config.hidden).toEqual([])
      takeIn(c => { delete c.widgets[0].hidden; c.widgets[0].tab = 'gone' })
      await nextTick()
      expect(w.dockMech.value.label).toBeTruthy()
      expect(w.visible.value).toBeInstanceOf(Array)
    } finally { activeGame.value = was }
  })

  it("Setup (both games): a pick that isn't saved yet stays when another window saves, and is saved", async () => {
    const { default: comp } = await import('@/web/woke/setup/SetupWizard.vue')
    mount(comp, {})
    ;(AppConfig() as any).woke.off = ['market']
    sent.length = 0
    takeIn(c => { c.fontSize = 21; c.woke = { ...c.woke, off: [] } })
    expect(AppConfig()).toMatchObject({ fontSize: 21, woke: { off: ['market'] } })
    await vi.waitFor(() => { expect(sent.some(e => e.name === 'CLIENT->MAIN::save-config')).toBe(true) })
    const { contents } = sent.filter(e => e.name === 'CLIENT->MAIN::save-config').at(-1)!.payload
    expect(JSON.parse(contents)).toMatchObject({ fontSize: 21, woke: { off: ['market'] } })
  })

  it("Settings (both games): another page's change shows, one still on its timer stays, and Undo is for what was changed here", async () => {
    const { default: comp } = await import('@/web/woke/settings/SettingsShell.vue')
    const own = { wmId: 5, wmType: 'settings', wmTitle: '', wmWants: 'show', wmZorder: 'exclusive', wmFlags: [] }
    updateConfig({ ...copy(AppConfig()), widgets: [own, { ...own, wmId: 6, wmType: 'price-check', wmWants: 'hide', hotkey: null }, { ...own, wmId: 7, wmType: 'item-check', wmWants: 'hide', hotkey: null }] as any })
    saveConfig()
    const w = mount(comp, { widget: widget('settings') })
    takeIn(c => { c.fontSize = 22 })
    expect(w.clone.value.fontSize).toBe(22)
    // What the pages fill in as it opens is no change of the player's.
    await new Promise(resolve => setTimeout(resolve, 850))
    w.clone.value.windowTitle = 'one'
    w.apply()
    const before = w.undoStack.value.length
    w.clone.value.windowTitle = 'here'
    takeIn(c => { c.fontSize = 23 })
    expect(w.clone.value).toMatchObject({ fontSize: 23, windowTitle: 'here' })
    w.apply()
    expect(AppConfig()).toMatchObject({ fontSize: 23, windowTitle: 'here' })
    expect(w.undoStack.value).toHaveLength(before + 1)
    w.undo()
    expect(AppConfig()).toMatchObject({ fontSize: 23, windowTitle: 'one' })
    expect(widget('settings').wmWants).toBe('show')
  })

  it("Setup for the other game: what the running one changes meanwhile isn't this window's change", async () => {
    const { default: comp } = await import('@/web/woke/setup/SetupWizard.vue')
    const { onConfigTaken } = await import('@/web/Config')
    const { swapLootFilterGameFields } = await import('@/web/woke/loot-filter/game-fields')
    const filter = { wmId: 6, wmType: 'woke-loot-filter', wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [], strictAuto: 'poe1' }
    let swap = true
    updateConfig({ ...copy(AppConfig()), widgets: [filter as any] })
    onConfigTaken(c => { if (swap) swapLootFilterGameFields(c.widgets as any, 'poe2') })
    saveConfig()
    try {
      mount(comp, {})
      // The overlay saves, with its own game on top.
      const heard = { ...copy(AppConfig()), fontSize: 24, widgets: [{ ...filter, strictAuto: 'poe1 new' }] }
      sent.length = 0
      handlers.get('MAIN->CLIENT::config-changed')!({ contents: JSON.stringify(heard) })
      await nextTick()
      await new Promise(resolve => setTimeout(resolve, 20))
      expect(widget('woke-loot-filter').byGame.poe1.strictAuto).toBe('poe1 new')
      expect(sent.filter(e => e.name === 'CLIENT->MAIN::save-config')).toEqual([])
    } finally { swap = false }
  })

  it("Setup (both games): the log shown follows another window's pick, and nothing is saved back", async () => {
    const { default: comp } = await import('@/web/woke/setup/SetupWizard.vue')
    const w = mount(comp, {})
    sent.length = 0
    takeIn(c => { c.clientLog = 'D:/PoE/logs/Client.txt'; c.woke = { ...c.woke, off: ['lab'] } })
    await nextTick()
    await new Promise(resolve => setTimeout(resolve, 20))
    expect(w.logChoice.value).toBe('D:/PoE/logs/Client.txt')
    expect(sent.filter(e => e.name === 'CLIENT->MAIN::save-config')).toEqual([])
  })
})
