// The names the game itself has for item bases and classes, read from its
// files (data/poe2/filter-names.json, scripts/build-poe2-filter-names.mjs),
// and the safety pass that uses them: PoE 2 refuses a whole filter that names
// a base or class it doesn't know, so a game patch that renames or drops one
// breaks NeverSink's filter until NeverSink updates. When the app writes the
// filter, names the game no longer has are swapped for the new ones, or left
// out. With no list yet (the file ships empty until the data run fills it)
// nothing changes.
import { shallowRef } from 'vue'
import { isPoe2Data } from '@/assets/data'
import { dataFileUrl, onSharedDataChange } from '@/web/woke/app/live-data'
import type { FilterCondition, FilterDoc } from '../parse'

export interface FilterNamesFile {
  // The game version the names were read from; null before any were.
  version: string | null
  bases: string[]
  classes: string[]
  // Base names a patch changed: old to new.
  renamed: Record<string, string>
}

export interface FilterNames {
  bases: ReadonlySet<string>
  classes: ReadonlySet<string>
  renamed: Readonly<Record<string, string>>
}

// 1.0 split Shields into three classes (GGG's 1.0.0 patch notes).
const SPLIT_CLASSES: Record<string, string[]> = { Shields: ['Tower Shields', 'Crest Shields', 'Targes'] }

// A list this short is a broken file: PoE 2 has thousands of bases.
const MIN_BASES = 500
const MIN_CLASSES = 20

export const filterNames = shallowRef<FilterNames | null>(null)

const strings = (v: unknown): string[] => Array.isArray(v) ? v.filter((x): x is string => typeof x === 'string' && x !== '') : []

export function readFilterNames (raw: unknown): FilterNames | null {
  const f = raw as Partial<FilterNamesFile> | null
  if (!f || typeof f !== 'object' || typeof f.version !== 'string') return null
  const bases = strings(f.bases)
  const classes = strings(f.classes)
  if (bases.length < MIN_BASES || classes.length < MIN_CLASSES) return null
  const renamed: Record<string, string> = {}
  for (const [from, to] of Object.entries(f.renamed ?? {})) if (typeof to === 'string') renamed[from] = to
  return { bases: new Set(bases), classes: new Set(classes), renamed }
}

let loading: Promise<void> | null = null
// Never rejects: without the list the filter is written as it always was.
export function loadFilterNames (): Promise<void> {
  if (!isPoe2Data()) return Promise.resolve()
  loading ??= fetch(dataFileUrl('poe2/filter-names.json'))
    .then(async r => {
      if (!r.ok) throw new Error(`filter-names.json: HTTP ${r.status}`)
      filterNames.value = readFilterNames(await r.json())
    })
    .catch(e => { loading = null; console.warn('[loot filter] PoE 2 names', e) })
  return loading
}

onSharedDataChange(() => {
  const was = loading != null
  loading = null
  if (was) loadFilterNames().catch(() => {})
})

// Names the filter reads its own way, whatever the base table calls them:
// "Waystone (Tier 15)", "Thaumaturgic Flux (Level 3)", gold.
const SPECIAL = (name: string) => name === 'Gold' || /\((Tier|Level) \d+\)$/.test(name)

// Lower-case names for the "contains" conditions, worked out once per list.
const lowered = new WeakMap<ReadonlySet<string>, string[]>()
function lowerNames (set: ReadonlySet<string>): string[] {
  let out = lowered.get(set)
  if (!out) { out = [...set].map(n => n.toLowerCase()); lowered.set(set, out) }
  return out
}

function fixValues (c: FilterCondition, names: FilterNames): string[] {
  const set = c.key === 'Class' ? names.classes : names.bases
  // "==" names one exactly; anything else finds names that contain the text.
  const exact = c.op === '==' || c.op === '!='
  const known = (v: string) => SPECIAL(v) || (exact ? set.has(v) : lowerNames(set).some(n => n.includes(v.toLowerCase())))
  const out: string[] = []
  for (const v of c.values) {
    const to = known(v)
      ? [v]
      : c.key === 'Class'
        ? (SPLIT_CLASSES[v] ?? []).filter(known)
        : [names.renamed[v]].filter(n => n != null && known(n))
    for (const n of to) if (!out.includes(n)) out.push(n)
  }
  return out
}

// Too much gone is a bad list, not a patch: the filter is then left alone.
const MAX_GONE = 0.25

// The doc's live rules with only names the game has. Changes `doc`; returns
// how many rules it changed.
export function keepGameNames (doc: FilterDoc, names: FilterNames | null = filterNames.value): number {
  if (!names) return 0
  const fixes: Array<() => void> = []
  const all = { BaseType: new Set<string>(), Class: new Set<string>() }
  const gone = { BaseType: new Set<string>(), Class: new Set<string>() }
  for (const b of doc.blocks) {
    if (b.disabled) continue
    const next: Array<[FilterCondition, string[]]> = []
    for (const c of b.conditions) {
      if (c.key !== 'BaseType' && c.key !== 'Class') continue
      const values = fixValues(c, names)
      for (const v of c.values) {
        all[c.key].add(v)
        if (!values.includes(v)) gone[c.key].add(v)
      }
      if (values.length !== c.values.length || values.some((v, i) => v !== c.values[i])) next.push([c, values])
    }
    if (!next.length) continue
    fixes.push(() => {
      b.dirty = true
      for (const [c, values] of next) {
        c.values = values
        if (values.length) continue
        // Nothing left to match: the rule can never take an item. A "not"
        // list with nothing in it is always true instead.
        if (c.op.startsWith('!')) b.conditions = b.conditions.filter(x => x !== c)
        else b.disabled = true
      }
    })
  }
  for (const key of ['BaseType', 'Class'] as const) {
    if (gone[key].size > all[key].size * MAX_GONE) {
      console.warn(`[loot filter] ${gone[key].size} of ${all[key].size} ${key} names aren't in the game's list: left alone`)
      return 0
    }
  }
  for (const fix of fixes) fix()
  return fixes.length
}
