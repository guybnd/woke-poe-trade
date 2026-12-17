// The screen-scan tools share one key (Guy, 2026-12-17): Alt + V turns on
// whichever scan the game has, Expedition Solver in PoE 2 and Essence scan in
// PoE 1. They never run in the same game, so they don't clash, and seeding one
// doesn't count the other's keys as taken.
import { sortKeys } from '../loot-filter/hotkey-match'

export const SCAN_KEY = 'Alt + V'
export const SCAN_TYPES: readonly string[] = ['woke-essence-scan', 'woke-runeshape-scan']

const KEY_RE = /"((?:[A-Z][a-z]+ \+ )+\w+)"/g

// Every key the config uses, the scan tools' own left out.
export function keysTakenOutsideScans (config: { widgets: unknown[] }, extra: Array<string | null> = []): string[] {
  const rest = { ...config, widgets: config.widgets.filter(w => !SCAN_TYPES.includes((w as { wmType?: string }).wmType ?? '')) }
  const taken = [...JSON.stringify(rest).matchAll(KEY_RE)].map(m => m[1])
  for (const k of extra) if (k) taken.push(k)
  return taken
}

// A scan widget still on its old default key moves to the shared one, once,
// unless that key does something else already.
export function moveToScanKey (w: { hotkey: string | null, keyMoved?: boolean }, oldDefault: string, taken: string[]): void {
  if (w.keyMoved) return
  w.keyMoved = true
  if (w.hotkey !== oldDefault) return
  if (taken.some(k => sortKeys(k) === sortKeys(SCAN_KEY))) return
  w.hotkey = SCAN_KEY
}
