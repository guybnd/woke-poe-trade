// PoE 2: the explicit trade stats each kind of gear can carry (data/poe2/
// explicit-pools.json, built from the game's mods by mod id and stat hash,
// scripts/build-poe2-explicit-pools.mjs). "Add a mod" lists explicit and
// fractured lines outside the item's pool last, under "Not usually on this
// item" (Guy, 2026-12-22): nothing is hidden, a gap only moves a line down.
// Uniques keep the plain order: their mods are their own. A base that "Can
// roll Ring Modifiers" adds the Ring pool.
// PoE 1 has no file: the list is unchanged there.
import type { ItemCategory } from '@/parser'
import { dataFileUrl, onSharedDataChange } from '@/web/woke/app/live-data'
import { augmentClass, baseTags, type AugmentItem } from './augment-runes'

export interface ExplicitPoolsFile {
  v: number
  kinds: Record<string, { cls: string, tag: string, ids: number[] }>
}

let loading: Promise<ExplicitPoolsFile> | null = null
export const loadExplicitPools = () => (loading ??= fetch(dataFileUrl('poe2/explicit-pools.json'))
  .then(r => { if (!r.ok) throw new Error(`explicit-pools.json: ${r.status}`); return r.json() as Promise<ExplicitPoolsFile> })
  .catch(e => { loading = null; throw e }))
// New data downloaded: read the file again next time.
onSharedDataChange(() => { loading = null })

/**
 * The trade stat numbers this item's prefixes and suffixes can carry, or
 * undefined when the list keeps its plain order: a unique, gear the file has
 * no kind for, or no category.
 */
export function explicitPool (file: ExplicitPoolsFile, item: AugmentItem | ItemCategory | undefined): Set<number> | undefined {
  const it: AugmentItem = typeof item === 'object' ? item : { category: item }
  if (it.info?.namespace === 'UNIQUE') return undefined
  const cls = augmentClass(it.category)
  if (!cls) return undefined
  const kinds = Object.values(file.kinds).filter(k => k.cls === cls)
  if (!kinds.length) return undefined
  const tags = baseTags(it)
  // The kinds the base's tags pick; with no base to read, every kind of the class.
  const fit = tags ? kinds.filter(k => !k.tag || k.tag.split(',').every(t => tags.includes(t))) : kinds
  if (!fit.length) return undefined
  // "Can roll Ring Modifiers" (Grasping Mail): the named class's mods roll
  // too. A pool we can't name keeps the plain order.
  for (const m of (it.rawText ?? '').matchAll(CAN_ROLL)) {
    const name = m[1].toLowerCase()
    const more = Object.values(file.kinds).filter(k => k.cls.toLowerCase() === name || `${k.cls.toLowerCase()}s` === name)
    if (!more.length) return undefined
    fit.push(...more)
  }
  return new Set(fit.flatMap(k => k.ids))
}

// Case matters: a warping rune's "Can roll Soul modifiers (rune)" is a rune
// pool, already in every kind's pool.
const CAN_ROLL = /^Can roll (.+?) Modifiers\b/gm
