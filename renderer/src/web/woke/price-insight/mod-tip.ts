// The hover tooltip of a price check mod row (Guy's picks G5 and I1 in the
// tooltip audit, 2026-11-25): every tier of the row's mod on this item class,
// with the item level each needs and the row's own lit, and the crafting
// bench's version of the same line. From public/data/mod-tiers.json and
// public/data/craft-data.json; no trade search. Loaded on the first hover.
import type { ParsedItem } from '@/parser'
import { isPoe2Data } from '@/assets/data'
import { incrRoll } from '@/parser/advanced-mod-desc'
import { ModifierType } from '@/parser/modifiers'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { dataFileUrl, onSharedDataChange } from '@/web/woke/app/live-data'
import type { ModTip } from '@/web/woke/ui/tooltip/tooltip'
import { ladderKey, rowLadder, tierDataSoon } from './tier-ladder'
import { loadImplicitTable } from './eldritch-listing'
import { ELDRITCH_TIERS, eldritchSteps } from './eldritch-roll'

interface BenchData {
  cur: string[]
  cls: string[]
  bench: Array<{ f: string, r: Array<[string, Array<[number, number]>, number[], string]> }>
}

let bench: Promise<BenchData | null> | null = null
onSharedDataChange(() => { bench = null })
function loadBench (): Promise<BenchData | null> {
  bench ??= fetch(dataFileUrl('craft-data.json'))
    .then(r => r.ok ? r.json() as Promise<BenchData> : null)
    .catch(() => null)
    .then(d => { if (!d) bench = null; return d })
  return bench
}

// The app's item category -> the bench's item class name.
const BENCH_CLASS: Record<string, string> = {
  'Body Armour': 'Body Armour',
  'Gloves': 'Gloves',
  'Boots': 'Boots',
  'Helmet': 'Helmet',
  'Shield': 'Shield',
  'Ring': 'Ring',
  'Belt': 'Belt',
  'Amulet': 'Amulet',
  'Quiver': 'Quiver',
  'One-Handed Sword': 'One Hand Melee',
  'One-Handed Axe': 'One Hand Melee',
  'One-Handed Mace': 'One Hand Melee',
  'Sceptre': 'One Hand Melee',
  'Dagger': 'One Hand Melee',
  'Rune Dagger': 'One Hand Melee',
  'Claw': 'One Hand Melee',
  'Wand': 'One Hand Ranged',
  'Two-Handed Sword': 'Two Hand Melee',
  'Two-Handed Axe': 'Two Hand Melee',
  'Two-Handed Mace': 'Two Hand Melee',
  'Staff': 'Two Hand Melee',
  'Warstaff': 'Two Hand Melee',
  'Bow': 'Two Hand Ranged'
}

