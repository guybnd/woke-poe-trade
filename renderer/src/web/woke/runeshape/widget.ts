// Runeshape scan (PoE 2): marks the gilded runes worth carrying in the
// Runeshape Combinations panel and rates Island Rumours in the Uncharted
// Waters panel. Ported from Guy's RuneTracker. Settings and the run's
// carried runes live on the widget.
import type { Widget, Anchor } from '@/web/overlay/widgets'
import { sortKeys } from '../loot-filter/hotkey-match'
import { SCAN_KEY, keysTakenOutsideScans } from '../shared/scan-key'

export const RUNESHAPE_SCAN_TYPE = 'woke-runeshape-scan'

export interface RuneshapeScanWidget extends Widget {
  anchor: Anchor
  // Turns the scan on and off.
  hotkey: string | null
  // Moved from the old default (Alt + U) to the shared scan key, once.
  // Moved to Alt + C / Alt + V once (2026-12-17). keyMoved: the first try,
  // which stopped on a scan's own Alt + C key.
  keyMoved?: boolean
  keysCV?: boolean
  // Marks the gilded rune under the mouse as carried this run (or unmarks it).
  carryHotkey: string | null
  // Forgets the carried runes: a new run.
  resetHotkey: string | null
  // Rune id to weight, for the ones changed from the shipped list.
  weights: Record<string, number>
  // Rune ids (or "glyph:<hash>" for unnamed ones) carried this run.
  carried: string[]
  // Glyphs you named: [hash, hue, rune id], for ones the reward can't name.
  glyphs: Array<[string, number, string]>
  // Price chips before each reward name.
  showPrices: boolean
  // Tier chips beside the Island Rumours.
  showRumours: boolean
  // Where the Combinations panel is, set by hand (fractions of the game
  // window); null: the built-in place for the resolution.
  area: { x: number, y: number, width: number, height: number } | null
}

export function runeshapeHotkeyTarget (wmId: number, what: 'scan' | 'carry' | 'reset'): string {
  return `woke-runeshape-${what}:${wmId}`
}

export function parseRuneshapeHotkeyTarget (target: string): { id: number, what: 'scan' | 'carry' | 'reset' } | null {
  const m = /^woke-runeshape-(scan|carry|reset):(\d+)$/.exec(target)
  return m ? { id: Number(m[2]), what: m[1] as 'scan' | 'carry' | 'reset' } : null
}

export function initRuneshapeScanWidget (w: RuneshapeScanWidget) {
  w.wmTitle = 'Expedition Solver'
  w.wmFlags = ['invisible-on-blur']
  w.anchor = { pos: 'tr', x: 98, y: 30 }
  w.hotkey = SCAN_KEY
  w.carryHotkey = 'Alt + G'
  w.resetHotkey = 'Ctrl + Alt + G'
  w.weights = {}
  w.carried = []
  w.glyphs = []
  w.showPrices = true
  w.showRumours = true
  w.area = null
}

// Seeded hidden with its keys, each dropped when already used (`taken`).
export function seedRuneshapeScanWidget (wmId: number, taken: string[] = []): RuneshapeScanWidget {
  const w = { wmId, wmType: RUNESHAPE_SCAN_TYPE, wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: [] } as unknown as RuneshapeScanWidget
  initRuneshapeScanWidget(w)
  w.keysCV = true
  const used = new Set(taken.map(sortKeys))
  if (w.hotkey && used.has(sortKeys(w.hotkey))) w.hotkey = null
  if (w.carryHotkey && used.has(sortKeys(w.carryHotkey))) w.carryHotkey = null
  if (w.resetHotkey && used.has(sortKeys(w.resetHotkey))) w.resetHotkey = null
  return w
}

// Puts a seeded widget on `config` when there's none. Returns whether it did.
export function addRuneshapeScanWidget<W extends object> (config: { widgets: W[] }, priceCheckKey: string | null): boolean {
  if (config.widgets.some(w => (w as unknown as Widget).wmType === RUNESHAPE_SCAN_TYPE)) return false
  const taken = keysTakenOutsideScans(config, [priceCheckKey])
  const wmId = Math.max(0, ...config.widgets.map(w => (w as unknown as Widget).wmId)) + 1
  config.widgets.push(seedRuneshapeScanWidget(wmId, taken) as unknown as W)
  return true
}

export function normalizeRuneshapeScanWidget (w: RuneshapeScanWidget) {
  if (!w.anchor) w.anchor = { pos: 'tr', x: 98, y: 30 }
  if (w.hotkey === undefined) w.hotkey = null
  if (w.carryHotkey === undefined) w.carryHotkey = null
  if (w.resetHotkey === undefined) w.resetHotkey = null
  if (!w.weights || typeof w.weights !== 'object' || Array.isArray(w.weights)) w.weights = {}
  if (!Array.isArray(w.carried)) w.carried = []
  // Only well-formed [hash, hue, rune id] entries: one bad entry would stop
  // the marks showing.
  w.glyphs = Array.isArray(w.glyphs)
    ? w.glyphs.filter(g => Array.isArray(g) && g.length === 3 && typeof g[0] === 'string' && typeof g[1] === 'number' && typeof g[2] === 'string')
    : []
  if (typeof w.showPrices !== 'boolean') w.showPrices = true
  if (typeof w.showRumours !== 'boolean') w.showRumours = true
  const a = w.area as Record<string, unknown> | null | undefined
  if (!a || !['x', 'y', 'width', 'height'].every(k => typeof a[k] === 'number' && Number.isFinite(a[k]))) w.area = null
}
