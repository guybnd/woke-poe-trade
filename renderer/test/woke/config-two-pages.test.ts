// The app open twice, over the game and in a browser tab: what is changed in
// either stays, whatever they save and in whichever order it arrives. Today's
// Config.ts as two pages, and main's own ConfigStore between them.
/* eslint-disable import-x/first */
import { it, expect, vi, describe, beforeEach, afterEach } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
vi.hoisted(() => {
  const g = globalThis as Record<string, unknown>
  g.window ??= { innerHeight: 1080, location: { hash: '' }, addEventListener () {} }
  g.document ??= { createElement: () => ({}), addEventListener () {}, documentElement: { dataset: {}, style: { setProperty () {} } } }
})
vi.mock('electron', () => ({ app: { getPath: () => process.env.WOKE_FAKE_USER_DATA } }))
vi.mock('@/web/overlay/widget-registry.js', () => ({ registry: { widgets: [], getWidgetComponent: () => ({}) } }))
import { ConfigStore } from '../../../main/src/host-files/ConfigStore'

type Handler = (payload: unknown) => void
// A page's line to main: what is on its way there and back, each in its order.
interface Line { on: Map<string, Handler>, up: unknown[], down: Array<{ name: string, payload: unknown }> }
let lines: Line[] = []
let store: ConfigStore
let onSave: Handler
const toMain = (l: Line) => { if (l.up.length) onSave(l.up.shift()) }
const toPage = (l: Line) => { const e = l.down.shift(); if (e) l.on.get(e.name)?.(e.payload) }
const run = () => {
  while (lines.some(l => l.up.length || l.down.length)) for (const l of lines) { toMain(l); toPage(l) }
}
beforeEach(() => {
  process.env.WOKE_FAKE_USER_DATA = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-two-pages-'))
  lines = []
  store = new ConfigStore({
    onEventAnyClient: (_: string, fn: Handler) => { onSave = fn },
    sendEventTo: (_: string, e: { name: string, payload: unknown }) => { for (const l of lines) l.down.push(e) }
  } as never)
})
afterEach(async () => {
  await store.flushed()
  fs.rmSync(process.env.WOKE_FAKE_USER_DATA!, { recursive: true, force: true })
})

let playing: 'poe1' | 'poe2' = 'poe1'
async function page (isElectron: boolean) {
  const line: Line = { on: new Map(), up: [], down: [] }
  const configNotice = { value: null }
  const host = {
    isElectron,
    configNotice,
    onLineBack: () => {},
    onEvent: (name: string, fn: Handler) => { line.on.set(name, fn) },
    sendEvent: (e: { name: string, payload: unknown }) => { if (e.name === 'CLIENT->MAIN::save-config') line.up.push(e.payload) },
    getConfig: async () => await store.load()
  }
  vi.resetModules()
  vi.doMock('@/web/background/IPC', () => ({ MainProcess: host, Host: host }))
  const { activeGame } = await import('@/web/woke/game')
  activeGame.value = playing
  const m = await import('@/web/Config')
  await m.initConfig()
  expect(configNotice.value, 'the settings of the test are real ones').toBeNull()
  // As main.ts starts a page: this game's part of the tools on top, then the windows.
  const { swapPobGameFields } = await import('@/web/woke/pob-builds/game-fields')
  const { swapLootFilterGameFields } = await import('@/web/woke/loot-filter/game-fields')
  const game = playing
  m.onConfigTaken(c => { swapPobGameFields(c.widgets as never, game); swapLootFilterGameFields(c.widgets as never, game) })
  m.configStarted()
  let replaced = 0
  m.configReplaced.add(() => { replaced++ })
  lines.push(line)
  return {
    line,
    replaced: () => replaced,
    c: m.AppConfig as () => { fontSize: number, windowTitle: string, showAttachNotification: boolean },
    save: m.saveConfig as () => void,
    quiet: m.saveConfigQuietly,
    filledIn: m.configFilledIn,
    breakLine: () => { line.up.length = 0; line.down.length = 0; host.onLineBack() }
  }
}
const onDisk = async () => { run(); await store.flushed(); return JSON.parse((await store.load())!) }

interface Filter { strictAuto?: string, fieldsGame?: string, byGame?: Record<string, { strictAuto?: string }> }
const filterIn = (c: unknown) => (c as { widgets: Array<{ wmType: string }> }).widgets.find(w => w.wmType === 'woke-loot-filter') as Filter
const woke = (p: { c: () => unknown }) => (p.c() as { woke: { off: string[] } }).woke

