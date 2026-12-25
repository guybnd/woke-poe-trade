// Display info for the overlay tab bar: icon, name and group per widget type.
import { MODULES, MODULE_GROUPS, ModuleGroup } from '@/web/woke/modules'
import type { Anchor, WidgetMenu } from '@/web/overlay/widgets'
import { DOCK_LIST_NAMES, DOCK_NAMES } from '../dock/dock'
import { gameIcon, moduleIconForWidget } from '../ui/game-icons'

// Stored on the menu widget's own config. Older configs have neither field.
export interface TabBarConfig extends WidgetMenu {
  pinned?: number[]
  labels?: Record<number, string>
  // Moved to the rail layout (migrateToRail). Unset on older and new configs.
  rail?: boolean
  // Laid flat, in a row. Unset: standing up.
  railFlat?: boolean
  // Unset: the default size.
  railSize?: RailSize
  // Left by older versions, which had a "remove from bar" button. Every tool
  // is in the launcher now, so migrateToRail drops it.
  dismissed?: number[]
  // A fresh install's first tools on the rail, by type, until each is opened
  // (it becomes a real pin then). Nothing is placed or loaded before that.
  starterPins?: string[]
}

export type RailSize = 's' | 'm' | 'l' | 'xl' | 'xxl'
export const RAIL_SIZES: RailSize[] = ['s', 'm', 'l', 'xl', 'xxl']
export const RAIL_DEFAULT_SIZE: RailSize = 'xl'
export const RAIL_ZOOM: Record<RailSize, number> = { s: 0.82, m: 1, l: 1.25, xl: 1.55, xxl: 1.9 }

// One size up or down, staying at the ends.
export function stepRailSize (size: RailSize | undefined, dir: 1 | -1): RailSize {
  const i = RAIL_SIZES.indexOf(size ?? RAIL_DEFAULT_SIZE)
  return RAIL_SIZES[Math.max(0, Math.min(RAIL_SIZES.length - 1, i + dir))]
}

// A dragged pin dropped at `index` among the pins on show (before the one there,
// or last). Pins not on show, of switched-off modules, keep their places around it.
export function movePin (pinned: number[], shown: number[], id: number, index: number): number[] {
  const rest = shown.filter(x => x !== id)
  const from = shown.indexOf(id)
  // The index counts the dragged icon, still in the row.
  const at = from >= 0 && index > from ? index - 1 : index
  if (from < 0 || at === from) return pinned
  const out = pinned.filter(x => x !== id)
  const before = rest[at]
  const pos = before != null ? out.indexOf(before) : out.indexOf(rest[rest.length - 1]) + 1
  out.splice(pos, 0, id)
  return out
}

// Which way the rail should stand when dropped with the mouse here: near the top
// or bottom edge it lies flat, near a side it stands up. Near a corner, or away
// from the edges, it stays as it is (null).
export const RAIL_EDGE_PX = 48
export function railDropEdge (x: number, y: number, w: number, h: number): 'top' | 'bottom' | 'left' | 'right' | null {
  const near = (v: number, size: number) => v <= RAIL_EDGE_PX ? -1 : v >= size - RAIL_EDGE_PX ? 1 : 0
  const nx = near(x, w)
  const ny = near(y, h)
  if ((nx !== 0) === (ny !== 0)) return null
  if (ny !== 0) return ny < 0 ? 'top' : 'bottom'
  return nx < 0 ? 'left' : 'right'
}

// Pinned on the rail until the user picks their own in the launcher.
const DEFAULT_PIN_TYPES = ['woke-market-tracker', 'woke-boss-runs', 'woke-map-mods', 'woke-loot-filter']

// A fresh install's rail: the first of these that are switched on.
const STARTER_PIN_TYPES = [
  'woke-market-tracker', 'woke-map-mods', 'woke-atlas-strategies', 'woke-pob-builds', 'woke-trade',
  'woke-run-timer', 'woke-lab', 'woke-scarab-flip', 'woke-trade-searches', 'woke-regex-library', 'woke-challenges'
]
export const STARTER_PIN_COUNT = 5
export function pickStarterPins (isOn: (wmType: string) => boolean): string[] {
  return STARTER_PIN_TYPES.filter(isOn).slice(0, STARTER_PIN_COUNT)
}

