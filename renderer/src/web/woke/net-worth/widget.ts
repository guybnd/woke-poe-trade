import type { ShortcutAction } from '@ipc/types'
import type { WidgetSpec } from '@/web/overlay/interfaces'
import type { Widget, Anchor } from '@/web/overlay/widgets'
import { hotkeyShortcuts, toolHotkeys } from '../shared/hotkey-def'
import type { GlanceShows } from './glance'
import type { RateWindow } from './play-time'
import type { PanelLayout } from './layout'
import type { SaleRange, SaleSort } from './sales'

export const NET_WORTH_TYPE = 'woke-net-worth'
export const NET_WORTH_MODULE = 'net-worth'
export const NET_WORTH_SPEC: WidgetSpec = { type: NET_WORTH_TYPE, instances: 'multi', trNameKey: 'Net worth' }

export interface NetWorthWidget extends Widget {
  anchor: Anchor
  hotkey: string | null
  // Adds the hovered item to the run going, as held outside the stash
  // (left out: RUN_HOLD_KEY; null: off).
  runHotkey?: string | null
  // Opens the window straight on the Listed tab (pending sales).
  listedHotkey?: string | null
  dockIcon: boolean
  // "Hide < N div" and "Hide < N c" in the item table, each on or off. Defaults
  // 1 div and 10 c, both off. On a row's total, not each.
  hideBelowDiv?: number
  hideDivOn?: boolean
  hideBelowChaos?: number
  hideChaosOn?: boolean
  // A target on the chart, with an ETA at the current rate (D6).
  goal?: { name: string, div: number } | null
  // The item table's Each and Total columns: divines (d) or chaos (c).
  tableUnits?: { each: 'd' | 'c', total: 'd' | 'c' }
  // The summary's details and the tab row, open or folded (H1, T1).
  detailsOpen?: boolean
  tabsOpen?: boolean
  // Sections switched off in the ⚙ flyout or Settings.
  hiddenSections?: Section[]
  // What the dock icon's number shows (glance.ts). The mouse wheel over the
  // icon steps through them.
  glanceShows?: GlanceShows
  // Per hour: the window picked (default the last hour).
  rateWindow?: RateWindow
  // The old "Leave out hideout" box unticked: read as the Per hour setting's
  // start until that is set (shared/rate-time.ts), and no longer written.
  rateWithHub?: boolean
  // Section sizes dragged under Details (layout.ts).
  layout?: PanelLayout
  // What the window shows: your stash (default) or your sales (pick C), and
  // the Sales view's range.
  view?: 'holdings' | 'sales' | 'listed' | 'runs'
  salesRange?: SaleRange
  // The Sales table's sort (default When, newest first).
  salesSort?: SaleSort
  // PoE 2's Sales-only window: totals in divines or chaos (pick B; default divines).
  salesUnit?: 'd' | 'c'
  // PoE 2 with stash sync on: the Stash (public tabs), Listed (their priced
  // items) or Sales view.
  poe2View?: 'stash' | 'listed' | 'sales'
  // PoE 2's Stash view: your own price for one (chaos) and the lines left
  // out, by league and line key (poe2-ledger.ts lineKey).
  poe2Prices?: Record<string, Record<string, number>>
  poe2Ignored?: Record<string, string[]>
  // A listing unsold this many days counts as stale (default 3).
  staleDays?: number
  // The stale listings when you last hid the icon's count: it comes back once
  // another one goes stale.
  staleHidden?: string[]
  // Listings refresh on entering your hideout, at most every 30 min (undefined: on).
  listedAuto?: boolean
  // Your Faustus listings count in the total (undefined: yes).
  countListed?: boolean
  // Your maps as columns behind the chart's line (pick D; undefined: off).
  chartMaps?: boolean
}

export type Section = 'chart' | 'perHour' | 'numbers' | 'moves' | 'changes' | 'sold' | 'where' | 'tabs'
export const SECTIONS: Array<{ id: Section, label: string }> = [
  { id: 'chart', label: 'Chart' },
  { id: 'perHour', label: 'Per hour' },
  { id: 'numbers', label: 'Numbers' },
  { id: 'moves', label: 'Price moves' },
  { id: 'changes', label: 'Since last refresh' },
  { id: 'sold', label: 'Sold' },
  { id: 'where', label: 'Where it is' },
  { id: 'tabs', label: 'Tab labels' }
]
export const sectionOn = (w: NetWorthWidget, id: Section) => !w.hiddenSections?.includes(id)
export function setSection (w: NetWorthWidget, id: Section, on: boolean) {
  const rest = (w.hiddenSections ?? []).filter(s => s !== id)
  w.hiddenSections = on ? rest : [...rest, id]
}