describe.each(['poe1', 'poe2'] as const)('%s', (game) => {
  beforeEach(() => { playing = game })
  // The overlay, with settings that were saved by an earlier run.
  const start = async () => {
    const first = await page(true)
    const c = first.c() as never as { widgets: unknown[] }
    // What the registry would have added: the upgrade needs them.
    c.widgets.push({ wmId: 901, wmType: 'price-check', wmTitle: '', wmWants: 'hide', wmZorder: 'exclusive', wmFlags: [], hotkey: 'D', hotkeyHold: 'Ctrl', merchantOnly: true })
    c.widgets.push({ wmId: 902, wmType: 'item-check', wmTitle: '', wmWants: 'hide', wmZorder: 'exclusive', wmFlags: [], hotkey: null })
    first.save(); await onDisk()
    lines.length = 0
    const a = await page(true)
    a.save(); await onDisk()
    return a
  }
  it('one page alone keeps what it changes between its saves', async () => {
    const a = await start()
    a.c().fontSize = 17; a.save(); a.c().windowTitle = 'x'; a.save(); a.c().fontSize = 18
    run(); a.save()
    expect(await onDisk()).toMatchObject({ fontSize: 18, windowTitle: 'x' })
  })
  it("a tab's save keeps what the overlay saved without telling it", async () => {
    const a = await start(); const tab = await page(false)
    a.c().fontSize = 20; a.quiet(); run()
    tab.c().windowTitle = 'tab'; tab.save()
    expect(await onDisk()).toMatchObject({ fontSize: 20, windowTitle: 'tab' })
    for (const p of [a, tab]) expect(p.c()).toMatchObject({ fontSize: 20, windowTitle: 'tab' })
  })
  it("a tab's save leaves what the overlay hasn't saved yet", async () => {
    const a = await start(); const tab = await page(false)
    a.c().fontSize = 20
    tab.c().windowTitle = 'tab'; tab.save(); run()
    expect(a.c()).toMatchObject({ fontSize: 20, windowTitle: 'tab' })
    a.save()
    expect(await onDisk()).toMatchObject({ fontSize: 20, windowTitle: 'tab' })
  })
  it.each(['save', 'quiet'] as const)('both save at once (%s)', async (how) => {
    const a = await start(); const tab = await page(false)
    a.c().fontSize = 20; a[how](); tab.c().windowTitle = 'tab'; tab[how]()
    expect(await onDisk()).toMatchObject({ fontSize: 20, windowTitle: 'tab' })
  })
  it('a tab that was only clicked away from changes nothing', async () => {
    const a = await start(); const tab = await page(false)
    a.c().fontSize = 20; a.quiet(); run()
    a.c().windowTitle = 'x'
    tab.save(); run(); a.save()
    expect(await onDisk()).toMatchObject({ fontSize: 20, windowTitle: 'x' })
  })
  it('the later change of the same setting counts', async () => {
    const a = await start(); const tab = await page(false)
    a.c().fontSize = 20; a.quiet(); run()
    tab.c().fontSize = 12; tab.save(); run(); a.save()
    expect(await onDisk()).toMatchObject({ fontSize: 12 })
    expect(a.c().fontSize).toBe(12)
  })
  it('a line that broke: the next save has all of it', async () => {
    const a = await start()
    a.c().fontSize = 20; a.save()
    a.breakLine()
    a.c().windowTitle = 'x'; a.save()
    expect(await onDisk()).toMatchObject({ fontSize: 20, windowTitle: 'x' })
  })
  // The file as the other game's last run left it, and an older version wrote it.
  const other = game === 'poe1' ? 'poe2' : 'poe1'
  const oldFile = async () => {
    await start()
    const c = JSON.parse((await store.load())!)
    delete c.logKeys
    c.widgets = c.widgets.filter((w: { wmType: string }) => w.wmType !== 'woke-loot-filter')
    c.widgets.push({ wmId: 950, wmType: 'woke-loot-filter', wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [], strictAuto: other, ...(other === 'poe2' && { fieldsGame: 'poe2' }), byGame: { [game]: { strictAuto: 'old' } } })
    fs.writeFileSync(path.join(process.env.WOKE_FAKE_USER_DATA!, 'apt-data', 'config.json'), JSON.stringify(c))
    store.startOver()
    lines.length = 0
    return [await page(true), await page(false)] as const
  }
  it.each(['save', 'quiet'] as const)('a tab from before the first save of this start takes nothing back (%s)', async (how) => {
    const [a, tab] = await oldFile()
    expect(filterIn(a.c()).strictAuto).toBe('old')
    filterIn(a.c()).strictAuto = 'new'; (a.c() as never as { logKeys: boolean }).logKeys = true
    a[how](); run()
    tab.save(); run(); a.save()
    const c = await onDisk()
    expect(c.logKeys).toBe(true)
    expect(filterIn(c)).toMatchObject({ strictAuto: 'new', byGame: { [other]: { strictAuto: other } } })
    expect(filterIn(a.c()).strictAuto).toBe('new')
  })
  it.each(['overlay', 'tab'])('a default that tools fill in after the start is no change of the page (changed in the %s)', async (changes) => {
    const [a, tab] = await oldFile()
    type W = { widgets: Array<{ wmType: string, level?: number }> }
    const filter = (p: typeof a) => (p.c() as never as W).widgets.find(w => w.wmType === 'woke-loot-filter')!
    // Each tool's code loads after the page has started.
    for (const p of [a, tab]) { filter(p).level = 2; p.filledIn() }
    expect(a.line.up, 'nothing is saved for it').toEqual([])
    filter(changes === 'overlay' ? a : tab).level = 5
    ;(changes === 'overlay' ? a : tab).save(); run()
    ;(changes === 'overlay' ? tab : a).save(); run()
    expect(filter(a).level).toBe(5)
    expect((await onDisk() as W).widgets.find(w => w.wmType === 'woke-loot-filter')!.level).toBe(5)
  })
  it('a page of the other game (setup) that saves at the same moment mixes nothing', async () => {
    const [a] = await oldFile()
    playing = other
    const setup = await page(false)
    filterIn(a.c()).strictAuto = 'new'; a.quiet()
    setup.c().windowTitle = 'x'; setup.save(); run()
    expect(filterIn(a.c())).toMatchObject({ strictAuto: 'new', byGame: { [other]: { strictAuto: other } } })
    playing = game
    a.save()
    expect(filterIn(await onDisk())).toMatchObject({ strictAuto: 'new', byGame: { [other]: { strictAuto: other } } })
  })
  it("a file that can't be read or written brings nothing old back", async () => {
    const a = await start()
    a.c().fontSize = 25; a.save(); await onDisk()
    fs.rmSync(path.join(process.env.WOKE_FAKE_USER_DATA!, 'apt-data', 'config.json'))
    fs.mkdirSync(path.join(process.env.WOKE_FAKE_USER_DATA!, 'apt-data', 'config.json'))
    const tab = await page(false)
    expect(tab.c().fontSize).toBe(25)
    a.c().windowTitle = 'x'; a.save(); run()
    for (const p of [a, tab]) expect(p.c()).toMatchObject({ fontSize: 25, windowTitle: 'x' })
  })
  it('the tools switched off on both sides are all off', async () => {
    const a = await start(); const tab = await page(false)
    for (const p of [a, tab]) woke(p).off ??= []
    a.save(); run(); tab.save(); run()
    woke(a).off.push('lab'); a.quiet(); run()
    woke(tab).off.push('market'); tab.quiet()
    expect((await onDisk()).woke.off.slice(-2).sort()).toEqual(['lab', 'market'])
  })
  it('after a line that broke, both what this page changed and what others saved is there', async () => {
    const a = await start(); const tab = await page(false)
    a.c().fontSize = 20; a.save()
    a.line.up.length = 0
    tab.c().windowTitle = 'tab'; tab.save(); toMain(tab.line)
    a.c().showAttachNotification = false
    a.breakLine()
    expect(await onDisk()).toMatchObject({ fontSize: 20, windowTitle: 'tab', showAttachNotification: false })
    for (const p of [a, tab]) expect(p.c()).toMatchObject({ fontSize: 20, windowTitle: 'tab', showAttachNotification: false })
  })
  // Every page changes settings of its own, in any order with the messages under way.
  it('nothing is lost in any order', async () => {
    const a = await start(); const all = [a, await page(false), await page(false)]
    let seed = 7
    const dice = (n: number) => { seed = (seed * 16807) % 2147483647; return seed % n }
    const counts = [0, 0, 0]
    type Marks = Record<string, number>
    for (let i = 0; i < 1500; i++) {
      const p = dice(3); const what = dice(8)
      if (what < 2) (all[p].c() as never as Marks)[`mark${p}`] = ++counts[p]
      else if (what === 2) all[p].save()
      else if (what === 3) all[p].quiet()
      else if (what < 6) toMain(all[p].line)
      else toPage(all[p].line)
    }
    run()
    for (const p of all) { p.save(); run() }
    const want = { mark0: counts[0], mark1: counts[1], mark2: counts[2] }
    expect(await onDisk()).toMatchObject(want)
    for (const p of all) expect(p.c()).toMatchObject(want)
  })
})
