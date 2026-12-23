// The screen-scan tools share one key (Guy, 2026-12-17): Alt + V turns on
// whichever scan the game has, Expedition Solver in PoE 2 and Essence scan in
// PoE 1. They never run in the same game, so they don't clash, and seeding one
// doesn't count the other's keys as taken.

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
