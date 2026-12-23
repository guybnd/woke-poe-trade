// The mods one kind of gear can roll, for the Craft tool. Both games' files
// have the same shape (public/data/craft-mods.json for PoE 1, built by
// scripts/build-craft-mods.mjs; public/data/poe2/mod-tiers.json for PoE 2,
// scripts/build-poe2-mod-tiers.mjs), so this one reader serves both.
import { liveJson } from '@/web/woke/app/live-json'

export type Gen = 'prefix' | 'suffix'
export type CraftGame = 'poe1' | 'poe2'

type ModRow = [gen: number, family: number, level: number, text: number, name: number, weight: number, tier: number, tiers: number, guessed?: 0 | 1, tags?: number]
type EssenceRow = [gen: number, family: number, level: number, text: number, essence: number]
type DesecratedRow = [gen: number, family: number, level: number, text: number, name: number, tier: number, tiers: number]
// A mod a rune unlocks (PoE 2's "Can roll Soul modifiers"); pool: its name ("Soul").
type PoolRow = [gen: number, family: number, level: number, text: number, name: number, tier: number, tiers: number, pool: number]

export interface CraftModFile {
  v: number
  source: string
  built: string
  texts: string[]
  words: string[]
  classes: Record<string, {
    cls: string
    tag: string
    mods: ModRow[]
    essence: EssenceRow[]
    desecrated: DesecratedRow[]
    pools?: PoolRow[]
    // PoE 2's alloys (Runic Alloy): the same shape as essence rows.
    alloy?: EssenceRow[]
  }>
}

export interface CraftMod {
  name: string
  gen: Gen
  // The mod's families joined by "+"; a family on the item can't roll again.
  family: string
  level: number
  // "+(30-39) to maximum Life"; several lines joined by "\n".
  text: string
  // Spawn weight on this kind of gear; 0 when not known.
  weight: number
  // The weight was borrowed from the nearest tier (PoE 2's data).
  guessed?: boolean
  // 1 is the best.
  tier: number
  tiers: number
  // Only with a rune that unlocks its pool ("Soul").
  pool?: string
  // PoE 1: the mod has the game's Attack or Caster tag (what the bench's
  // "Cannot roll Attack / Caster Modifiers" go by).
  attack?: true
  caster?: true
}

export interface EssenceMod {
  essence: string
  gen: Gen
  family: string
  level: number
  text: string
  // A Liquid Emotion's mod (PoE 2, poe2/emotions.ts): added crafted once a random
  // mod goes. name: the mod's own; fractured: it stays (Potent Liquid Contempt);
  // slots: the room it gives; alts: the other mod it may add instead.
  emotion?: { name: string, fractured: boolean, slots?: Partial<Record<Gen, number>>, alts?: EssenceMod[] }
  // A PoE 2 alloy's mod: it swaps a random modifier on a Rare item for its own.
  alloy?: true
  // Every side it can add its mod to, when more than one: PoE 2's Essence of the
  // Abyss adds "Mark of the Abyssal Lord" as a prefix or a suffix (the game's
  // EssenceMods row has both outcome mods, 50/50). `gen` is the first.
  sides?: Gen[]
}

/** The sides an essence can add its mod to. */
export const sidesOf = (e: Pick<EssenceMod, 'gen' | 'sides'>): Gen[] => e.sides ?? [e.gen]

/** An essence's guaranteed mod as the data's mods are: no weight, one tier. */
export const essenceAsMod = (e: EssenceMod, gen: Gen = e.gen): CraftMod =>
  ({ name: e.essence, gen, family: e.family, level: e.level, text: e.text, weight: 0, tier: 1, tiers: 1 })

/** Essence rows of one essence and text on different sides, as one essence with `sides`. */
function mergeSides (list: EssenceMod[]): EssenceMod[] {
  const out: EssenceMod[] = []
  const by = new Map<string, EssenceMod>()
  for (const e of list) {
    const k = `${e.essence}|${e.text}|${e.alloy ? 1 : 0}`
    const had = by.get(k)
    if (!had) { by.set(k, e); out.push(e); continue }
    const sides = sidesOf(had)
    if (sides.includes(e.gen)) { out.push(e); continue }
    const merged = { ...had, sides: [...sides, e.gen] }
    out[out.indexOf(had)] = merged
    by.set(k, merged)
  }
  return out
}

const genOf = (g: number): Gen => g === 1 ? 'prefix' : 'suffix'