export const hideBelowOf = (w: NetWorthWidget) => typeof w.hideBelowDiv === 'number' && w.hideBelowDiv >= 0 ? w.hideBelowDiv : 1
export const hideBelowChaosOf = (w: NetWorthWidget) => typeof w.hideBelowChaos === 'number' && w.hideBelowChaos >= 0 ? w.hideBelowChaos : 10

// The value floor in chaos: the higher of the chips that are on (the divine one
// only with a rate), and which one that is.
export function valueFloor (w: NetWorthWidget, divine: number | null): { minChaos: number, limiting: 'div' | 'chaos' | null } {
  const div = w.hideDivOn && divine ? hideBelowOf(w) * divine : null
  const chaos = w.hideChaosOn ? hideBelowChaosOf(w) : null
  if (div == null && chaos == null) return { minChaos: 0, limiting: null }
  if (chaos == null || (div != null && div >= chaos)) return { minChaos: div!, limiting: 'div' }
  return { minChaos: chaos, limiting: 'chaos' }
}

// A scroll step on a chip's number: small steps low down, bigger ones higher.
export function nudgeHide (value: number, by: 1 | -1, chaos: boolean): number {
  // Going down from 20 steps by 1, as going up to it did.
  const at = by < 0 ? value - 1e-9 : value
  const step = chaos ? (at < 20 ? 1 : at < 100 ? 5 : 25) : (at < 2 ? 0.5 : 1)
  const next = Math.round((value + by * step) / step) * step
  return Math.max(0, Number(next.toFixed(2)))
}

export function hotkeyTarget (wmId: number): string {
  return `${NET_WORTH_TYPE}:${wmId}`
}

export function parseHotkeyTarget (target: string): number | null {
  const m = /^woke-net-worth:(\d+)$/.exec(target)
  return m ? Number(m[1]) : null
}

// The Listed hotkey's target: the window, opened on the Listed tab.
export function listedTarget (wmId: number): string {
  return `${NET_WORTH_TYPE}:${wmId}:listed`
}
export function parseListedTarget (target: string): number | null {
  const m = /^woke-net-worth:(\d+):listed$/.exec(target)
  return m ? Number(m[1]) : null
}

export const RUN_HOLD_TARGET = 'woke-net-worth-run-hold'
export const RUN_HOLD_KEY = 'Alt + H'
export const runHotkeyOf = (w: NetWorthWidget): string | null => w.runHotkey === undefined ? RUN_HOLD_KEY : w.runHotkey

// Its hotkeys, as hotkey-defs.ts has the other tools'. PoE 2's window (your
// sales only) has just its own: no Listed tab, no runs.
export const NET_WORTH_HOTKEYS = toolHotkeys<NetWorthWidget>('net-worth', [
  // The hotkey also gives the overlay focus, so you can click right away.
  { prop: 'hotkey', label: 'Net worth: show / hide', keepModKeys: true, action: w => ({ type: 'trigger-event', target: hotkeyTarget(w.wmId), focusOverlay: true }) },
  { prop: 'listedHotkey', label: 'Net worth: open your Faustus listings', games: ['poe1'], keepModKeys: true, action: w => ({ type: 'trigger-event', target: listedTarget(w.wmId), focusOverlay: true }) },
  // Strategy runs: the hovered item, held outside the stash (K1).
  { prop: 'runHotkey', unset: RUN_HOLD_KEY, label: 'Net worth: add the hovered item to the run going', games: ['poe1'], action: () => ({ type: 'copy-item', target: RUN_HOLD_TARGET }) }
])

// Registered by enable.ts while the stash reader is on.
export function netWorthShortcuts (widget: Widget): ShortcutAction[] {
  return hotkeyShortcuts(NET_WORTH_HOTKEYS.keys, widget, [widget], 'poe1')
}
export function netWorthShortcutsPoe2 (widget: Widget): ShortcutAction[] {
  return hotkeyShortcuts(NET_WORTH_HOTKEYS.keys, widget, [widget], 'poe2')
}

// What main reports about reading (main/src/woke/personal/stash-reader.ts).
export interface ReaderStatus {
  running: boolean
  progress: { done: number, total: number } | null
  league: string | null
  account: string | null
  lastReadAt: number | null
  waiting: number
  // Remove-only tabs, always left out.
  skipped?: number
  // Tabs listed (remove-only aside) and how many are chosen (tab picker).
  listed?: number
  chosen?: number
  error: { kind: 'signed-out' | 'rate-limited' | 'failed' | 'pick-tabs', message: string, retryAt?: number } | null
}

export interface AuthStatus {
  signedIn: boolean
  account: string | null
}