// A window title that is only an icon ("{icon=fa-cog}"): settings and search.
export function parseWidgetTitle (wmTitle: string): { icon?: string, title: string } {
  const m = wmTitle.match(/^(?:\{icon=(?<icon>[^}]+)\}\s*)?(?<title>.*)$/)
  return { icon: m?.groups?.icon, title: m?.groups?.title ?? '' }
}

// Once per config: the bar becomes a short rail on the left edge, below the
// game's buffs. Icon-only tools stay on it, plus one of each default pin.
export function migrateToRail (
  config: TabBarConfig,
  widgets: Array<{ wmId: number, wmType: string, wmTitle: string }>
): void {
  if (config.rail) return
  const iconOnly = widgets.filter(w => {
    const { icon, title } = parseWidgetTitle(w.wmTitle)
    return !!icon && !title
  })
  const pins = DEFAULT_PIN_TYPES
    .map(type => widgets.find(w => w.wmType === type))
    .filter((w): w is typeof widgets[number] => !!w)
  config.pinned = [...iconOnly, ...pins].map(w => w.wmId)
  config.anchor = railAnchor()
  delete config.dismissed
  config.rail = true
}

export function railAnchor (): Anchor {
  return { pos: 'tl', x: 0, y: 10.5 }
}

// APT's own windows; toolkit modules use their module icon (modules.ts).
const APT_ICONS: Record<string, string> = {
  settings: 'fa-cog'
}

// APT's icon-only windows have no name of their own to show on hover.
export const ICON_TOOL_NAMES: Record<string, string> = {
  'settings': 'Settings',
  'item-search': 'Item search'
}

// The launcher's foot line: what the hovered tool does.
const APT_DESCRIPTIONS: Record<string, string> = {
  'settings': 'Every switch and hotkey the overlay has',
  'item-search': 'Find any item and its price'
}

export function toolDescription (wmType: string): string {
  return MODULES.find(m => m.widgetTypes.includes(wmType))?.description ?? APT_DESCRIPTIONS[wmType] ?? ''
}

// Tools with no module entry: Net worth while it's off (its code isn't
// loaded), and Ctrl+Space search. Same art as when they're on.
const TOOL_ICONS: Record<string, { item?: string, fa: string }> = {
  'woke-net-worth': { item: 'Mirror of Kalandra', fa: 'fa-scale-balanced' },
  'woke-search': { fa: 'fa-search' }
}

export function artFor (wmType: string): string | null {
  const mod = moduleIconForWidget(wmType)
  if (mod) return mod.art
  const item = TOOL_ICONS[wmType]?.item
  return item ? gameIcon(item) : null
}

export function iconFor (wmType: string): string {
  const mod = moduleIconForWidget(wmType)
  if (mod) return mod.fa.replace(/^fa[srb] /, '')
  return TOOL_ICONS[wmType]?.fa ?? APT_ICONS[wmType] ?? 'fa-window-maximize'
}

export type LauncherState = 'placed' | 'available' | 'off' | 'dock'

export interface LauncherEntry<T> {
  key: string
  wmType: string
  name: string
  icon: string
  art: string | null
  state: LauncherState
  tab: T | null
}

// Every tool for the launcher, in module order: each placed window, or one
// entry for a tool with none on the overlay.
export function launcherEntries<T extends { wmId: number, wmType: string, name: string, icon: string, art: string | null }> (
  specs: Array<{ type: string, name: string }>,
  tabs: T[],
  isOff: (wmType: string) => boolean,
  isDockOnly: (wmType: string) => boolean
): Array<LauncherEntry<T>> {
  const order = MODULES.flatMap(m => m.widgetTypes)
  const rank = (type: string) => {
    const i = order.indexOf(type)
    return i < 0 ? order.length : i
  }
  const sorted = [...specs].sort((a, b) => rank(a.type) - rank(b.type))
  const known = new Set(sorted.map(s => s.type))
  const placed = (tab: T): LauncherEntry<T> => ({
    key: `w${tab.wmId}`, wmType: tab.wmType, name: tab.name, icon: tab.icon, art: tab.art, state: 'placed', tab
  })
  const entries = sorted.flatMap((spec): Array<LauncherEntry<T>> => {
    const mine = tabs.filter(tab => tab.wmType === spec.type)
    if (mine.length) return mine.map(placed)
    return [{
      key: `t${spec.type}`,
      wmType: spec.type,
      name: spec.name,
      icon: iconFor(spec.type),
      art: artFor(spec.type),
      state: isOff(spec.type) ? 'off' : isDockOnly(spec.type) ? 'dock' : 'available',
      tab: null
    }]
  })
  return [...entries, ...tabs.filter(tab => !known.has(tab.wmType)).map(placed)]
}