/** One kind of gear's mods ("Helmets_str_int", "Rings"). */
export class ModPool {
  readonly mods: CraftMod[]
  readonly essences: EssenceMod[]
  readonly desecrated: CraftMod[]
  // The mods runes unlock, each with its pool's name.
  readonly unlocked: CraftMod[]

  constructor (readonly game: CraftGame, readonly kind: string, file: CraftModFile) {
    const c = file.classes[kind]
    const { texts, words } = file
    this.mods = (c?.mods ?? []).map(m => ({
      name: words[m[4]],
      gen: genOf(m[0]),
      family: words[m[1]],
      level: m[2],
      text: texts[m[3]],
      weight: m[5],
      ...(m[8] ? { guessed: true } : {}),
      ...((m[9] ?? 0) & 1 ? { attack: true as const } : {}),
      ...((m[9] ?? 0) & 2 ? { caster: true as const } : {}),
      tier: m[6],
      tiers: m[7]
    }))
    const essence = (e: EssenceRow) => ({ essence: words[e[4]], gen: genOf(e[0]), family: words[e[1]], level: e[2], text: texts[e[3]] })
    // Alloys ride with the essences (held, applied and listed the same way), flagged.
    this.essences = mergeSides([...(c?.essence ?? []).map(essence), ...(c?.alloy ?? []).map(e => ({ ...essence(e), alloy: true as const }))])
    this.desecrated = (c?.desecrated ?? []).map(d => ({ name: words[d[4]], gen: genOf(d[0]), family: words[d[1]], level: d[2], text: texts[d[3]], weight: 0, tier: d[5], tiers: d[6] }))
    this.unlocked = (c?.pools ?? []).map(d => ({ name: words[d[4]], gen: genOf(d[0]), family: words[d[1]], level: d[2], text: texts[d[3]], weight: 1, tier: d[5], tiers: d[6], pool: words[d[7]] }))
  }

  /** Whether any mod here has a known weight (PoE 2's flasks, jewels and
   *  charms have none). */
  get weighted () { return this.mods.some(m => m.weight > 0) }

  /** The mod an item's advanced copy names ({ Prefix Modifier "Hale" (Tier: 10) }).
   *  A name can sit on more than one mod: the tier and the item's lines narrow it. */
  find (name: string, gen: Gen | undefined, tier: number | undefined, lines: readonly string[]): CraftMod | undefined {
    let all = [...this.mods, ...this.desecrated, ...this.unlocked].filter(m => m.name === name && (!gen || m.gen === gen))
    if (all.length && lines.length) {
      const want = new Set(lines.map(itemLineWording))
      const same = all.filter(m => m.text.split('\n').every(l => want.has(template(l))))
      // The name is another mod's by now (an item from an older patch): its wording says more.
      if (same.length) all = same
      else {
        const worded = this.byWording(gen, lines)
        if (worded) return worded
        // No mod here is worded like it: the name's only if it is the same stat reworded ("+4.4% to
        // Critical Hit Chance", now "(47-56)% increased Critical Hit Chance"), never another stat.
        all = all.filter(m => statWords(m.text.split('\n')) === statWords(lines))
        if (!all.length) return undefined
      }
    }
    const named = (tier != null ? all.find(m => m.tier === tier) : undefined) ?? all[0]
    if (!named) return this.byWording(gen, lines)
    // The copy prints another range than the data has for that name, and its roll
    // isn't in the data's: the patch between them moved the tiers. The one holding the roll.
    // A mod with no range to print ("15% increased Movement Speed"): its tier number says so.
    const moved = otherRange(named, lines) || (tier != null && named.tier !== tier && !lines.some(l => printed(l).length))
    return moved && !holds(named, lines) ? this.byWording(gen, lines) ?? named : named
  }

  /** A mod only an essence gives ("of the Essence"), by its wording: as the item
   *  mod the essence adds here. (An item "Bears the Mark of the Abyssal Lord";
   *  the essence's row leaves out "Bears the".) */
  essenceMod (gen: Gen, lines: readonly string[]): CraftMod | undefined {
    const want = lines.map(l => itemLineWording(l).replace(/^Bears the (?=Mark )/, '')).join('\n')
    const same = want ? this.essences.filter(e => sidesOf(e).includes(gen) && template(e.text) === want) : []
    // Several grades share a wording: the one whose range holds the item's numbers.
    const values = lines.map(rolled)
    const e = same.find(e => e.text.split('\n').every((l, i) => fits(l, values[i]))) ?? same[0]
    return e ? essenceAsMod(e, gen) : undefined
  }

