// The price check's folding sections (Guy 2026-12-15): item numbers, a granted
// skill and socketed runes start folded; mods start open. Each can be folded or
// opened by its heading, and that is remembered on this PC between searches.
// A section with a row ticked when the item loads opens anyway: what the price
// check picked for you (an extra socket, a skill at level 19+) is never hidden.
import { ref, watch } from 'vue'
import { FilterTag, type FilterOrGroup } from './interfaces'

export type FoldKey = 'item' | 'skill' | 'rune' | 'mods'

export const FOLD_LABEL: Record<FoldKey, string> = {
  item: 'Item',
  skill: 'Grants skill',
  rune: 'Runes',
  mods: 'Mods'
}

const DEFAULT_FOLDED: Record<FoldKey, boolean> = { item: true, skill: true, rune: true, mods: false }
const KEY = 'woke-pc-folds'

function load (): Record<FoldKey, boolean> {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? '{}') as Partial<Record<FoldKey, boolean>>
    return { ...DEFAULT_FOLDED, ...saved }
  } catch { return { ...DEFAULT_FOLDED } }
}

/** Which sections the player left folded. */
export const folded = ref(load())

watch(folded, v => {
  try { localStorage.setItem(KEY, JSON.stringify(v)) } catch {}
}, { deep: true })

export function foldOf (s: FilterOrGroup): FoldKey {
  if (s.group) return 'mods'
  if (s.fold) return s.fold
  return s.tag === FilterTag.Property ? 'item' : 'mods'
}

/** The sections with a row ticked: open whatever was left folded. */
export function autoOpen (stats: readonly FilterOrGroup[]): Set<FoldKey> {
  const out = new Set<FoldKey>()
  for (const s of stats) {
    if (s.group ? !s.meta.disabled : !s.disabled) out.add(foldOf(s))
  }
  return out
}
