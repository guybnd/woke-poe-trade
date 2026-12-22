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
import type { FilterBlock, FilterCondition, FilterDoc } from '../parse'
import { setRenamedAway } from '../step-pile'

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

// Each "contains" answer per list, worked out once: a filter asks the same
// few hundred texts across thousands of rules, each a scan of every name.
const containsSeen = new WeakMap<ReadonlySet<string>, Map<string, boolean>>()
function contains (set: ReadonlySet<string>, v: string): boolean {
  let seen = containsSeen.get(set)
  if (!seen) containsSeen.set(set, seen = new Map())
  let hit = seen.get(v)
  if (hit === undefined) {
    const text = v.toLowerCase()
    seen.set(v, hit = lowerNames(set).some(n => n.includes(text)))
  }
  return hit
}

const isExact = (op: string) => op === '==' || op === '!='
function has (key: string, op: string, v: string, names: FilterNames): boolean {
  const set = key === 'Class' ? names.classes : names.bases
  // "==" names one exactly; anything else finds names that contain the text.
  return SPECIAL(v) || (isExact(op) ? set.has(v) : contains(set, v))
}

// What to write for a name: itself, its new names, or nothing.
function namesNow (key: string, op: string, v: string, names: FilterNames): string[] {
  if (has(key, op, v, names)) return [v]
  const to = key === 'Class' ? SPLIT_CLASSES[v] ?? [] : v in names.renamed ? [names.renamed[v]] : []
  return to.filter(n => has(key, op, n, names))
}

// Whether the written filter can carry this exact name (as it is, or swapped);
// null when there's no list to say.
export function gameHasName (key: 'BaseType' | 'Class', value: string, names: FilterNames | null = filterNames.value): boolean | null {
  return names ? namesNow(key, '==', value, names).length > 0 : null
}

// A name a patch replaced (old to new in the list) and the game no longer has:
// "Rune of Acrobatics", which the trade site still lists beside its new name
// "Rune of Liberation". False with no list.
export const renamedAway = (base: string, names: FilterNames | null = filterNames.value): boolean =>
  !!names && base in names.renamed && !names.bases.has(base)

setRenamedAway(base => renamedAway(base))

// A base's name today, for an edit saved under an older one.
export const baseNow = (base: string, names: FilterNames | null = filterNames.value): string =>
  (names && namesNow('BaseType', '==', base, names)[0]) || base

// Too much gone is a bad list, not a patch: the filter is then left alone.
const MAX_GONE = 0.25

interface Fix { block: FilterBlock, conditions: FilterCondition[], off: boolean }

function plan (doc: FilterDoc, names: FilterNames | null): { fixes: Fix[], gone: string[] } {
  if (!names) return { fixes: [], gone: [] }
  const fixes: Fix[] = []
  const all = { BaseType: new Set<string>(), Class: new Set<string>() }
  const gone = { BaseType: new Set<string>(), Class: new Set<string>() }
  for (const block of doc.blocks) {
    if (block.disabled) continue
    let changed = false
    let off = false
    const conditions: FilterCondition[] = []
    for (const c of block.conditions) {
      if (c.key !== 'BaseType' && c.key !== 'Class') { conditions.push(c); continue }
      // A set, in first-seen order: PoE 2 lists run to hundreds of names.
      const kept = new Set<string>()
      for (const v of c.values) {
        const now = namesNow(c.key, c.op, v, names)
        all[c.key].add(v)
        if (!now.includes(v)) gone[c.key].add(v)
        for (const n of now) kept.add(n)
      }
      const values = [...kept]
      if (values.length === c.values.length && values.every((v, i) => v === c.values[i])) { conditions.push(c); continue }
      changed = true
      if (values.length) conditions.push({ ...c, values })
      // Nothing left to match: the rule can never take an item. A "not" list
      // with nothing in it is always true instead.
      else if (!c.op.startsWith('!')) { off = true; conditions.push(c) }
    }
    if (changed) fixes.push({ block, conditions, off })
  }
  for (const key of ['BaseType', 'Class'] as const) {
    if (gone[key].size > all[key].size * MAX_GONE) {
      console.warn(`[loot filter] ${gone[key].size} of ${all[key].size} ${key} names aren't in the game's list: left alone`)
      return { fixes: [], gone: [] }
    }
  }
  return { fixes, gone: [...gone.BaseType, ...gone.Class].sort() }
}

// The doc's live rules with only names the game has. Changes the doc's blocks
// (never their conditions, which can be shared); returns how many.
export function keepGameNames (doc: FilterDoc, names: FilterNames | null = filterNames.value): number {
  const { fixes } = plan(doc, names)
  for (const { block, conditions, off } of fixes) {
    block.dirty = true
    if (off) block.disabled = true
    else block.conditions = conditions
  }
  return fixes.length
}

// The names the pass takes out of this doc, as one text ('' for none).
export const droppedNames = (doc: FilterDoc, names: FilterNames | null = filterNames.value): string => plan(doc, names).gone.join('|')
