// The Rare jewels tab's mod list: every prefix and suffix the game's rare
// jewels roll, one row per mod (its tiers merged into one range), with the
// jewels that roll it and its tags. Both games' files have Craft's shape
// (craft/pool.ts CraftModFile): PoE 1's public/data/jewel-mods.json
// (scripts/build-jewel-mods.mjs), PoE 2's jewels in poe2/mod-tiers.json.
// No app imports: the tests load it alone.
import { tagsOf } from './tags'

export type RareGame = 'poe1' | 'poe2'
// Each game has two pools: its plain jewels and its other kind
// (PoE 2's Time-Lost jewels, PoE 1's Abyss jewels).
export type RarePoolId = 'jewels' | 'alt'
export type Gen = 'prefix' | 'suffix'

export interface JewelCol {
  // The file's class key ("Ruby", "Crimson_Jewel").
  kind: string
  // Column heading and item tooltip name: the base ("Ruby", "Crimson Jewel").
  base: string
  short: string
  colour: string
}

export interface RarePool {
  label: string
  cols: readonly JewelCol[]
  category: string
  // A base that rolls every column too (PoE 2 Diamond): the search never names one base.
  alsoRolls?: string
}

const col = (kind: string, base: string, short: string, colour: string): JewelCol => ({ kind, base, short, colour })
const RED = '#d2483a'
const GREEN = '#49b35a'
const BLUE = '#4a7fe0'

export const POOLS: Record<RareGame, Record<RarePoolId, RarePool>> = {
  poe2: {
    // Diamond rolls the Ruby, Emerald and Sapphire pools together.
    jewels: { label: 'Jewels', category: 'jewel', alsoRolls: 'Diamond', cols: [col('Ruby', 'Ruby', 'Ruby', RED), col('Emerald', 'Emerald', 'Emerald', GREEN), col('Sapphire', 'Sapphire', 'Sapphire', BLUE)] },
    alt: { label: 'Time-Lost', category: 'jewel', cols: [col('Time-Lost_Ruby', 'Time-Lost Ruby', 'Ruby', RED), col('Time-Lost_Emerald', 'Time-Lost Emerald', 'Emerald', GREEN), col('Time-Lost_Sapphire', 'Time-Lost Sapphire', 'Sapphire', BLUE)] }
  },
  poe1: {
    jewels: { label: 'Jewels', category: 'jewel.base', cols: [col('Crimson_Jewel', 'Crimson Jewel', 'Crimson', RED), col('Viridian_Jewel', 'Viridian Jewel', 'Viridian', GREEN), col('Cobalt_Jewel', 'Cobalt Jewel', 'Cobalt', BLUE)] },
    alt: { label: 'Abyss', category: 'jewel.abyss', cols: [col('Murderous_Eye_Jewel', 'Murderous Eye Jewel', 'Murderous', RED), col('Searching_Eye_Jewel', 'Searching Eye Jewel', 'Searching', GREEN), col('Hypnotic_Eye_Jewel', 'Hypnotic Eye Jewel', 'Hypnotic', BLUE), col('Ghastly_Eye_Jewel', 'Ghastly Eye Jewel', 'Ghastly', '#b9b3c9')] }
  }
}

export const POOL_FILES: Record<RareGame, string> = { poe1: 'jewel-mods.json', poe2: 'poe2/mod-tiers.json' }

// The file shape (craft/pool.ts CraftModFile, the fields read here).
export interface JewelModFile {
  texts: string[]
  words: string[]
  classes: Record<string, { mods: Array<[number, number, number, number, number, ...unknown[]]> }>
}

export interface RareMod {
  // Side and wording without numbers: stays the same across patches, so a
  // saved filter keeps its ticks.
  key: string
  gen: Gen
  // Every tier's range in one: "(5-15)% increased Fire Damage".
  text: string
  // The first number's lowest and highest roll, for the Min box.
  lo: number | null
  hi: number | null
  tags: string[]
  // The columns (kinds) that roll it.
  kinds: string[]
}

