// Each prefix and suffix's tier and roll for items that come without them (a
// PoB build's items, your character's read), from public/data/mod-tiers.json
// (scripts/build-mod-tiers.mjs: poedb's item class pages). Lines that match no
// rollable mod (uniques, implicits, influence mods it doesn't list) get none.
import type { ParsedItem } from '@/parser'
import { dataFileUrl, onSharedDataChange } from '../../app/live-data'
import type { TipBase } from './tip-content'

export interface TierData {
  texts: string[]
  // Per item class: [text index, family, 1 prefix / 2 suffix, level].
  classes: Record<string, Array<[number, string, number, number]>>
  // Other sources' mods by class, the same way (Jun's, the influences, Delve,
  // Temple), their families named "veiled:IncreasedMana" so each is a ladder
  // of its own. Kept apart so an older app reading only classes never mixes
  // them into the plain tiers.
  more?: Record<string, Array<[number, string, number, number]>>
  // The class key of an item, where the data keys its classes its own way
  // (PoE 2's, price-insight/poe2/tier-data.ts); else tierClassKey.
  keyOf?: (item: ParsedItem) => string | null
}

export interface ModTier {
  tier: number
  // Where the roll sits in the tier's range, 0 to 100 (null: nothing to roll).
  roll: number | null
  // Each number's range, in the line's order: "(25-39)".
  ranges: Array<[number, number]>
  // Undefined where a prefix and a suffix both roll the line and the item doesn't say which.
  gen?: 'prefix' | 'suffix'
}

let job: Promise<TierData | null> | null = null
// A newer download is read the next time it's asked for.
onSharedDataChange(() => { job = null })
export function loadModTiers (): Promise<TierData | null> {
  if (!job) {
    const mine = fetch(dataFileUrl('mod-tiers.json'))
      .then(r => { if (!r.ok) throw new Error(String(r.status)); return r.json() as Promise<TierData> })
      // A failed read is tried again on the next ask.
      .catch(() => { if (job === mine) job = null; return null })
    job = mine
  }
  return job
}

// The app's item category (items.ndjson's craftable.category) and the base's
// defences -> the data's class key.
const ARMOUR: Record<string, string> = { 'Helmet': 'Helmets', 'Gloves': 'Gloves', 'Boots': 'Boots', 'Body Armour': 'Body_Armours', 'Shield': 'Shields' }
const WARD = new Set(['Helmets', 'Gloves', 'Boots'])
const OTHER: Record<string, string> = {
  'Ring': 'Rings',
  'Amulet': 'Amulets',
  'Belt': 'Belts',
  'Quiver': 'Quivers',
  'One-Handed Sword': 'One_Hand_Swords',
  'Thrusting One-Handed Sword': 'Thrusting_One_Hand_Swords',
  'One-Handed Axe': 'One_Hand_Axes',
  'One-Handed Mace': 'One_Hand_Maces',
  'Sceptre': 'Sceptres',
  'Dagger': 'Daggers',
  'Rune Dagger': 'Rune_Daggers',
  'Claw': 'Claws',
  'Wand': 'Wands',
  'Two-Handed Sword': 'Two_Hand_Swords',
  'Two-Handed Axe': 'Two_Hand_Axes',
  'Two-Handed Mace': 'Two_Hand_Maces',
  'Staff': 'Staves',
  'Warstaff': 'Warstaves',
  'Bow': 'Bows'
}

// PoE 1's rare jewels: one class per base, each spawning its own mods
// (build-mod-tiers.mjs JEWEL_KINDS; the Craft tool keys craft-mods.json the same).
export const POE1_JEWEL_KIND: Record<string, string> = {
  'Crimson Jewel': 'Jewels_Crimson',
  'Viridian Jewel': 'Jewels_Viridian',
  'Cobalt Jewel': 'Jewels_Cobalt',
  'Prismatic Jewel': 'Jewels_Prismatic',
  'Murderous Eye Jewel': 'Abyss_Jewels_Murderous',
  'Searching Eye Jewel': 'Abyss_Jewels_Searching',
  'Hypnotic Eye Jewel': 'Abyss_Jewels_Hypnotic',
  'Ghastly Eye Jewel': 'Abyss_Jewels_Ghastly'
}

/** baseName: the item's base, which picks a jewel's class (each jewel base
 *  rolls its own mods). Without it a jewel has none. */
