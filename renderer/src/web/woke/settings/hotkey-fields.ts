// Every hotkey the app and the toolkit listen for, as editable fields over the
// settings window's working copy of the config. The Hotkeys page lists these;
// module pages edit the same fields, so the two can't disagree.
import { AppConfig } from '@/web/Config'
import type { Config } from '@/web/Config'
import type { Widget } from '@/web/overlay/widgets'
import { MODULES, isHiddenByGame, isModuleOn, isRetiredWidgetType, isWidgetTypeOn } from '../modules'
import { normalizeKey } from '../ui/hotkey-context'
import { MAP_CHECK_DEFAULT_KEY } from '../shortcuts'
import { MAP_MODS_TYPE, initMapModsWidget } from '../map-mods/widget'
import type { MapModsWidget } from '../map-mods/widget'
import { POB_BUILDS_TYPE, treeDrawnHere, treeHotkeyOf } from '../pob-builds/widget'
import type { PobBuildsWidget } from '../pob-builds/widget'
import { NET_WORTH_HOTKEYS, NET_WORTH_TYPE } from '../net-worth/widget'
import { toolHotkeysFor } from '../hotkey-defs'
import { hotkeyOf, hotkeysHere } from '../shared/hotkey-def'
import { activeGame } from '../game'
import { placedHere } from './merge-live'
import { gameListRead } from '../trade-searches/game-list'
import { gameListRead as regexListRead } from '../regex-library/game-list'
import type { RegexLibraryWidget } from '../regex-library/widget'
import type { TradeSearchesWidget } from '../trade-searches/widget'

type W = Widget & Record<string, unknown>

export interface HotkeyField {
  id: string
  label: string
  // Group in the list (module or APT feature name).
  group: string
  // Settings page that owns it, for "Open settings".
  page: string | null
  get: () => string | null
  set: (v: string | null) => void
  required?: boolean
  noModKeys?: boolean
  // Price check: the held modifier (Ctrl / Alt) that goes with the key.
  hold?: { get: () => string, set: (v: string) => void }
  // Its module is off: the key is free while it stays off.
  off: boolean
  // Starts or steers a screen scan (listed on Settings › Screen reading).
  scan?: boolean
}

function field (w: W, prop: string): Pick<HotkeyField, 'get' | 'set'> {
  return {
    get: () => (w[prop] as string | null | undefined) ?? null,
    set: (v) => { w[prop] = v }
  }
}

function moduleNameFor (wmType: string): string {
  return MODULES.find(m => m.widgetTypes.includes(wmType))?.name ?? 'Toolkit'
}

