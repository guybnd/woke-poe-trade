// Shared by both games. data/<game>.json ships with the native app: today's
// default settings and every tool as the dock lists it. The cases are settings
// with what today's app registers for them.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { computed, nextTick, ref } from 'vue'
import { AppConfig, defaultConfig, updateConfig, type Config } from '@/web/Config'
import { hostConfigOf } from '@/web/config/host'
import { registry } from '@/web/overlay/widget-registry'
import { activeGame, hideForGame } from '@/web/woke/game'
import { MODULES, ensureWokeConfig, isHiddenByGame, isRetiredWidgetType, isWidgetTypeOn } from '@/web/woke/modules'
import { artFor, groupByModule, iconFor, launcherEntries, pickStarterPins, toolDescription, ICON_TOOL_NAMES } from '@/web/woke/tab-bar/tools'
import { mountSetup, settle } from '../../../../renderer/test/helpers/mount-setup'
import TabBar from '@/web/woke/tab-bar/TabBar.vue'
import { movePin, railDropEdge, stepRailSize } from '@/web/woke/tab-bar/tools'
import { otherToolNames } from '@/web/woke/tab-bar/tool-names'
import { toolHotkeysFor } from '@/web/woke/hotkey-defs'
import { pickActions } from '../../../../main/src/shortcuts/pick-actions'
import { personalOn } from '@/web/woke/personal'
import { NET_WORTH_HOTKEYS } from '@/web/woke/net-worth/widget'
import { disableNetWorth, enableNetWorth, placeWidget } from '@/web/woke/net-worth/enable'
import { PAGES, nameOf as pageName, pageInGame } from '@/web/woke/settings/pages'
import { RESCUE_HOTKEY, RESERVED_SHORTCUTS } from '../../../../ipc/KeyToCode'

const here = __dirname
const en = JSON.parse(fs.readFileSync(path.resolve(here, '../../../../renderer/public/data/en/app_i18n.json'), 'utf-8'))
const text = (key: string): string => key.split('.').reduce((at: any, k) => at?.[k], en) ?? key
const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v))