export function tierClassKey (category: string | undefined, base: TipBase | undefined, baseName?: string): string | null {
  if (!category) return null
  if (category === 'Jewel' || category === 'Abyss Jewel') return (baseName && POE1_JEWEL_KIND[baseName]) || null
  const armour = ARMOUR[category]
  // Ward bases (Runic Helm, Gages, Sollerets) roll their own mods: their own
  // class in the data (PoE 1 only: PoE 2 has no Ward and keys its own table).
  if (armour && base?.wd) return WARD.has(armour) ? `${armour}_ward` : null
  if (armour) {
    const attrs = [base?.ar ? 'str' : '', base?.ev ? 'dex' : '', base?.es ? 'int' : ''].filter(Boolean)
    // A shield or body with no defence listed (rare): call it strength.
    return `${armour}_${attrs.length ? attrs.join('_') : 'str'}`
  }
  return OTHER[category] ?? null
}

const NUM = /[+-]?\d+(?:\.\d+)?/g
// "+(25-39) to maximum Life" -> template "# to maximum Life" and its ranges.
function rangesOf (text: string): { template: string, ranges: Array<[number, number]> } {
  const ranges: Array<[number, number]> = []
  // One pass, so the ranges keep the line's order: "Adds 1 to (14-15)" is [1, 1], [14, 15].
  const template = text.replace(/\+?\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)|[+-]?\d+(?:\.\d+)?/g, (n: string, a?: string, b?: string) => {
    ranges.push(a != null && b != null ? [Number(a), Number(b)] : [Number(n), Number(n)])
    return '#'
  })
  return { template, ranges }
}

function valuesOf (line: string): { template: string, values: number[] } {
  const values: number[] = []
  const template = line.replace(NUM, (n: string) => { values.push(Math.abs(Number(n))); return '#' })
  return { template, values }
}

// A whole mod: its lines, family, prefix (1) or suffix (2) and level.
interface Row { lines: Array<{ template: string, ranges: Array<[number, number]> }>, family: string, gen: number, level: number, sig: string }
const preparedRows = new WeakMap<TierData, Map<string, Row[]>>()

function classRows (data: TierData, key: string): TierData['classes'][string] | null {
  const plain = data.classes[key]
  if (!plain) return null
  const more = data.more?.[key]
  return more ? [...plain, ...more] : plain
}

function rowsFor (data: TierData, key: string): Row[] | null {
  let byClass = preparedRows.get(data)
  if (!byClass) { byClass = new Map(); preparedRows.set(data, byClass) }
  const hit = byClass.get(key)
  if (hit) return hit
  const raw = classRows(data, key)
  if (!raw) return null
  const rows = raw.map(([t, family, gen, level]): Row => {
    const lines = data.texts[t].split('\n').map((text) => {
      const { template, ranges } = rangesOf(text)
      return { template, ranges: ranges.map(([a, b]) => [Math.abs(a), Math.abs(b)].sort((x, y) => x - y) as [number, number]) }
    })
    return { lines, family, gen, level, sig: lines.map(l => l.template).join('\n') }
  })
  byClass.set(key, rows)
  return rows
}

// A plain mod reads before another source's (Jun's, an influence's, "veiled:…")
// where both roll the same line and value.
const plainFirst = (a: { family: string }, b: { family: string }) =>
  Number(a.family.includes(':')) - Number(b.family.includes(':'))

const sourceOf = (r: { family: string }) => r.family.includes(':') ? r.family.slice(0, r.family.indexOf(':')) : undefined

const fitsLine = (l: Row['lines'][number], v: { template: string, values: number[] }) =>
  l.template === v.template && l.ranges.length === v.values.length && l.ranges.every(([a, b], i) => v.values[i] >= a && v.values[i] <= b)

function tierFrom (rows: Row[], row: Row, lineIndex: number, values: number[]): ModTier {
  const same = rows.filter(r => r.family === row.family && r.gen === row.gen && r.sig === row.sig)
  const tier = 1 + new Set(same.filter(r => r.level > row.level).map(r => r.level)).size
  const ranges = row.lines[lineIndex].ranges
  const rolls = ranges.map(([a, b], i) => b > a ? (values[i] - a) / (b - a) : null).filter((r): r is number => r != null)
  return {
    tier,
    roll: rolls.length ? Math.round(rolls.reduce((s, r) => s + r, 0) / rolls.length * 100) : null,
    ranges,
    gen: row.gen === 1 ? 'prefix' : 'suffix'
  }
}