  /** A mod by its wording alone, for a name the data doesn't know (an item
   *  from an older patch): the tier whose ranges hold the item's numbers, else the closest. */
  byWording (gen: Gen | undefined, lines: readonly string[]): CraftMod | undefined {
    if (!lines.length) return undefined
    const want = lines.map(itemLineWording)
    const same = [...this.mods, ...this.desecrated, ...this.unlocked].filter(m => {
      if (gen && m.gen !== gen) return false
      const own = m.text.split('\n').map(template)
      return own.length === want.length && own.every((l, i) => l === want[i])
    })
    if (same.length <= 1) return same[0]
    const values = lines.map(l => rolled(l))
    return same.find(m => m.text.split('\n').every((l, i) => fits(l, values[i]))) ?? closest(same, values)
  }
}

/** A mod line's wording with its numbers taken out: "+(76-95) to Armour" and
 *  "(-10--5)% reduced Cost" -> "# to Armour", "#% reduced Cost". */
export function template (text: string) {
  return text.replace(/\+?\(-?[\d.]+--?[\d.]+\)|[+-]?\d+(?:\.\d+)?/g, '#')
}

/** An item's advanced-copy line the same way: "+70(70-86) to Armour (desecrated)" -> "# to Armour". */
export function itemLineWording (line: string) {
  return template(line
    .replace(/ \((?:desecrated|fractured|crafted|rune|implicit|enchant|augmented)\)$/, '')
    .replace(/(\d)\(-?[\d.]+--?[\d.]+\)/g, '$1'))
}

// An item line's rolled numbers: "Adds 12(1-12) to 221(202-234)" -> [12, 221].
const rolled = (line: string) => (line.replace(/\(-?[\d.]+--?[\d.]+\)/g, '').match(/-?\d+(?:\.\d+)?/g) ?? []).map(Number)
// Whether a data line's ranges ("+(85-99) to ...") hold these numbers.
const rangesOf = (text: string) => [...text.matchAll(/\((-?[\d.]+)-(-?[\d.]+)\)|(-?\d+(?:\.\d+)?)/g)]
  .map(m => m[3] != null ? [Number(m[3]), Number(m[3])] : [Number(m[1]), Number(m[2])].sort((a, b) => a - b))
function fits (text: string, values: number[]) {
  const ranges = rangesOf(text)
  return ranges.length === values.length && ranges.every(([a, b], i) => values[i] >= a && values[i] <= b)
}
// Whether the mod holds an item's numbers, line by line (in any order: a copy may list them its own way).
const holds = (mod: CraftMod, lines: readonly string[]) => mod.text.split('\n').every(l =>
  lines.some(x => itemLineWording(x) === template(l) && fits(l, rolled(x))))
// Whether a copy's lines print a tier range the data's mod doesn't have ("+44(40-45)%" on a "(42-45)%" mod).
const printed = (text: string) => [...text.matchAll(/\((-?[\d.]+)-(-?[\d.]+)\)/g)].map(m => [Number(m[1]), Number(m[2])].sort((a, b) => a - b).join(' '))
const otherRange = (mod: CraftMod, lines: readonly string[]) => mod.text.split('\n').some(l => {
  const line = lines.find(x => itemLineWording(x) === template(l))
  const [own, data] = [printed(line ?? ''), printed(l)]
  return own.length > 0 && (own.length !== data.length || own.some((r, i) => r !== data[i]))
})
// The stat a mod is about, however it's phrased: its capitalised words, and "more" or "less".
const statWords = (lines: readonly string[]) => lines.map(l => (l.match(/\b(?:[A-Z][a-z]+|more|less)\b/g) ?? []).sort().join(' ')).sort().join('\n')
// The mod whose ranges' middles are nearest these numbers, each in its own size.
function closest (mods: CraftMod[], values: number[][]): CraftMod {
  const off = (m: CraftMod) => m.text.split('\n').reduce((n, l, i) => n + rangesOf(l).reduce((k, [a, b], j) => {
    const v = values[i][j] ?? 0
    return k + Math.abs(v - (a + b) / 2) / Math.max(1, Math.abs(v))
  }, 0), 0)
  return mods.reduce((best, m) => off(m) < off(best) ? m : best)
}

/** Families as a set of single families: "A+B" -> A, B. Two mods sharing
 *  one can't both be on an item. */
export const familyParts = (family: string) => family ? family.split('+') : []

const files = { poe1: liveJson<CraftModFile>('craft-mods.json'), poe2: liveJson<CraftModFile>('poe2/mod-tiers.json') }

/** A game's file, fetched once (a failed fetch is tried again next call). */
export function loadCraftModFile (game: CraftGame): Promise<CraftModFile> {
  return files[game].load()
}