let seed = 7
// The products stay whole numbers: rounded ones come round again after a while.
const rnd = () => {
  seed = (seed + 0x6D2B79F5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const one = <T>(list: readonly T[]): T => list[Math.floor(rnd() * list.length)]

export async function writeGoldens (game: 'poe1' | 'poe2') {
  activeGame.value = game
  hideForGame(game)
  const specs = registry.widgets.map(c => c.widget)
  const nameOf = (type: string) => {
    const spec = specs.find(s => s.type === type)
    return ICON_TOOL_NAMES[type] ?? (spec?.trNameKey ? text(spec.trNameKey) : type)
  }
  const fresh = (): Config => copy(ensureWokeConfig(defaultConfig())) as Config

  const offered = new Set(specs.filter(s => s.instances === 'multi' && s.type !== 'stash-search' && !isRetiredWidgetType(s.type) && !isHiddenByGame(s.type)).map(s => s.type))
  // In the launcher's order; those not offered show only once placed.
  const all = specs.map(s => ({ type: s.type, name: nameOf(s.type) }))
  const listed = groupByModule(launcherEntries(all, [] as any[], () => false, () => false))
  const source = fs.readFileSync(path.resolve(here, '../../../../renderer/src/web/woke/modules.ts'), 'utf-8')
  const named = [...new Set([...source.matchAll(/'(woke-[a-z-]+)'/g)].map(m => m[1]))]
  // A tool's keys, with {id} where its window's number goes.
  const keysOf = (type: string) => ((type === 'woke-net-worth' ? NET_WORTH_HOTKEYS : toolHotkeysFor(type))?.keys ?? []).map((d: any) => ({
    prop: d.prop, label: d.label, games: d.games, when: d.when ? true : undefined, keep: d.keepModKeys, opens: d.opensWindow,
    action: JSON.parse(JSON.stringify(d.action({ wmId: 987654 } as any)).replaceAll('987654', '{id}'))
  }))
  // What else All tools finds it by.
  const namesOf = (type: string, name: string) => {
    const { own, page } = otherToolNames(type, PAGES.filter(pageInGame).map(p => ({ name: pageName(p, game), widgets: p.widgets })))
    return { names: own.filter(n => n !== name), page: page ?? null }
  }
  const tools = listed.flatMap(g => g.items.map(e => ({
    type: e.wmType,
    name: e.name,
    group: g.label,
    icon: iconFor(e.wmType),
    art: artFor(e.wmType),
    about: toolDescription(e.wmType),
    offered: offered.has(e.wmType),
    ...namesOf(e.wmType, e.name),
    keys: keysOf(e.wmType)
  })))
  // Its code loads only with the stash reader on: listed by hand in the launcher.
  const reader = (on: boolean) => { personalOn.value = on; if (on) enableNetWorth(false); else disableNetWorth() }
  const NET_WORTH = 'woke-net-worth'
  reader(true)
  const netWorth = { type: NET_WORTH, name: 'Net worth', group: 'Economy', icon: iconFor(NET_WORTH), art: artFor(NET_WORTH), about: toolDescription(NET_WORTH), offered: false, ...namesOf(NET_WORTH, 'Net worth'), keys: keysOf(NET_WORTH) }
  reader(false)
  const data = {
    default: fresh(),
    tools: [...tools, netWorth],
    groups: listed.map(g => g.label),
    modules: MODULES.map(m => ({ id: m.id, name: m.name, widgets: m.widgetTypes, needs: m.needs, bare: m.runsWithoutWidget === true || m.group === 'apt' })),
    starters: pickStarterPins(t => isWidgetTypeOn(fresh(), t)),
    // Their windows never show, whatever the switches say.
    removed: named.filter(t => !isWidgetTypeOn(fresh(), t))
  }
  fs.writeFileSync(path.resolve(here, `../../crates/settings/data/${game}.json`), JSON.stringify(data, null, 1) + '\n')

  // Every tool placed, as if each had been opened once.
  const full = (): Config => {
    const c = fresh()
    for (const s of specs) {
      if (s.instances !== 'multi' || c.widgets.some(w => w.wmType === s.type)) continue
      const wmId = Math.max(...c.widgets.map(w => w.wmId)) + 1
      const bare = { wmId, wmType: s.type, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [] } as any
      c.widgets.push(copy({ ...bare, ...((s.initInstance as any)?.(bare) ?? {}), wmId }))
      // Campaign's own window sets this as it loads: an icon over the game, not on the toolbar.
      if (s.type === 'woke-campaign') c.widgets[c.widgets.length - 1].wmFlags = [...c.widgets[c.widgets.length - 1].wmFlags, 'menu::skip']
    }
    return c
  }
  const MODS = ['', 'Ctrl + ', 'Alt + ', 'Shift + ', 'Ctrl + Alt + ', 'Ctrl + Shift + ', 'Shift + Alt + ', 'Alt + Shift + ', 'Ctrl + Shift + Alt + ']
  const KEYS = [...'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789'].concat(['F1', 'F5', 'F12', 'Space', 'Home', 'Enter', 'Numpad3', 'Backquote', 'ArrowUp'])
  const key = () => rnd() < 0.15 ? null : one(MODS) + one(KEYS)
  const shake = (c: any) => {
    for (const w of c.widgets) {
      const props = toolHotkeysFor(w.wmType)?.keys.map(k => k.prop) ?? []
      for (const p of props) if (rnd() < 0.7) w[p] = key()
      if (w.wmType === 'price-check') Object.assign(w, { hotkey: one(['D', 'S', null]), hotkeyHold: one(['Ctrl', 'Alt', 'Shift']), hotkeyLocked: one([key(), 'Ctrl + E']), wokePinKey: key() })
      if (w.wmType === 'item-check') for (const p of ['wikiKey', 'craftOfExileKey', 'poedbKey', 'bookmarksKey', 'stashSearchKey', 'hotkey']) if (rnd() < 0.6) w[p] = key()
      if (w.wmType === 'woke-pob-builds') { if (rnd() < 0.6) w.treeHotkey = key(); else delete w.treeHotkey }
      if (w.wmType === 'woke-map-mods') {
        w.regexText = one(['', '!pack|reg'])
        w.poe2 = one([undefined, { kind: 'tablet', regexText: { tablet: 'abc', waystone: 'def' } }, { kind: 'waystone', regexText: { waystone: 'def' } }, { regexText: 'old' }, { kind: 'tablet', regexText: { waystone: 'def' } }])
      }
      if (w.wmType === 'woke-loot-filter') { w.reloadViaChat = rnd() < 0.5; w.ownBase = rnd() < 0.5; w.neversink = one([undefined, { on: true }, { on: false }]) }
      if (w.wmType === 'woke-regex-library') {
        w.enableHotkeys = rnd() < 0.8
        const entries = () => Array.from({ length: 4 }, (_, i) => ({ id: i + 1, name: `r${i}`, text: one(['', 'chaos', '"two words"', 'two words', '"!not this"', '!x', ' spaced ']), hotkey: key(), negate: one([undefined, true, false]) }))
        w.entries = entries()
        w.poe2 = one([undefined, { entries: entries() }])
      }
      if (w.wmType === 'woke-trade-searches') {
        w.enableHotkeys = rnd() < 0.8
        const entries = () => Array.from({ length: 3 }, (_, i) => ({ id: i + 1, name: `s${i}`, url: one(['', 'https://example.test/a']), hotkeyOverlay: key(), hotkeyExternal: key() }))
        w.entries = entries()
        w.poe2 = one([undefined, { entries: entries() }])
      }
    }
    c.overlayKey = one(['Shift + Space', 'F4', 'Ctrl + E'])
    c.commands = c.commands.map((x: any) => ({ ...x, hotkey: rnd() < 0.5 ? key() : x.hotkey, send: rnd() < 0.8 }))
    c.woke.hideAllHotkey = key()
    c.woke.off = ensureWokeConfig(c).woke.off.concat(['market', 'map-mods', 'lab', 'loot-filter', 'pob-builds', 'atlas', 'apt-price-check', 'apt-item-info', 'trade', 'regex-library', 'runeshape-scan', 'craft'].filter(() => rnd() < 0.15))
    const menu = c.widgets.find((w: any) => w.wmType === 'menu')
    if (rnd() < 0.8) {
      menu.rail = true
      const ids = c.widgets.map((w: any) => w.wmId).filter(() => rnd() < 0.4)
      menu.pinned = one([undefined, ids.sort(() => rnd() - 0.5).concat(999), ids])
    }
    if (rnd() < 0.5) menu.labels = Object.fromEntries(c.widgets.filter(() => rnd() < 0.2).map((w: any) => [w.wmId, one(['My tool', ''])]))
    if (rnd() < 0.3) menu.starterPins = ['woke-market-tracker', 'woke-map-mods', 'woke-regex-library', 'woke-trade']
    for (const w of c.widgets) if (w.wmType !== 'menu' && rnd() < 0.2) w.wmWants = 'show'
    if (rnd() < 0.3) c.widgets.push({ ...copy(one(c.widgets.filter((w: any) => w.wmType.startsWith('woke-')))), wmId: 500, wmTitle: 'A copy' })
    c.restoreClipboard = rnd() < 0.5
    c.stashScroll = rnd() < 0.5
    // As a file on disk may hold them.
    if (rnd() < 0.3) c.widgets = c.widgets.filter((w: any) => w.wmType !== 'woke-map-mods')
    if (rnd() < 0.2) c.widgets = c.widgets.filter((w: any) => w.wmType !== 'woke-pob-builds')
    return c
  }
  const configs = [fresh(), full(), ...Array.from({ length: 300 }, () => shake(rnd() < 0.2 ? fresh() : full()))].map(c => copy(c))
  // The dock as TabBar.vue itself lists it.
  const tab = (t: any) => ({ id: t.wmId, type: t.wmType, name: t.name, icon: t.icon, art: t.art, open: t.open, pinned: t.pinned, copies: t.copies, removable: t.removable, anchored: t.hasAnchor, iconOnly: t.iconOnly, hotkey: t.hotkey })
  const dockOf = async (config: Config) => {
    updateConfig(copy(config))
    const menu = AppConfig().widgets.find(w => w.wmType === 'menu')!
    const { state, unmount } = mountSetup(TabBar, { config: menu }, { wm: { widgets: computed(() => AppConfig().widgets), active: ref(true) } })
    await nextTick()
    const out = copy({
      fixed: state.fixedTabs.map(tab), pins: state.pinTabs.map(tab), open: state.openUnpinned.map(tab), starters: state.starterTabs.map((t: any) => t.wmType),
      launcher: state.launcherColumns.flat().map((g: any) => ({ label: g.label, items: g.items.map((e: any) => ({ key: e.key, name: e.name, state: e.state })) })),
      menu: { pinned: (menu as any).pinned, anchor: (menu as any).anchor, rail: (menu as any).rail }
    })
    unmount()
    return out
  }
  const docks: any[] = []
  for (const c of configs) docks.push(await dockOf(c))
  const line = (config: Config, dock: any, more = {}) => {
    const host = copy(hostConfigOf(config))
    // As main's updateActions picks what it registers.
    const dropped: string[] = []
    const kept = pickActions(host.shortcuts.filter(a => !RESERVED_SHORTCUTS.includes(a.shortcut) && a.shortcut !== RESCUE_HOTKEY), k => { dropped.push(k) })
    return JSON.stringify({ config, host, kept, dropped, dock, ...more })
  }
  const lines = configs.map((config, i) => line(config, docks[i]))
  const pins = Array.from({ length: 200 }, () => {
    const pinned = Array.from({ length: 8 }, (_, i) => i + 1).sort(() => rnd() - 0.5)
    const shown = pinned.filter(() => rnd() < 0.7)
    const id = one([...shown, 99])
    const at = Math.floor(rnd() * (shown.length + 1))
    return { pinned, shown, id, at, to: movePin(pinned, shown, id, at) }
  })
  const drops = [0, 20, 48, 49, 500, 1871, 1872, 1920].flatMap(x => [0, 48, 60, 540, 1031, 1032, 1080].map(y => ({ x, y, edge: railDropEdge(x, y, 1920, 1080) })))
  const steps = ([undefined, 's', 'm', 'l', 'xl', 'xxl'] as const).flatMap(size => ([1, -1] as const).map(dir => ({ size, dir, to: stepRailSize(size, dir) })))
  // All tools' own search: what each word lists, and which tool Enter goes to.
  const findIn = async (config: Config) => {
    updateConfig(copy(config))
    const menu = AppConfig().widgets.find(w => w.wmType === 'menu')!
    const { state, unmount } = mountSetup(TabBar, { config: menu }, { wm: { widgets: computed(() => AppConfig().widgets), active: ref(true) } })
    state.loadPageNames()
    await settle()
    const labels = Object.values((menu as any).labels ?? {}) as string[]
    const said = [...tools.flatMap(t => [t.name, ...t.names, t.page ?? '']), ...labels].map(n => n.toLowerCase()).filter(Boolean)
    const typed = [...new Set([...said, ...said.flatMap(n => [n.slice(0, 2), n.slice(0, 4).trim(), n.slice(-4).trim()]), 'zzz'])]
    const keys = (es: any[]) => es.map(e => e.key)
    const finds = typed.map((q) => {
      state.query = q
      const { shown, other } = state.launcherFound
      const list = (es: any[]) => groupByModule(es).flatMap(g => g.items)
      return { q, listed: keys(state.launcherColumns.flat().flatMap((g: any) => g.items)), first: keys(list(shown.length ? shown : other))[0] ?? null }
    })
    unmount()
    return { config: copy(config), finds }
  }
  const searches: any[] = []
  for (const c of configs.slice(0, 12)) searches.push(await findIn(c))
  // The stash reader on: Net worth is a tool like the others, placed or not.
  reader(true)
  for (let i = 0; i < 60; i++) {
    const c = i ? shake(rnd() < 0.2 ? fresh() : full()) : fresh()
    if (i % 4) { placeWidget(c); const w = c.widgets.find((w: any) => w.wmType === NET_WORTH) as any; w.hotkey = key(); w.listedHotkey = key(); if (rnd() < 0.5) w.wmWants = 'show' }
    const config = copy(c)
    lines.push(line(config, await dockOf(config), { reader: true }))
  }
  // Placed once, and the reader off since.
  reader(false)
  for (let i = 0; i < 10; i++) {
    const c = shake(full())
    placeWidget(c)
    Object.assign(c.widgets.find((w: any) => w.wmType === NET_WORTH) as any, { hotkey: 'Alt + N', listedHotkey: 'Alt + L' })
    const config = copy(c)
    lines.push(line(config, await dockOf(config)))
  }
  lines.unshift(JSON.stringify({ pins, drops, steps, searches }))
  fs.writeFileSync(path.join(here, `settings-${game}.ndjson.gz`), gzipSync(lines.join('\n') + '\n', { level: 9 }))
  console.log(game, lines.length, 'settings;', tools.length, 'tools')
}