// Every mod line of one item at once: a hybrid mod whose lines are all on the
// item takes them first (its two halves are one prefix, not two mods); the
// rest go one line at a time. Null where no mod of the class rolls the line.
export function tiersOfMods (data: TierData, key: string, mods: string[]): Array<ModTier | null> {
  // Plain mods only: two ordinary lines must never read as one of Jun's hybrids.
  const rows = rowsFor(data, key)?.filter(r => !r.family.includes(':'))
  const out: Array<ModTier | null> = mods.map(() => null)
  if (!rows) return out
  const items = mods.map(m => valuesOf(m))
  const taken = new Set<number>()
  const hybrids = rows.filter(r => r.lines.length > 1).sort((a, b) => plainFirst(a, b) || b.level - a.level)
  const single = (v: { template: string, values: number[] }) =>
    rows.filter(r => r.lines.length === 1 && fitsLine(r.lines[0], v)).sort((a, b) => plainFirst(a, b) || b.level - a.level)
  for (const row of hybrids) {
    const picked: number[] = []
    for (const l of row.lines) {
      const at = items.findIndex((v, i) => !taken.has(i) && !picked.includes(i) && fitsLine(l, v))
      if (at < 0) break
      picked.push(at)
    }
    if (picked.length !== row.lines.length) continue
    // A half a lone mod of the other side also rolls (Stun Recovery beside the
    // armour hybrid): the item could hold the hybrid or two lone mods, and
    // only its advanced copy says which. No tag on those lines, rather than a
    // confident wrong side or tier.
    if (picked.some(at => single(items[at]).some(r => r.gen !== row.gen))) { picked.forEach(at => taken.add(at)); continue }
    picked.forEach((at, li) => { taken.add(at); out[at] = tierFrom(rows, row, li, items[at].values) })
  }
  items.forEach((v, i) => {
    if (taken.has(i)) return
    const fits = single(v)
    if (!fits.length) return
    const best = tierFrom(rows, fits[0], 0, v.values)
    const other = fits.find(r => r.gen !== fits[0].gen)
    if (!other) { out[i] = best; return }
    // A prefix and a suffix both roll it (Item Rarity): no side. The tier only
    // where both read the same; the range and roll only where those agree too.
    const alt = tierFrom(rows, other, 0, v.values)
    if (alt.tier !== best.tier) return
    const same = JSON.stringify(alt.ranges) === JSON.stringify(best.ranges)
    out[i] = { tier: best.tier, roll: same ? best.roll : null, ranges: same ? best.ranges : [], gen: undefined }
  })
  return out
}

/** The tag a line only an Essence adds shows in place of its tier. */
export const ESSENCE_TAG = 'Essence'

/** Per mod line: true when only an Essence adds that wording on this class
 *  (mod-tiers.json's "essence:" rows: no plain, Jun's, influence, Delve or
 *  Temple mod of the class has it), so the tooltip tags it "Essence" in
 *  place of a tier. PoE 1 only: PoE 2's table has no such rows. */
export function essenceOnlyLines (data: TierData, key: string, mods: string[]): boolean[] {
  const rows = data.more?.[key]
  if (!rows) return mods.map(() => false)
  const wordings = new Set<string>()
  for (const [t, family] of rows) {
    if (!family.startsWith('essence:')) continue
    for (const line of data.texts[t].split('\n')) wordings.add(rangesOf(line).template)
  }
  return mods.map(m => wordings.size > 0 && wordings.has(valuesOf(m).template))
}

// whole: the line is the mod's only line (not one half of a hybrid).
interface Entry { template: string, ranges: Array<[number, number]>, family: string, gen: number, level: number, whole: boolean }

const prepared = new WeakMap<TierData, Map<string, Map<string, Entry[]>>>()

// Per class: every mod line by its template, with the mods that have that
// line (a two-line mod is listed under both of its lines).
function linesFor (data: TierData, key: string): Map<string, Entry[]> | null {
  let byClass = prepared.get(data)
  if (!byClass) { byClass = new Map(); prepared.set(data, byClass) }
  const hit = byClass.get(key)
  if (hit) return hit
  // Plain mods only, as tiersOfMods reads them.
  const rows = data.classes[key]
  if (!rows) return null
  const out = new Map<string, Entry[]>()
  for (const [t, family, gen, level] of rows) {
    const lines = data.texts[t].split('\n')
    lines.forEach((text) => {
      const { template, ranges } = rangesOf(text)
      const list = out.get(template) ?? []
      list.push({ template, ranges: ranges.map(([a, b]) => [Math.abs(a), Math.abs(b)].sort((x, y) => x - y) as [number, number]), family, gen, level, whole: lines.length === 1 })
      out.set(template, list)
    })
  }
  byClass.set(key, out)
  return out
}