export function hotkeyFields (config: Config): HotkeyField[] {
  const out: HotkeyField[] = []
  const widgets = config.widgets as W[]
  const find = (type: string) => widgets.find(w => w.wmType === type)
  const many = (type: string) => widgets.filter(w => w.wmType === type)

  out.push({
    id: 'overlay',
    label: 'Show / hide the overlay',
    group: 'Overlay',
    page: null,
    off: false,
    required: true,
    get: () => config.overlayKey,
    set: (v) => { if (v) config.overlayKey = v }
  })
  const woke = config.woke
  if (woke) {
    out.push({
      id: 'hide-all',
      label: 'Hide all toolkit panels',
      group: 'Overlay',
      page: null,
      off: false,
      get: () => woke.hideAllHotkey ?? null,
      set: (v) => { woke.hideAllHotkey = v }
    })
  }

  const pc = find('price-check')
  if (pc) {
    const off = !isModuleOn(config, 'apt-price-check')
    out.push({ id: 'pc-locked', label: 'Price check', group: 'Price check', page: 'price-check', off, ...field(pc, 'hotkeyLocked') })
    out.push({
      id: 'pc',
      label: 'Price check (closes when the mouse moves away)',
      group: 'Price check',
      page: 'price-check',
      off,
      noModKeys: true,
      ...field(pc, 'hotkey'),
      hold: { get: () => (pc.hotkeyHold as string) || 'Ctrl', set: (v) => { pc.hotkeyHold = v } }
    })
    out.push({ id: 'pc-pin', label: 'Price check: pin open / unpin', group: 'Price check', page: 'price-check', off, ...field(pc, 'wokePinKey') })
  }
  const ic = find('item-check')
  if (ic) {
    const off = !isModuleOn(config, 'apt-item-info')
    const rows: Array<[string, string]> = [['hotkey', 'Item info'], ['wikiKey', 'Open item on the wiki'], ['poedbKey', 'Open item on poedb'], ['craftOfExileKey', 'Open item on Craft of Exile'], ['stashSearchKey', 'Search similar items in stash'], ['bookmarksKey', 'Open bookmarks']]
    for (const [prop, label] of rows) out.push({ id: `ic-${prop}`, label, group: 'Item info', page: 'item-info', off, ...field(ic, prop) })
  }
  const delve = find('delve-grid')
  if (delve) out.push({ id: 'delve', label: 'Delve grid', group: 'Tools', page: null, off: false, ...field(delve, 'toggleKey') })
  for (const sw of many('timer')) {
    const name = sw.wmTitle || 'Stopwatch'
    out.push({ id: `sw-${sw.wmId}-t`, label: `${name}: start / stop`, group: 'Tools', page: `widget:${sw.wmId}`, off: false, ...field(sw, 'toggleKey') })
    out.push({ id: `sw-${sw.wmId}-r`, label: `${name}: reset`, group: 'Tools', page: `widget:${sw.wmId}`, off: false, ...field(sw, 'resetKey') })
  }
  config.commands.forEach((cmd, i) => {
    out.push({
      id: `chat-${i}`,
      label: `Chat: ${cmd.text || '(empty)'}`,
      group: 'Chat commands',
      page: 'chat',
      off: false,
      get: () => cmd.hotkey,
      set: (v) => { cmd.hotkey = v }
    })
  })
  // Alt+M works before the Map mods widget exists (wokeGlobalShortcuts).
  // Fixed until then: setting it places the widget.
  if (isModuleOn(config, 'map-mods') && !find(MAP_MODS_TYPE)) {
    out.push({
      id: 'map-check-default',
      label: 'Check the hovered map',
      group: moduleNameFor(MAP_MODS_TYPE),
      page: 'map-mods',
      off: false,
      get: () => MAP_CHECK_DEFAULT_KEY,
      set: (v) => {
        // Past the live ids too: a widget added there since the last save
        // isn't in this copy yet, and sharing its id would replace it.
        const ids = [...config.widgets, ...AppConfig().widgets].map(_ => _.wmId)
        const w = { wmId: Math.max(0, ...ids) + 1, wmType: MAP_MODS_TYPE, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [] } as unknown as MapModsWidget
        initMapModsWidget(w)
        w.hotkey = v
        config.widgets.push(w)
        placedHere.set(w.wmId, w.wmType)
      }
    })
  }
  // Every PoB builds copy registers the same tree key: listed once.
  const firstPob = find(POB_BUILDS_TYPE)
  for (const w of widgets) {
    // Net worth's are registered by net-worth/enable.ts while the stash reader is on.
    const spec = w.wmType === NET_WORTH_TYPE ? NET_WORTH_HOTKEYS : toolHotkeysFor(w.wmType)
    const off = !isWidgetTypeOn(config, w.wmType)
    // Net worth's page and module exist only while the stash reader is on.
    if (w.wmType === 'woke-net-worth' && off) continue
    // Retired tools (modules.ts) have no page or switch to turn them back on.
    if (isRetiredWidgetType(w.wmType)) continue
    const group = moduleNameFor(w.wmType)
    if (spec) {
      // A tool this game doesn't have keeps its rows, as off; a tool it has
      // lists only the keys the game has.
      const keys = isHiddenByGame(w.wmType) ? spec.keys : hotkeysHere(spec.keys, w, widgets, activeGame.value)
      for (const d of keys) {
        out.push({
          id: `${w.wmId}-${d.prop}`,
          label: d.label,
          group,
          page: spec.page,
          off: off || (!!d.freeUnlessWhen && !d.when?.(w)),
          scan: !!d.scan,
          ...field(w, d.prop),
          get: () => hotkeyOf(d, w)
        })
      }
    } else if (w.wmType === POB_BUILDS_TYPE && w === firstPob && treeDrawnHere()) {
      // Unset means the default (Alt + T), which shortcuts.ts registers too.
      const pob = w as unknown as PobBuildsWidget
      out.push({
        id: `${w.wmId}-treeHotkey`,
        label: 'Draw the build (or atlas strategy) on the game\'s tree',
        group,
        page: 'builds',
        // The atlas strategy drawing keeps the key with PoB off.
        off: off && !isModuleOn(config, 'atlas'),
        get: () => treeHotkeyOf(pob),
        set: (v) => { pob.treeHotkey = v }
      })
    } else if (w.wmType === 'woke-regex-library') {
      for (const e of regexListRead(w as unknown as RegexLibraryWidget).entries ?? []) {
        out.push({
          id: `${w.wmId}-${e.id}`,
          label: `Regex: ${e.name || e.text}`,
          group,
          page: 'regex-library',
          off: off || w.enableHotkeys === false,
          get: () => e.hotkey,
          set: (v) => { e.hotkey = v }
        })
      }
    } else if (w.wmType === 'woke-trade-searches') {
      for (const e of gameListRead(w as unknown as TradeSearchesWidget).entries ?? []) {
        const o = off || w.enableHotkeys === false
        out.push({ id: `${w.wmId}-${e.id}-o`, label: `${e.name || 'Search'} in the overlay`, group, page: 'trade-searches', off: o, get: () => e.hotkeyOverlay, set: (v) => { e.hotkeyOverlay = v } })
        out.push({ id: `${w.wmId}-${e.id}-x`, label: `${e.name || 'Search'} in your browser`, group, page: 'trade-searches', off: o, get: () => e.hotkeyExternal, set: (v) => { e.hotkeyExternal = v } })
      }
    }
  }
  return out
}

// The full key a field registers (price check adds its held modifier).
export function fieldKey (f: HotkeyField): string | null {
  const k = f.get()
  if (!k) return null
  return f.hold ? `${f.hold.get()} + ${k}` : k
}

// Normalised key → labels of switched-on actions using it.
export function hotkeyUses (fields: HotkeyField[]): Map<string, string[]> {
  const map = new Map<string, string[]>()
  for (const f of fields) {
    const k = fieldKey(f)
    if (!k || f.off) continue
    const norm = normalizeKey(k)
    map.set(norm, [...(map.get(norm) ?? []), f.label])
  }
  return map
}

// The tools right after the price check on the Hotkeys page (Guy, 2026-12-23).
// One this game doesn't have, or that's switched off, keeps its place further down.
const LIFTED = ['Toolkit', 'Craft', 'Loot filter editor', 'Expedition Solver']
export function liftGroups<G extends { name: string, fields: HotkeyField[] }> (groups: G[]): G[] {
  const up = LIFTED.flatMap(name => groups.filter(g => g.name === name && g.fields.some(f => !f.off)))
  if (!up.length) return groups
  const rest = groups.filter(g => !up.includes(g))
  // Searching or with the price check out of the list: after what comes before it.
  const at = rest.reduce((n, g, i) => ['Clashes', 'Overlay', 'Price check'].includes(g.name) ? i + 1 : n, 0)
  return [...rest.slice(0, at), ...up, ...rest.slice(at)]
}
