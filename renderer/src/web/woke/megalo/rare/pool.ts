// The Rare jewels tab's mod list: every prefix and suffix the game's rare
// jewels roll, one row per mod (its tiers merged into one range), with the
// jewels that roll it and its tags. Both games' files have Craft's shape
// (craft/pool.ts CraftModFile): PoE 1's public/data/jewel-mods.json
// (scripts/build-jewel-mods.mjs), PoE 2's jewels in poe2/mod-tiers.json.
// No app imports: the tests load it alone.
import { META_TAG, tagsOf } from './tags'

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
  // desecrated: [gen, family, level, text, name, tier, tiers], PoE 2's Abyss
  // mods a jewel reveals (empty in PoE 1's file).
  classes: Record<string, { mods: Array<[number, number, number, number, number, ...unknown[]]>, desecrated?: Array<[number, number, number, number, number, ...unknown[]]> }>
}

// PoE 2's Liquid Emotions (public/data/poe2/emotions.json, the fields read
// here; craft/poe2/emotions.ts has the whole shape): each adds one crafted
// mod, by jewel colour. Basic emotions go on basic jewels, Ancient ones on
// Time-Lost jewels.
export interface JewelEmotionFile {
  emotions: Array<{ name: string, timeLost: boolean, adds: Partial<Record<string, Array<[number, string, string, string?]>>> }>
}

// Where a row's mod comes from: a normal roll, a revealed desecrated (Abyss)
// mod, or a crafted mod a Liquid Emotion instils. Each is its own trade stat
// (explicit, desecrated, crafted), so each is its own row.
export type RareSource = 'roll' | 'desecrated' | 'instilled'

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
  source: RareSource
  // Instilled: the emotions that add it ("Potent Liquid Ferocity").
  emotions?: string[]
}

const NUM = /\((-?[\d.]+)-(-?[\d.]+)\)|(-?\d+(?:\.\d+)?)/g

// Its first two numbers are one damage range: "(1-5) to (3-7)".
const PAIR = /^[^\d(]*\(?[\d.-]+\)? to \(?[\d.-]+\)? /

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

/** The pool's rows, prefixes first, in the file's order: normal rolls, then
 *  desecrated mods, then the mods Liquid Emotions instil (PoE 2; pass the
 *  emotion file to list those). */
export function rareMods (file: JewelModFile, pool: RarePool, emotions?: JewelEmotionFile | null): RareMod[] {
  const rows = new Map<string, { gen: Gen, source: RareSource, texts: string[], kinds: Set<string>, emotions: Set<string> }>()
  const add = (gen: Gen, source: RareSource, text: string | undefined, kind: string, emotion?: string) => {
    if (!text) return
    const key = `${gen}|${wording(text)}${source === 'roll' ? '' : `|${source}`}`
    let row = rows.get(key)
    if (!row) { row = { gen, source, texts: [], kinds: new Set(), emotions: new Set() }; rows.set(key, row) }
    row.texts.push(text)
    row.kinds.add(kind)
    if (emotion) row.emotions.add(emotion)
  }
  const genOf = (g: number): Gen => g === 1 ? 'prefix' : 'suffix'
  for (const c of pool.cols) {
    for (const m of file.classes[c.kind]?.mods ?? []) add(genOf(m[0]), 'roll', file.texts[m[3]], c.kind)
  }
  for (const c of pool.cols) {
    for (const m of file.classes[c.kind]?.desecrated ?? []) add(genOf(m[0]), 'desecrated', file.texts[m[3]], c.kind)
  }
  for (const c of pool.cols) {
    // "Time-Lost_Ruby" takes the Ancient emotions' Ruby mods.
    const timeLost = c.kind.startsWith('Time-Lost_')
    const colour = c.kind.replace(/^Time-Lost_/, '')
    for (const e of emotions?.emotions ?? []) {
      if (e.timeLost !== timeLost) continue
      for (const a of e.adds[colour] ?? []) add(genOf(a[0]), 'instilled', a[2], c.kind, e.name)
    }
  }
  const out: RareMod[] = []
  for (const [key, r] of rows) {
    const text = mergeTiers(r.texts)
    // "Adds # to #", "# to # Added", "Minions deal # to #": the trade site's
    // value is the average of the two.
    const nums = ranges(text)
    const first: [number, number] | undefined = PAIR.test(text) && nums.length >= 2 ? [(nums[0][0] + nums[1][0]) / 2, (nums[0][1] + nums[1][1]) / 2] : nums[0]
    out.push({
      key,
      gen: r.gen,
      text,
      lo: first ? Math.min(...first) : null,
      hi: first ? Math.max(...first) : null,
      tags: tagsOf(text),
      kinds: pool.cols.map(c => c.kind).filter(k => r.kinds.has(k)),
      source: r.source,
      ...(r.emotions.size ? { emotions: [...r.emotions] } : {})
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
  return mods.filter(m => m.tags.includes(META_TAG) || m.tags.some(t => want.has(t)))
}
