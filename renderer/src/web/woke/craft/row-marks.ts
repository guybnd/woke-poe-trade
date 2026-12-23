// What a row of the mod lists says besides its mod: why it can't roll, which
// rows it excludes, and its share as a bar. Pure, both games.
import { familyParts } from './pool'
import type { ModRow } from './rows'

/** Why a row can't roll now, for its lock: its group is on the item, the side is
 *  full, the item level is too low. null: it can. `full`: an essence-only row
 *  with no room and no essence that makes some itself. */
export function lockText (r: ModRow, full: boolean): string | null {
  if (r.state === 'blocked') return r.why ? `${r.badge}: ${r.why}` : r.badge
  return full ? `${r.gen === 'prefix' ? 'Prefixes' : 'Suffixes'} full: room opens if one is removed` : null
}

/** Which mark a row that can't roll shows: a full side shows its faded odds instead of a lock. */
export function lockMark (r: ModRow, full: boolean): ModRow['lock'] | null {
  const lock = r.state === 'blocked' ? r.lock ?? 'other' : full ? 'full' : null
  // No odds to fade (a currency's chances show, or an essence-only row): the lock stays.
  return lock === 'full' && r.open == null && !r.unknown ? 'other' : lock
}

/** Mods that exclude each other (one mod group), as Craft of Exile shows: each
 *  row's others on its side, by key. */
export function clashesOf (...sides: ModRow[][]): Record<string, string[]> {
  const out: Record<string, string[]> = {}
  for (const rows of sides) {
    const fam = rows.filter(r => r.family).map(r => ({ key: r.key, parts: familyParts(r.family!) }))
    for (const a of fam) {
      const others = fam.filter(b => b.key !== a.key && b.parts.some(p => a.parts.includes(p))).map(b => b.key)
      if (others.length) out[a.key] = others
    }
  }
  return out
}

/** The chance of the new mod landing on this side; null when it can't. */
export function sideChanceOf (rows: readonly ModRow[]): number | null {
  const p = rows.reduce((n, r) => n + (r.state === 'can' ? r.chance ?? 0 : 0), 0)
  return p > 0 ? p : null
}

/** A chance as a bar against the biggest of its list, at least `min` percent wide. */
export function barWidth (p: number | null, all: ReadonlyArray<number | null | undefined>, min = 0): string {
  const max = Math.max(0, ...all.map(x => x ?? 0))
  return p && max ? `${Math.max(min, Math.round(p / max * 100))}%` : '0%'
}