// "+# to maximum Life" -> "# to maximum Life", as the bench names its families.
const family = (text: string) => text.replace(/[+-]?#/g, '#')

/** The bench's best craft of a mod line on this item class, if it has one. */
export function benchCraft (data: BenchData, category: string | undefined, text: string): ModTip['bench'] | undefined {
  const cls = category ? data.cls.indexOf(BENCH_CLASS[category] ?? '') : -1
  if (cls < 0) return undefined
  const row = data.bench.find(b => b.f === family(text))
  const best = row?.r.filter(r => r[2].includes(cls)).pop()
  if (!best) return undefined
  const cost = best[1].map(([n, c]) => `${n} ${data.cur[c] ?? '?'}`).join(' + ')
  return { text: best[0], cost, where: best[3] === 'Default' ? 'known from the start' : `unlocked in ${best[3]}` }
}

const range = (a: number, b: number) => a === b ? `${a}` : `${a}–${b}`

/** Every tier the bench crafts of a line on this item class, best first, with
 *  the one the values sit in lit. others: a hybrid craft's other lines. */
export function benchLadder (data: BenchData, category: string | undefined, text: string, values: number[], others: string[] = []): { steps: ModTip['steps'], mine: number } | null {
  const cls = category ? data.cls.indexOf(BENCH_CLASS[category] ?? '') : -1
  if (cls < 0) return null
  const want = [family(text), ...others.map(family)].sort().join('\n')
  const row = data.bench.find(b => b.f.split(' / ').sort().join('\n') === want)
  if (!row) return null
  const v = values.map(Math.abs)
  const tiers = row.r.filter(r => r[2].includes(cls)).map(r => {
    // "+(55–64) to maximum Mana", "(-7–-6)", "-4": each number's range, sizes only.
    const line = r[0].split('\n').find(l => family(l.replace(/\((-?[\d.]+)–(-?[\d.]+)\)/g, '#').replace(/-?\d+(?:\.\d+)?/g, '#')) === family(text)) ?? ''
    const ranges: Array<[number, number]> = []
    line.replace(/\((-?[\d.]+)–(-?[\d.]+)\)|(-?\d+(?:\.\d+)?)/g, (_m, a?: string, b?: string, n?: string) => {
      ranges.push((n != null ? [Math.abs(Number(n)), Math.abs(Number(n))] : [Math.abs(Number(a)), Math.abs(Number(b))].sort((x, y) => x - y)) as [number, number])
      return ''
    })
    return ranges
  }).filter(r => r.length === v.length)
    .sort((a, b) => b.reduce((s, r) => s + r[1], 0) - a.reduce((s, r) => s + r[1], 0))
  if (!tiers.length) return null
  const steps = tiers.map((ranges, i) => ({
    tier: i + 1,
    min: ranges.reduce((s, r) => s + r[0], 0) / ranges.length,
    max: ranges.reduce((s, r) => s + r[1], 0) / ranges.length,
    text: ranges.length > 1 ? ranges.map(([a, b]) => range(a, b)).join(' to ') : undefined
  }))
  const at = tiers.findIndex(ranges => ranges.every(([a, b], i) => v[i] >= a && v[i] <= b))
  return { steps, mine: at + 1 }
}

/** "Raised 70% on this item: 170–193": the row's tier as this item rolls it,
 *  when a catalyst or a magnitude implicit raises it. */
function raisedNote (f: StatFilter): string | undefined {
  const { modifier, stat } = f.sources[0]
  const p = modifier.info.rollIncr
  const roll = stat.roll
  if (!p || !roll || roll.unscalable) return undefined
  const dp = roll.dp ? 2 : 0
  const ranges = roll.ranges ?? [{ min: roll.min, max: roll.max }]
  // Sizes, low first: "-7(-7--6)" reads 10–11.
  const shown = ranges.map(r => {
    const [a, b] = [incrRoll(Math.abs(r.min), p, dp), incrRoll(Math.abs(r.max), p, dp)].sort((x, y) => x - y)
    return range(a, b)
  })
  return `Raised ${p}% on this item: ${shown.join(' to ')}`
}

const GEN: Record<string, string> = { prefix: 'Prefix', suffix: 'Suffix' }
// The tier data's other sources (mod-tiers.json "more", PoE 2's desecrated).
const SOURCE: Record<string, string> = {
  veiled: 'Unveiled',
  shaper: 'Shaper',
  elder: 'Elder',
  crusader: 'Crusader',
  redeemer: 'Redeemer',
  hunter: 'Hunter',
  warlord: 'Warlord',
  delve: 'Delve',
  incursion: 'Temple',
  essence: 'Essence',
  desecrated: 'Desecrated'
}

/** Start reading the tier data (and the bench's) so the first hover has it. */
export function warmModTip (): void {
  tierDataSoon(0).catch(() => {})
  if (!isPoe2Data()) loadBench().catch(() => {})
}

/** The row's tooltip, or null when the data doesn't know its tiers. */
export async function modTipFor (item: ParsedItem, f: StatFilter): Promise<ModTip | null> {
  if (f.sources.length === 1 && f.sources[0].modifier.info.eldritch) return await eldritchTip(item, f)
  // PoE 2 has no crafting bench: its tiers only.
  const { modifier, stat } = f.sources[0]
  if (modifier.info.type === ModifierType.Crafted) return await craftedTip(item, f)
  const [tiers, benchData] = await Promise.all([tierDataSoon(1500), isPoe2Data() ? null : loadBench()])
  if (!tiers) return null
  // The copy's own range only where a table could be, for a mod the data lacks.
  const ladder = rowLadder(tiers, item, f) ?? (ladderKey(tiers, item, f) ? copyLadder(f) : null)
  if (!ladder) return null
  const text = stat.translation.string
  // The row's line with its roll: "+120 to maximum Life". A total's one
  // source is that mod's own line, whose tiers these are.
  const own = !/\btotal\b/i.test(f.text)
  const line = own ? f.text : (f.text.startsWith('+') && !/^[+-]/.test(text) ? `+${text}` : text)
  return {
    kind: 'mod',
    title: withRoll(line, f),
    sub: [ladder.source ? SOURCE[ladder.source] : '', GEN[modifier.info.generation ?? ''], item.category].filter(Boolean).join(' · '),
    steps: ladder.steps,
    mine: ladder.mine,
    itemLevel: item.itemLevel,
    raised: raisedNote(f),
    note: 'only' in ladder ? "Only this item's tier: the tier list doesn't have this mod yet" : undefined,
    bench: benchData ? benchCraft(benchData, item.category, text) : undefined
  }
}

/** The copy's own tier and range, when the tier data doesn't list the mod or
 *  disagrees with the copy (a mod newer than the data): one row, so the range
 *  still shows. */
function copyLadder (f: StatFilter): { steps: ModTip['steps'], mine: number, source?: string, only: true } | null {
  const { modifier, stat } = f.sources[0]
  const tier = modifier.info.tier
  const ranges = stat.roll?.ranges
  if (f.sources.length !== 1 || tier == null || !ranges?.length) return null
  if (modifier.info.type !== ModifierType.Explicit && modifier.info.type !== ModifierType.Fractured) return null
  const sizes = ranges.map(r => [Math.abs(r.min), Math.abs(r.max)].sort((a, b) => a - b))
  const mean = (i: number) => sizes.reduce((s, r) => s + r[i], 0) / sizes.length
  return {
    steps: [{ tier, min: mean(0), max: mean(1), text: sizes.length > 1 ? sizes.map(([a, b]) => range(a, b)).join(' to ') : undefined }],
    mine: tier,
    only: true
  }
}

// "Adds # to # Lightning Damage" -> "Adds 2 to 41 Lightning Damage": the copy's numbers.
function withRoll (line: string, f: StatFilter): string {
  const roll = f.sources[0].stat.roll
  if (!roll) return line
  const values = roll.pair ?? [roll.value]
  let i = 0
  return line.replace(/#/g, () => String(values[Math.min(i++, values.length - 1)]))
}

/** A master craft: the bench's tiers of it on this item class (PoE 1 only). */
async function craftedTip (item: ParsedItem, f: StatFilter): Promise<ModTip | null> {
  if (isPoe2Data()) return null
  const data = await loadBench()
  const { modifier, stat } = f.sources[0]
  if (!data || !stat.roll || f.not || !f.roll || f.roll.isNegated) return null
  const others = modifier.stats.filter(s => s.stat.ref !== stat.stat.ref).map(s => s.translation.string)
  const ladder = benchLadder(data, item.category, stat.translation.string, stat.roll.pair ?? [stat.roll.value], others)
  if (!ladder || !ladder.mine) return null
  return {
    kind: 'mod',
    title: withRoll(stat.translation.string, f),
    sub: ['Crafted', item.category].filter(Boolean).join(' · '),
    steps: ladder.steps,
    mine: ladder.mine,
    raised: raisedNote(f)
  }
}

/** An eldritch implicit's tiers, Lesser to Perfect, best first, with the item's own lit. */
async function eldritchTip (item: ParsedItem, f: StatFilter): Promise<ModTip | null> {
  const { modifier } = f.sources[0]
  const table = await loadImplicitTable()
  const found = eldritchSteps(f.sources[0], item.category, table?.shown)
  if (!found) return null
  const altar = modifier.info.eldritch === 'exarch' ? 'Searing Exarch' : 'Eater of Worlds'
  return {
    kind: 'mod',
    title: f.roll ? f.text.replace('#', String(f.roll.value)) : f.text,
    sub: [`${altar} implicit`, item.category].filter(Boolean).join(' · '),
    steps: found.steps.map(s => ({ tier: s.rank, min: s.min, max: s.max, label: ELDRITCH_TIERS[s.rank - 1] })).reverse(),
    mine: found.mine.rank
  }
}

/** How high a price check roll box's wheel may go (WOKEPOET-1039): the top of
 *  the mod's best tier, never below the copy's own bound. Null when there's
 *  nothing to raise: no range, a negated roll, or no tiers for the mod. The
 *  tooltip gives the tier list 1.5 s; the wheel waits for it (PoE 2's is bigger). */
export async function wheelTop (item: ParsedItem, f: StatFilter): Promise<number | null> {
  const roll = f.roll
  if (!roll?.bounds || roll.isNegated || roll.bounds.max <= 0) return null
  await tierDataSoon(10_000).catch(() => null)
  const tip = await modTipFor(item, f).catch(() => null)
  if (tip?.kind !== 'mod' || !tip.steps?.length) return null
  return Math.max(roll.bounds.max, ...tip.steps.map(s => s.max))
}