const NUM = /\((-?[\d.]+)-(-?[\d.]+)\)|(-?\d+(?:\.\d+)?)/g

/** "+(76-95) to Armour" -> "# to Armour" (as craft/pool.ts template). */
export function wording (text: string): string {
  return text.replace(/\+?\(-?[\d.]+--?[\d.]+\)|[+-]?\d+(?:\.\d+)?/g, '#')
}

function ranges (text: string): Array<[number, number]> {
  return [...text.matchAll(NUM)].map(m => m[3] != null ? [Number(m[3]), Number(m[3])] : [Number(m[1]), Number(m[2])])
}

/** One text with every tier's numbers merged: the lowest low and highest high
 *  at each place. Texts must share one wording. */
export function mergeTiers (texts: readonly string[]): string {
  const all = texts.map(ranges)
  const merged = all[0].map((_, i) => {
    const lo = Math.min(...all.map(r => Math.min(r[i]?.[0] ?? Infinity, r[i]?.[1] ?? Infinity)))
    const hi = Math.max(...all.map(r => Math.max(r[i]?.[0] ?? -Infinity, r[i]?.[1] ?? -Infinity)))
    return [lo, hi] as const
  })
  let i = 0
  return texts[0].replace(NUM, () => {
    const [lo, hi] = merged[i++]
    return lo === hi ? String(lo) : `(${lo}-${hi})`
  })
}

/** The pool's rows, prefixes first, in the file's order. */
export function rareMods (file: JewelModFile, pool: RarePool): RareMod[] {
  const rows = new Map<string, { gen: Gen, texts: string[], kinds: Set<string> }>()
  for (const c of pool.cols) {
    for (const m of file.classes[c.kind]?.mods ?? []) {
      const gen: Gen = m[0] === 1 ? 'prefix' : 'suffix'
      const text = file.texts[m[3]]
      if (!text) continue
      const key = `${gen}|${wording(text)}`
      let row = rows.get(key)
      if (!row) { row = { gen, texts: [], kinds: new Set() }; rows.set(key, row) }
      row.texts.push(text)
      row.kinds.add(c.kind)
    }
  }
  const out: RareMod[] = []
  for (const [key, r] of rows) {
    const text = mergeTiers(r.texts)
    // "Adds # to #": the trade site's value is the average of the two.
    const nums = ranges(text)
    const first: [number, number] | undefined = /^Adds \S+ to \S+ /.test(text) && nums.length >= 2 ? [(nums[0][0] + nums[1][0]) / 2, (nums[0][1] + nums[1][1]) / 2] : nums[0]
    out.push({
      key,
      gen: r.gen,
      text,
      lo: first ? Math.min(...first) : null,
      hi: first ? Math.max(...first) : null,
      tags: tagsOf(text),
      kinds: pool.cols.map(c => c.kind).filter(k => r.kinds.has(k))
    })
  }
  return out.sort((a, b) => (a.gen === b.gen ? 0 : a.gen === 'prefix' ? -1 : 1))
}

/** How many rows each tag lights. */
export function tagCounts (mods: readonly RareMod[]): Map<string, number> {
  const out = new Map<string, number>()
  for (const m of mods) for (const t of m.tags) out.set(t, (out.get(t) ?? 0) + 1)
  return out
}

/** Words typed in the search: every word in the mod's text, any order, case
 *  ignored ("crit multi" finds "Critical Strike Multiplier"). */
export function searchWords (query: string): string[] {
  return query.toLowerCase().split(/\s+/).filter(Boolean)
}
export function textMatches (text: string, words: readonly string[]): boolean {
  const t = text.toLowerCase()
  return words.every(w => t.includes(w))
}

/** Rows with any of these tags; every row when none are picked. */
export function shownMods (mods: readonly RareMod[], tags: readonly string[]): RareMod[] {
  if (!tags.length) return [...mods]
  const want = new Set(tags)
  return mods.filter(m => m.tags.some(t => want.has(t)))
}
