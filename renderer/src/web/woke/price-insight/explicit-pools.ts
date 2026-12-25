// PoE 2: the explicit trade stats each kind of gear can carry (data/poe2/
// explicit-pools.json plus the Bloodvial mods of forgemarks.json, built from the game's mods by mod id and stat hash,
// scripts/build-poe2-explicit-pools.mjs). "Add a mod" lists explicit and
// fractured lines outside the item's pool last, under "Not usually on this
// item": nothing is hidden, a gap only moves a line down. Uniques keep the
// plain order: their mods are their own. A base that "Can roll Ring
// Modifiers" adds the Ring pool. PoE 1 has no file: the list is unchanged
// there.
import type { ItemCategory } from '@/parser'
import { liveJson } from '@/web/woke/app/live-json'
import { statKey, type AddEntry } from './add-mod-search'
import { augmentClass, baseTags, type AugmentItem } from './augment-runes'

export interface ExplicitPoolsFile {
  v: number
  kinds: Record<string, { cls: string, tag: string, ids: number[] }>
}

export const loadExplicitPools = liveJson<ExplicitPoolsFile>('poe2/explicit-pools.json').load

/** Each kind's Bloodforged suffixes, which a Bloodvial puts on it (data/poe2/forgemarks.json, same kinds). */
export interface ForgedMods { blood: Record<string, ReadonlyArray<{ text: string }>> }
export const loadForgedMods = liveJson<ForgedMods>('poe2/forgemarks.json').load

// Line breaks aside: a mod can break in another place in the stats data.
const lineKey = (text: string) => statKey(text).replace(/\s+/g, ' ')
// "Legacy of (Amethyst-Topaz)" is the stat "Legacy of #".
const CHOICE_RANGE = /\([A-Z][^()]*-[A-Z][^()]*\)/g

/**
 * The pools with the Bloodvial mods in them, matched to `index`'s stats by their
 * words: explicit-pools.json is built from what rolls, and these don't.
 */
export function withForged (file: ExplicitPoolsFile, forged: ForgedMods, index: readonly AddEntry[]): ExplicitPoolsFile {
  // Every search box asks, on its first letter: worked out once for the same data.
  if (made?.file !== file || made.forged !== forged || made.index !== index) made = { file, forged, index, out: addForged(file, forged, index) }
  return made.out
}
let made: { file: ExplicitPoolsFile, forged: ForgedMods, index: readonly AddEntry[], out: ExplicitPoolsFile } | undefined

function addForged (file: ExplicitPoolsFile, forged: ForgedMods, index: readonly AddEntry[]): ExplicitPoolsFile {
  const byLine = new Map<string, Set<number>>()
  const put = (line: string, ids: readonly string[] | undefined) => {
    const key = lineKey(line)
    if (!byLine.has(key)) byLine.set(key, new Set())
    for (const id of ids ?? []) byLine.get(key)!.add(Number(id.slice(id.lastIndexOf('_') + 1)))
  }
  for (const e of index) {
    if (e.option) put(e.option.of, e.ids.explicit)
    else if (e.ids.explicit) for (const line of e.lines) put(line, e.ids.explicit)
  }
  const kinds: ExplicitPoolsFile['kinds'] = {}
  for (const [kind, k] of Object.entries(file.kinds)) {
    const more = (forged.blood[kind] ?? []).flatMap(({ text }) => {
      const whole = text.replace(CHOICE_RANGE, '#')
      const found = byLine.get(lineKey(whole))
      return found ? [...found] : whole.split('\n').flatMap(line => [...byLine.get(lineKey(line)) ?? []])
    })
    kinds[kind] = more.length ? { ...k, ids: [...new Set([...k.ids, ...more])] } : k
  }
  return { ...file, kinds }
}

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
