// Liquid Emotions on PoE 2 jewels (Guy, 18 Dec, pick A2: a list under the
// card). Each one removes a random modifier from a rare jewel and adds one
// crafted modifier, which depends on the jewel: Ruby, Emerald, Sapphire or
// Diamond. Basic emotions go on basic jewels, Ancient ones on Time-Lost jewels.
// public/data/poe2/emotions.json (scripts/build-poe2-emotions.mjs) is the
// game's LiquidEmotionOutcomes table. Pure.
import { template, type CraftMod, type EssenceMod, type Gen, type ModPool } from '../pool'

export type JewelColour = 'Ruby' | 'Emerald' | 'Sapphire' | 'Diamond'

export interface EmotionFile {
  v: number
  source: string
  built: string
  // adds[colour]: [gen (1 prefix, 2 suffix), mod name, text, the game's families joined by "+"];
  // two entries: one or the other.
  emotions: Array<{ name: string, timeLost: boolean, adds: Partial<Record<JewelColour, Array<[number, string, string, string?]>>> }>
}

/** One emotion as the list shows it for this jewel. */
export interface EmotionRow {
  name: string
  // Diluted, Liquid, Concentrated, Potent: the list's groups, weakest first.
  grade: string
  // What it adds here: one mod, or two it picks between. Empty: nothing on this colour.
  adds: EssenceMod[]
}

export const GRADES = ['Diluted', 'Liquid', 'Concentrated', 'Potent']
export const gradeOf = (name: string) => /(Diluted|Concentrated|Potent) Liquid/.exec(name)?.[1] ?? 'Liquid'

/** A PoE 2 jewel's colour, and whether it's Time-Lost, from its kind ("Time-Lost_Ruby"). */
export function jewelOf (kind: string | null): { colour: JewelColour, timeLost: boolean } | null {
  const m = /^(Time-Lost_)?(Ruby|Emerald|Sapphire|Diamond)$/.exec(kind ?? '')
  return m ? { colour: m[2] as JewelColour, timeLost: !!m[1] } : null
}

// "+1 Suffix Modifier allowed": the room it gives.
const slotsOf = (text: string): Partial<Record<Gen, number>> | undefined => {
  const m = /^\+1 (Prefix|Suffix) Modifier allowed$/.exec(text)
  return m ? { [m[1] === 'Prefix' ? 'prefix' : 'suffix']: 1 } : undefined
}

/** Every emotion this jewel takes (basic or Ancient), grouped by grade. */
export function emotionRows (file: EmotionFile, kind: string | null, pool: ModPool | null): EmotionRow[] {
  const j = jewelOf(kind)
  if (!j) return []
  // The mod's family, from the jewel's own list: one of a family per item.
  const families = new Map<string, string>((pool?.mods ?? []).map((m: CraftMod) => [`${m.gen}|${template(m.text)}`, m.family]))
  const rows = file.emotions.filter(e => e.timeLost === j.timeLost).map(e => {
    const list = e.adds[j.colour] ?? []
    // Potent Liquid Contempt's mod is fractured as well as crafted (its own text).
    const fractured = /Liquid Contempt$/.test(e.name)
    const adds = list.map(([g, name, text, family]): EssenceMod => {
      const gen: Gen = g === 1 ? 'prefix' : 'suffix'
      // The game's own family; else the jewel's mod of that text; else one of its own.
      const own = family || families.get(`${gen}|${template(text)}`) || `Emotion: ${e.name}|${j.colour}|${gen}`
      return { essence: e.name, gen, family: own, level: 1, text, emotion: { name, fractured, slots: slotsOf(text) } }
    })
    return { name: e.name, grade: gradeOf(e.name), adds }
  })
  return rows.sort((a, b) => GRADES.indexOf(a.grade) - GRADES.indexOf(b.grade))
}

/** What holding the emotion holds: its first mod (with `side`, its mod of that
 *  side: the row clicked under Suffixes holds the suffix), the others as alternatives. */
export function emotionHold (row: EmotionRow, side?: Gen | null): EssenceMod | null {
  const adds = side ? [...row.adds.filter(a => a.gen === side), ...row.adds.filter(a => a.gen !== side)] : row.adds
  const [first, ...rest] = adds
  return first ? { ...first, emotion: { ...first.emotion!, alts: rest } } : null
}

/** The emotion with only its mods of one side: whether its row in that side's
 *  group can go on the item is judged by these alone. */
export function emotionSide (row: EmotionRow, side: Gen): EssenceMod | null {
  return emotionHold({ ...row, adds: row.adds.filter(a => a.gen === side) })
}

/** The list grouped by the side each emotion adds to (Guy, 20 Dec, pick C):
 *  Prefixes, then Suffixes, weakest grade first in each; one that can add to
 *  either side shows in both with that side's mod; ones that add nothing here last. */
export interface EmotionSideRow { row: EmotionRow, adds: EssenceMod[] }
export interface EmotionSideGroup { side: 'prefix' | 'suffix' | null, rows: EmotionSideRow[] }
export function emotionSides (rows: readonly EmotionRow[]): EmotionSideGroup[] {
  const groups: EmotionSideGroup[] = (['prefix', 'suffix'] as const).map(side => ({
    side,
    rows: rows.map(row => ({ row, adds: row.adds.filter(a => a.gen === side) })).filter(x => x.adds.length)
  }))
  groups.push({ side: null, rows: rows.filter(r => !r.adds.length).map(row => ({ row, adds: [] })) })
  return groups.filter(g => g.rows.length)
}