// A mod line's tier among the mods of its family that roll the same line on
// this class: 1 is the highest level.
export function tierOfLine (data: TierData, key: string, line: string): ModTier | null {
  const lines = linesFor(data, key)
  if (!lines) return null
  const { template, values } = valuesOf(line)
  const options = lines.get(template) ?? []
  if (!options.length) return null
  const fits = options.filter(e => e.ranges.length === values.length && e.ranges.every(([a, b], i) => values[i] >= a && values[i] <= b))
  if (!fits.length) return null
  // A line a plain mod rolls reads as that mod before one half of a hybrid;
  // two tiers can share a value at their edge, and the higher reads truer.
  const hit = fits.sort((a, b) => Number(b.whole) - Number(a.whole) || plainFirst(a, b) || b.level - a.level)[0]
  const family = options.filter(e => e.family === hit.family && e.gen === hit.gen)
  const tier = 1 + new Set(family.filter(e => e.level > hit.level).map(e => e.level)).size
  const rolls = hit.ranges.map(([a, b], i) => b > a ? (values[i] - a) / (b - a) : null).filter((r): r is number => r != null)
  return {
    tier,
    roll: rolls.length ? Math.round(rolls.reduce((s, r) => s + r, 0) / rolls.length * 100) : null,
    ranges: hit.ranges,
    gen: hit.gen === 1 ? 'prefix' : 'suffix'
  }
}

export interface LadderStep {
  tier: number
  // A pair's ("Adds # to #") are the averages of its two ranges, the number
  // the price check's row searches.
  min: number
  max: number
  // The item level the tier needs.
  level: number
  // A line of more than one number: each range, "1–4 to 40–43".
  text?: string
}

const fmtRange = ([a, b]: [number, number]) => a === b ? `${a}` : `${a}–${b}`
const mean = (xs: number[]) => xs.reduce((s, x) => s + x, 0) / xs.length

/** Every tier of one line of a mod on this class, best first, and which of
 *  them the values sit in: a one-number line, an "Adds # to #" pair, or one
 *  line of a hybrid (others: the hybrid's other lines, as templates). Only
 *  mods of the given prefix/suffix kind; tier, the copy's, picks between two
 *  sources that roll the value, and source ("elder", "veiled") is the one
 *  the copy names. Null when the data has no such mod. */
export function lineLadder (data: TierData, key: string, template: string, values: number[], gen: 'prefix' | 'suffix' | undefined, others: string[] = [], tier?: number, source?: string): { steps: LadderStep[], mine: number, source?: string } | null {
  const rows = rowsFor(data, key)
  if (!rows || !values.length) return null
  const g = gen === 'prefix' ? 1 : gen === 'suffix' ? 2 : 0
  const want = [template, ...others].sort().join('\n')
  const shaped = rows.filter(r => (!g || r.gen === g) && r.lines.length === others.length + 1 &&
    r.lines.map(l => l.template).sort().join('\n') === want)
  const lineOf = (r: Row) => r.lines.find(l => l.template === template && l.ranges.length === values.length)
  const v = values.map(Math.abs)
  const hits = shaped
    .filter(r => lineOf(r)?.ranges.every(([a, b], i) => v[i] >= a && v[i] <= b))
    // The copy's own source first (an Elder mod reads Elder's tiers), else plain mods.
    .sort((a, b) => Number(sourceOf(b) === source) - Number(sourceOf(a) === source) || plainFirst(a, b) || b.level - a.level)
  const ladderOf = (hit: Row) => {
    const family = shaped.filter(r => r.family === hit.family && r.gen === hit.gen && lineOf(r)).sort((a, b) => b.level - a.level)
    const steps: LadderStep[] = []
    let mine = 0
    family.forEach((e, i) => {
      // Two mods at one level share a tier, as tierOfLine counts them.
      if (i > 0 && family[i - 1].level === e.level) return
      const { ranges } = lineOf(e)!
      steps.push({
        tier: steps.length + 1,
        min: mean(ranges.map(r => r[0])),
        max: mean(ranges.map(r => r[1])),
        level: e.level,
        text: ranges.length > 1 ? ranges.map(fmtRange).join(' to ') : undefined
      })
      if (e.level === hit.level) mine = steps.length
    })
    // "veiled:IncreasedMana": the source, for the table's heading.
    const at = hit.family.indexOf(':')
    return { steps, mine, source: at > 0 ? hit.family.slice(0, at) : undefined }
  }
  // Where two sources roll the value (a plain tier and an influence's), the
  // one whose tier the copy shows.
  let first: ReturnType<typeof ladderOf> | null = null
  for (const hit of hits) {
    const ladder = ladderOf(hit)
    if (tier == null || ladder.mine === tier) return ladder
    first ??= ladder
  }
  return first
}

/** Every tier of a one-number mod line on this class, best first, and which of
 *  them the value sits in. Only plain mods (not one half of a hybrid). */
export function tierLadder (data: TierData, key: string, template: string, value: number, gen: 'prefix' | 'suffix' | undefined): { steps: LadderStep[], mine: number } | null {
  return lineLadder(data, key, template, [value], gen)
}
