// A death's waystone mods rated with PoE 2 Map mods' own ratings
// (map-mods/poe2). The check keeps each mod as a stat wording with "#"
// ("#% more Monster Life"). That is usually a line of the mod data as it
// stands, but the stat's first wording can differ from the waystone's ("Map
// contains # additional Abysses" for "Area contains ..."), so every wording of
// the stat is tried. A line the stat data couldn't read goes by its copied text.
import { STAT_BY_MATCH_STR } from '@/assets/data'
import { fillRoll } from '../../map-mods/rules'
import type { ModRating } from '../../map-mods/rules'
import { familyKey, modTemplate } from '../../map-mods/poe2/waystone-rules'
import type { WaystoneData, WaystoneFamily } from '../../map-mods/poe2/waystone-rules'
import type { ModLine } from '../death-log'

export interface RatedDeathMod {
  // One line, or a multi-line mod's lines joined by newlines.
  text: string
  // The family's rating key; null when no family has this line.
  key: string | null
  rating: ModRating
}

// Every family each data line belongs to (a line can be in a one-line mod
// and in a multi-line one).
function familyIndex (data: WaystoneData): Map<string, WaystoneFamily[]> {
  const idx = new Map<string, WaystoneFamily[]>()
  for (const f of data.waystone) {
    for (const l of f.lines) {
      const list = idx.get(l)
      if (!list) idx.set(l, [f])
      else if (!list.includes(f)) list.push(f)
    }
  }
  return idx
}

const cache = new WeakMap<WaystoneData, Map<string, WaystoneFamily[]>>()
function indexOf (data: WaystoneData) {
  let idx = cache.get(data)
  if (!idx) { idx = familyIndex(data); cache.set(data, idx) }
  return idx
}

// The wordings a kept mod may have in the data.
function wordingsOf (m: ModLine): string[] {
  const out = [m.matcher, modTemplate(fillRoll(m.matcher, m.roll))]
  const stat = STAT_BY_MATCH_STR(m.matcher)?.stat
  for (const s of stat?.matchers ?? []) out.push(s.string, modTemplate(s.string))
  return [...new Set(out.flatMap(w => w.split('\n')))]
}

// The mod as the waystone says it: the stat's wording the data knows, when
// the first one isn't ("Area contains 2 additional Abysses", not "Map ...").
function shownText (m: ModLine, idx: Map<string, WaystoneFamily[]>): string {
  if (idx.has(m.matcher)) return fillRoll(m.matcher, m.roll)
  const own = STAT_BY_MATCH_STR(m.matcher)?.stat.matchers
    .find(s => idx.has(s.string) && (s.string.match(/#/g)?.length ?? 0) <= 1)
  return fillRoll(own?.string ?? m.matcher, m.roll)
}

function familiesOf (wordings: string[], idx: Map<string, WaystoneFamily[]>): WaystoneFamily[] {
  const out: WaystoneFamily[] = []
  for (const w of wordings) for (const f of idx.get(w) ?? []) if (!out.includes(f)) out.push(f)
  return out
}

// PoE 1's row order (map-mods/rules.ts rateMods): Bad, Care, Want, unrated.
const RANK: Record<ModRating, number> = { deadly: 0, warn: 1, good: 2, ok: 3 }
const order = (r: ModRating) => RANK[r]

export function rateDeathMods (mods: readonly ModLine[], unknown: readonly string[], data: WaystoneData | null, ratings: Record<string, ModRating>): RatedDeathMod[] {
  const idx = data ? indexOf(data) : new Map<string, WaystoneFamily[]>()
  const rows = [
    ...mods.map(m => ({ text: shownText(m, idx), families: familiesOf(wordingsOf(m), idx) })),
    ...unknown.map(text => ({ text, families: familiesOf([modTemplate(text)], idx) }))
  ]
  // A family more than one line here points to (a multi-line mod) wins;
  // else the one-line mod over a multi-line one that shares the line.
  const hits = new Map<WaystoneFamily, number>()
  for (const r of rows) for (const f of r.families) hits.set(f, (hits.get(f) ?? 0) + 1)
  const out: RatedDeathMod[] = []
  const byKey = new Map<string, RatedDeathMod>()
  for (const r of rows) {
    const fam = [...r.families].sort((a, b) => ((hits.get(b)! > 1 ? 1 : 0) - (hits.get(a)! > 1 ? 1 : 0)) || a.lines.length - b.lines.length)[0]
    const key = fam ? familyKey(fam) : null
    const same = key ? byKey.get(key) : undefined
    // One row per mod: a multi-line mod's lines go together.
    if (same) { same.text += `\n${r.text}`; continue }
    const row = { text: r.text, key, rating: (key && ratings[key]) || 'ok' as ModRating }
    if (key) byKey.set(key, row)
    out.push(row)
  }
  // Worst first, as PoE 1's rows.
  return out.map((r, i) => ({ r, i })).sort((a, b) => order(a.r.rating) - order(b.r.rating) || a.i - b.i).map(x => x.r)
}
