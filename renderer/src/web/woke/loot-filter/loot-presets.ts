// Presets from before the Loot tab (Guy's pick, 2026-11-28: migrate them).
// While the Loot tab's rules are in the filter, maps are its business: a
// preset that works everywhere keeps to levelling (area level under 68).
import { defaultPresets, normalizePresets } from './presets'
import type { Presets } from './presets'
import { PRESET_TYPE } from './preset-rules'
import type { FilterDoc } from './parse'
import { LINE_MAX, LINE_MIN } from './currency-settings'
import { isPoe2Loot } from './loot-game'
import { inOrderOf, markOf, withMark, withoutPriceMode } from './timeline'

// The levelling side of the presets that work everywhere (6 sockets, vendor
// flasks): only under area level 68.
const LEVELLING = /^(sixsockets|vendorflasks)/
export function levellingOnly (doc: FilterDoc) {
  for (const b of doc.blocks) {
    if (b.type !== PRESET_TYPE || !LEVELLING.test(b.tier ?? '')) continue
    b.conditions = [...b.conditions, { key: 'AreaLevel', op: '<', count: null, values: ['68'] }]
    b.dirty = true
  }
}

// The first time the Loot tab is on, the covered presets' settings carry
// over (Guy's pick: "your old setting carries over the first time"): the
// cheap currency line, the low maps tier, and Hide R-G-B (R-G-B Off). Marked
// done in catMode (`rcmig` 2), like the recipes. A line or maps tier already
// moved off its default is yours and stays. The other recipes follow their
// reward's price (Guy 2026-11-28), so an untouched preset pins nothing; a
// carry-over from before (`rcmig` 1) that pinned R-G-B Small or 6 sockets Off
// from presets left at their defaults is undone once. `migratedPresets` is
// the same without writing, so a filter saved before the Loot tab is opened
// gets it too.
const LINE_DEFAULT = 0.2
const MIGRATED = 2
export function migratedPresets (p: Presets): Presets {
  const c = p.currency
  const mode = c.catMode as Record<string, unknown>
  if (!c.on || mode.rcmig === MIGRATED) return p
  const drop = (k: string, v: unknown) => mode.rcmig && mode[k] === v
  const next: Record<string, unknown> = Object.fromEntries(Object.entries(mode).filter(([k]) => !(k === 'rcrgb' && !p.hideRgb.on && drop(k, 1)) && !(k === 'rcsix' && !p.sixSockets.on && drop(k, 0))))
  next.rcmig = MIGRATED
  if (!mode.rcmig && p.hideRgb.on) next.rcrgb = 0
  return {
    ...p,
    currency: {
      ...c,
      line: !mode.rcmig && p.cheapCurrency.on && c.line === LINE_DEFAULT ? Math.min(LINE_MAX, Math.max(LINE_MIN, p.cheapCurrency.chaos)) : c.line,
      mapFrom: !mode.rcmig && p.lowMaps.on && c.mapFrom === 1 ? p.lowMaps.tier : c.mapFrom,
      catMode: next as typeof c.catMode
    }
  }
}
// `now` as the last save has it when only the mark differs, so opening the Loot
// tab for the first time doesn't read as an unsaved change. Not when the
// carry-over would move something in the copy without the mark: the filter is
// built from what it moves (compose.ts), so the two are different filters.
export function markedLikeSave (now: Presets, saved: Presets): Presets {
  const [a, b] = [markOf(now), markOf(saved)]
  if (a === b || (a !== MIGRATED && b !== MIGRATED)) return now
  const old = a === MIGRATED ? saved : now
  const bare = (p: Presets) => JSON.stringify(withMark(p, undefined))
  return bare(migratedPresets(old)) === bare(old) ? withMark(now, b) : now
}
// The parts of the last save an app update alone moved, as they are now: a gear
// weight (weight-settings.ts WEIGHTS_V), a base in Never, a switch with no
// control. Counted as a change, each left the filter "Unsaved", which holds back
// its price moves and the update's own write. Read both ways a saved copy is:
// loaded, and taken back (Discard).
type Part = [key: keyof Presets, was: unknown, now: unknown[]]
const movedParts = new WeakMap<Presets, { game: boolean, parts: Part[] }>()
const same = (a: unknown, b: unknown) => JSON.stringify(inOrderOf(b, a)) === JSON.stringify(b)
function movedBy (saved: Presets): Part[] {
  const kept = movedParts.get(saved)
  if (kept?.game === isPoe2Loot()) return kept.parts
  const was = withoutPriceMode(saved)
  const now = [{}, { restored: true }].map(o => dropOldSwitches(normalizePresets(was, o)))
  const parts = (Object.keys(was) as Array<keyof Presets>)
    .filter(k => k in now[0] && now.some(n => !same(n[k], was[k])))
    .map((k): Part => [k, was[k], now.map(n => n[k])])
  movedParts.set(saved, { game: isPoe2Loot(), parts })
  return parts
}
// `now` with those parts as the last save has them, when none of them changed
// since. All or none: a base in Never moved from one part to another, so taken
// out of Never each alone reads as one of the two.
export function movedLikeSave (now: Presets, saved: Presets): Presets {
  const parts = movedBy(saved)
  const untouched = [0, 1].some(i => parts.every(([k,, moved]) => same(now[k], moved[i])))
  return parts.length && untouched ? { ...now, ...Object.fromEntries(parts.map(([k, was]) => [k, was])) } : now
}
// Switches our own filter has no control for any more (an older version's, or
// another filter's): on, nobody could turn them off again. The build type and
// classes in `weapons` are set on Levelling; only its switch is gone.
const NO_CONTROL = ['quiet', 'beams', 'hideFlasks', 'sixSockets', 'vendorQuality', 'dust', 'hideGear', 'lowTiers', 'cheapCards', 'cheapUniques', 'cheapSplinters', 'weapons'] as const satisfies ReadonlyArray<keyof Presets>
// Puts them back as a new filter has them. Nothing to do the second time.
export function dropOldSwitches (p: Presets): Presets {
  const fresh = defaultPresets()
  p.weapons.on = fresh.weapons.on
  for (const k of NO_CONTROL) if (p[k].on !== fresh[k].on) Object.assign(p, { [k]: fresh[k] })
  return p
}
// Whether the last save had one of them on.
export const lostSwitch = (now: Presets, saved: Presets): boolean => NO_CONTROL.some(k => saved[k] && saved[k].on !== now[k].on)
export function migrateLootPresets (p: Presets) {
  const m = migratedPresets(p)
  if (m === p) return
  p.currency.line = m.currency.line
  p.currency.mapFrom = m.currency.mapFrom
  p.currency.catMode = m.currency.catMode
}