/** What a tool goes by besides the name All tools shows for it. */
export interface OtherNames {
  own: string[]
  // Its page in Settings, where that holds several tools ("Market & flips").
  page?: string
}

/** Its names on the Settings switches and the Hotkeys page (one module name), on the
 * icon row, and of its page in Settings. `pages`: this game's, by the names shown. */
export function otherToolNames (wmType: string, pages: Array<{ name: string, widgets?: string[] }>): OtherNames {
  const mods = MODULES.filter(m => m.widgetTypes.includes(wmType))
  const page = pages.find(p => p.widgets?.includes(wmType))
  const alone = page?.widgets?.length === 1
  const own = [...mods.map(m => m.name), ...mods.map(m => DOCK_NAMES[m.id] ?? DOCK_LIST_NAMES[m.id]), alone ? page.name : undefined]
  return { own: [...new Set(own.filter((n): n is string => !!n))], page: alone ? undefined : page?.name }
}

/** The tools `q` (lower case) finds: by the name shown first, then by another name
 * of its own. A shared Settings page's name only counts when nothing else does, so
 * "market" doesn't list Soul cores. */
export function findTools<T extends { name: string }> (q: string, entries: T[], namesOf: (entry: T) => OtherNames): { shown: T[], other: T[] } {
  if (!q) return { shown: entries, other: [] }
  const has = (name: string | undefined) => !!name?.toLowerCase().includes(q)
  const shown = entries.filter(e => has(e.name))
  const rest = entries.filter(e => !shown.includes(e)).map(e => ({ e, names: namesOf(e) }))
  const own = rest.filter(r => r.names.own.some(has)).map(r => r.e)
  if (shown.length || own.length) return { shown, other: own }
  return { shown, other: rest.filter(r => has(r.names.page)).map(r => r.e) }
}

export interface ModuleGroupOf<T> {
  label: string
  items: T[]
}

// Every group, even an empty one, so a filtered launcher keeps its columns.
export function groupByModule<T extends { wmType: string }> (items: T[]): Array<ModuleGroupOf<T>> {
  const groupOf = new Map<string, ModuleGroup>()
  for (const m of MODULES) for (const t of m.widgetTypes) groupOf.set(t, m.group)
  // Net worth's module is listed only while its stash reader is on; its off row is still Economy.
  if (!groupOf.has('woke-net-worth')) groupOf.set('woke-net-worth', 'economy')
  const groups: Array<ModuleGroupOf<T>> = MODULE_GROUPS
    .filter(g => g.id !== 'apt')
    .map(g => ({ label: g.label, items: items.filter(i => groupOf.get(i.wmType) === g.id) }))
  groups.push({ label: 'Overlay', items: items.filter(i => !groupOf.has(i.wmType)) })
  return groups
}

// A tool's own page in Settings, under its name there (`typeName`: the
// registry's translated name). A dock-only tool's page is named apart.
const DOCK_ONLY_PAGES: Record<string, string> = { 'woke-campaign': 'Campaign & run timer' }
/** Whether a tool has no window, only its dock icon and its page in Settings. */
export const isDockOnly = (wmType: string) => wmType in DOCK_ONLY_PAGES
export function moduleSettingsPage (wmType: string, typeName: (wmType: string) => string): string {
  return DOCK_ONLY_PAGES[wmType] ?? typeName(wmType)
}
