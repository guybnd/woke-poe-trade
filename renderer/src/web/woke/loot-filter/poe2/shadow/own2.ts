// Our own PoE 2 filter (WOKEPOET-853), run in shadow beside NeverSink's: the
// app judges every item with both and logs where they disagree, and nothing
// in game changes until Guy switches. Built the way PoE 1's own filter was
// (own-base.ts, M8): lists from the game data, steps from poe.ninja prices,
// and "a price we don't have never hides an item".
//
// Rules carry NeverSink's FilterBlade tags ($type / $tier) where a group has
// the same meaning, so the PoE 2 Loot tab reads its sections and your changes
// (kept per step, edits.ts) land on ours as they do on NeverSink's.
//
// Pure: the input names the strictness, the lists and a price per item.
import { OVERSOCKET_2, OVERSOCKET_3 } from '../../own-base2'
import type { Lists2 } from './lists2'
import { JEWELLERY } from './lists2'
import { startShowsType } from '../league-start2'
import RANKS2 from './base-ranks2.json'
import NEW_BASES10 from './new-bases10.json'

// poe.ninja's price of an item (chaos), or null when it has none.
export type PriceOf2 = (name: string) => number | null

export interface Own2Input {
  // Strictness, 0 (Soft) to 6 (Uber plus), as NeverSink's.
  level: number
  lists: Lists2
  price: PriceOf2
  // poe.ninja's divine price (chaos): steps are shares of a divine, so they
  // follow the economy instead of a fixed number.
  divine: number | null
  // League start mode (../league-start2.ts): currency, fragments and runes
  // never hide on price. `level` is already capped.
  start?: boolean
}

// Price steps, best first: from this share of a divine up.
export const STEPS = [
  { tier: 's', from: 1 },
  { tier: 'a', from: 0.2 },
  { tier: 'b', from: 0.05 },
  { tier: 'c', from: 0.01 },
  { tier: 'd', from: 0.003 }
] as const

// Below this share of a divine a priced item hides, by strictness. Soft and
// Regular hide nothing priced.
// Strict and Very strict tuned to NeverSink's PoE 2 levels (2026-12-02,
// poe2-strictness-corpus.test.ts).
export const FLOOR = [0, 0, 0.0005, 0.0005, 0.0005, 0.004, 0.008]

// Gold piles shown in maps, by strictness (smaller ones hide there).
export const GOLD_FLOOR = [0, 0, 0, 0, 600, 600, 1200]
// Uncut gems below this level hide in maps.
export const UNCUT_FLOOR = [0, 0, 0, 0, 0, 20, 20]
// Waystones this many tiers below the map you're in hide (0: none hide), from Uber strict.
export const WAYSTONE_GAP = [0, 0, 0, 0, 0, 5, 4]
// Our own rare base ranks (base-ranks2.json), seeded from NeverSink 2 (0.10.4a,
// reseeded from 1.0.0 by scripts/poe2-seed-base-ranks.mjs):
// exotic bases (x1 louder than x2, breach the Breach Ring), rare gear bases
// r1..r4 best first (every other base is rank 5), jewellery j1..j4.
export interface BaseRanks2 { x1: string[], x2: string[], breach: string[], r1: string[], r2: string[], r3: string[], r4: string[], j1: string[], j2: string[], j3: string[], j4: string[] }
// Bases new in 1.0 with no rank yet are rank 3 (Guy 2026-12-12), as on the Gear page (base-ranks.ts ranks2).
const R2 = RANKS2 as unknown as BaseRanks2
const RANKED2 = new Set([R2.x1, R2.x2, R2.breach, R2.r1, R2.r2, R2.r3, R2.r4, R2.j1, R2.j2, R2.j3, R2.j4].flat())
export const BASE_RANKS2: BaseRanks2 = { ...R2, r3: [...R2.r3, ...(NEW_BASES10.bases as string[]).filter((b: string) => !RANKED2.has(b))] }

// Rare gear by base rank, NeverSink's shape: each rank shows in item-level
// bands (82 and up, 75-81, 70-74, 65 to the band's top) up to the strictest
// level listed (upTo), so better bases keep showing longer. Rank 5 (the rest)
// goes by class. Below item level 65 these don't apply.
export const RARE_BANDS: Array<{ rank: number, tier: string, min: number, max?: number, upTo: number }> = [
  { rank: 1, tier: 't1_top', min: 82, upTo: 5 },
  { rank: 1, tier: 't1_other', min: 65, max: 81, upTo: 4 },
  { rank: 2, tier: 't2_top', min: 82, upTo: 4 },
  { rank: 2, tier: 't2_a1', min: 75, max: 81, upTo: 3 },
  { rank: 2, tier: 't2_other', min: 65, max: 74, upTo: 4 },
  { rank: 3, tier: 't3_top', min: 82, upTo: 3 },
  { rank: 3, tier: 't3_a1', min: 75, max: 81, upTo: 2 },
  { rank: 3, tier: 't3_a2', min: 70, max: 74, upTo: 3 },
  { rank: 3, tier: 't3_other', min: 65, max: 69, upTo: 4 },
  { rank: 4, tier: 't4_a1', min: 75, upTo: 1 },
  { rank: 4, tier: 't4_a2', min: 70, max: 74, upTo: 2 },
  { rank: 4, tier: 't4_other', min: 65, max: 69, upTo: 3 },
  { rank: 5, tier: 't5_a1', min: 75, upTo: 1 },
  { rank: 5, tier: 't5_a2', min: 70, max: 74, upTo: 2 },
  { rank: 5, tier: 't5_other', min: 65, max: 69, upTo: 3 }
]
// Rare jewellery: ranks up to this one show at item level 82 and up, and at
// 65 and up, by strictness.
export const JEWELLERY_RANK_82 = [4, 4, 4, 4, 4, 3, 2]
export const JEWELLERY_RANK_65 = [4, 4, 4, 4, 3, 2, 1]
// Plain Breach Rings (normal or magic, under item level 82) show up to this strictness.
export const BREACH_LOW_UPTO = 4
// Rares in maps that no rank shows hide from this strictness (Soft shows them small).
export const RARE_HIDE_FROM = 1
// Normal and magic gear in maps hides from this strictness up.
export const PLAIN_HIDE_FROM = 1
// While levelling, plain normal and magic gear hides from this strictness up.
export const LEVELLING_HIDE_FROM = 3
// Flasks and charms with any quality show (maps too) below this strictness:
// through Very strict (tuned to NeverSink 2, 2026-12-02).
export const QUALITY_FLASK_HIDE_FROM = 5

// The numbers above as one set, which the filter reads: the PoE 2 strictness
// test (poe2-strictness-corpus.test.ts) tunes them against NeverSink's PoE 2
// filter, level by level (Guy 2026-12-02); setTune2 tries other numbers.
export interface Tune2 {
  floor: readonly number[],
  gold: readonly number[],
  uncut: readonly number[],
  waystoneGap: readonly number[]
  jewellery82: readonly number[],
  jewellery65: readonly number[]
  // Each RARE_BANDS row's upTo, in order.
  bandUpTo: readonly number[]
  breachLowUpTo: number,
  rareHideFrom: number,
  plainHideFrom: number,
  levellingHideFrom: number,
  qualityFlaskHideFrom: number
}
export const TUNE2_DEFAULT: Tune2 = {
  floor: FLOOR,
  gold: GOLD_FLOOR,
  uncut: UNCUT_FLOOR,
  waystoneGap: WAYSTONE_GAP,
  jewellery82: JEWELLERY_RANK_82,
  jewellery65: JEWELLERY_RANK_65,
  bandUpTo: RARE_BANDS.map(b => b.upTo),
  breachLowUpTo: BREACH_LOW_UPTO,
  rareHideFrom: RARE_HIDE_FROM,
  plainHideFrom: PLAIN_HIDE_FROM,
  levellingHideFrom: LEVELLING_HIDE_FROM,
  qualityFlaskHideFrom: QUALITY_FLASK_HIDE_FROM
}
let tune: Tune2 = TUNE2_DEFAULT
// Tests only: try other numbers.
export function setTune2 (t: Tune2 | null): void { tune = t ?? TUNE2_DEFAULT }

// The look of each step: our own, loudest first.
interface Look2 { font: number, text: string, border?: string, bg?: string, sound?: string, beam?: string, icon?: string }
const LOOKS: Record<string, Look2> = {
  s: { font: 45, text: '255 0 0 255', border: '255 0 0 255', bg: '255 255 255 255', sound: '6 300', beam: 'Red', icon: '0 Red Star' },
  a: { font: 45, text: '255 255 255 255', border: '255 255 255 255', bg: '196 94 20 255', sound: '1 300', beam: 'Orange', icon: '0 Orange Star' },
  b: { font: 42, text: '0 0 0 255', border: '0 0 0 255', bg: '240 200 90 255', sound: '2 300', beam: 'Yellow', icon: '1 Yellow Circle' },
  c: { font: 40, text: '240 207 132 255', border: '240 207 132 255', bg: '30 24 10 240', beam: 'White', icon: '2 Grey Circle' },
  d: { font: 38, text: '210 190 150 255', border: '120 100 70 255', bg: '20 18 12 220', beam: 'Grey', icon: '2 Grey Circle' },
  e: { font: 36, text: '190 175 140 255', border: '90 80 60 255', bg: '20 18 12 200', beam: 'Grey Temp', icon: '2 Grey Triangle' },
  // A shown item with nothing loud about it.
  low: { font: 32, text: '170 158 130 255', bg: '20 18 12 200' },
  // No price at all: a price we don't have might be a good one, so it beams.
  unpriced: { font: 40, text: '240 207 132 255', border: '240 207 132 255', bg: '30 24 10 240', beam: 'Grey', icon: '2 Grey Diamond' },
  unique: { font: 40, text: '175 96 37 255', border: '175 96 37 255', bg: '20 10 0 240', beam: 'Brown', icon: '2 Brown Star' },
  unique1: { font: 45, text: '255 255 255 255', border: '255 255 255 255', bg: '175 96 37 255', sound: '1 300', beam: 'Brown', icon: '0 Brown Star' },
  rare: { font: 38, text: '255 255 119 255', border: '120 110 50 255' },
  rareTop: { font: 42, text: '255 255 119 255', border: '255 255 119 255', bg: '40 30 0 230', icon: '2 Yellow Diamond' },
  // Ranked rare gear: plain labels, no beam or sound (as NeverSink's); the
  // best bases at 82 and up get the bright edge.
  rareGood: { font: 40, text: '255 255 119 255', border: '255 255 119 255', bg: '40 30 0 230' },
  rareLow: { font: 35, text: '255 255 119 255', bg: '35 35 35 240' },
  // Ranked rare jewellery beams, as NeverSink's does.
  rareJewel: { font: 42, text: '255 255 119 255', border: '255 255 119 255', bg: '75 75 0 255', beam: 'Yellow', icon: '1 Yellow Diamond' },
  exotic: { font: 42, text: '0 240 190 255', border: '0 240 190 255', bg: '0 75 30 255', sound: '3 300', beam: 'Blue', icon: '0 Blue Diamond' },
  exotic2: { font: 40, text: '0 240 190 255', border: '0 240 190 255', sound: '3 300', beam: 'Blue', icon: '1 Blue Diamond' },
  breachLow: { font: 38, text: '0 70 255 255', border: '0 70 255 255', beam: 'Blue Temp', icon: '2 Blue Diamond' },
  plain: { font: 32, text: '200 200 200 255' },
  hidden: { font: 18, text: '170 158 130 200', bg: '20 20 0 0' },
  odd: { font: 45, text: '0 255 255 255', border: '0 255 255 255', bg: '255 0 255 255', sound: '3 300', beam: 'Pink' }
}

// `off`: written commented out, as NeverSink writes the steps a strictness
// turns off (the Gear and Weights pages still read a base's rank from them).
interface Rule { vis: 'Show' | 'Hide', type: string, tier: string, conds: string[], look: Look2, off?: boolean }

const q = (names: string[]) => names.map(n => `"${n.replace(/"/g, '')}"`).join(' ')

function blockText (r: Rule): string {
  const l = r.look
  const lines = [`${r.vis} # $type->${r.type} $tier->${r.tier}`, ...r.conds.map(c => `\t${c}`), `\tSetFontSize ${l.font}`, `\tSetTextColor ${l.text}`]
  if (l.border) lines.push(`\tSetBorderColor ${l.border}`)
  if (l.bg) lines.push(`\tSetBackgroundColor ${l.bg}`)
  if (r.vis === 'Show') {
    if (l.sound) lines.push(`\tPlayAlertSound ${l.sound}`)
    if (l.beam) lines.push(`\tPlayEffect ${l.beam}`)
    if (l.icon) lines.push(`\tMinimapIcon ${l.icon}`)
  }
  return (r.off ? lines.map(x => `#${x}`) : lines).join('\n')
}

// A list of items split into price steps: each step's names, unpriced items
// at the lowest shown step, priced ones under the floor in `hide`.
export function priceSteps (names: string[], price: PriceOf2, divine: number | null, floor: number): { steps: Map<string, string[]>, rest: string[], hide: string[], unpriced: string[] } {
  const steps = new Map<string, string[]>(STEPS.map(s => [s.tier, []]))
  const rest: string[] = []
  const hide: string[] = []
  // No price at all (poe.ninja doesn't list it): shown loud, never hidden.
  const unpriced: string[] = []
  for (const n of names) {
    const p = price(n)
    if (p == null || !(p > 0)) { unpriced.push(n); continue }
    const step = stepOf2(p, divine, floor)
    if (step === 'e') rest.push(n)
    else if (step === 'exhide') hide.push(n)
    else steps.get(step)!.push(n)
  }
  return { steps, rest, hide, unpriced }
}

// The step a priced item gets: s..d by its share of a divine, 'exhide' under
// the floor, else 'e' (shown, the lowest step). No divine rate: 'e'.
export function stepOf2 (chaos: number, divine: number | null, floor: number): string {
  if (!divine || !(chaos > 0)) return 'e'
  const share = chaos / divine
  const step = STEPS.find(s => share >= s.from)
  return step ? step.tier : share < floor ? 'exhide' : 'e'
}

// Strictness' price floor for a group (league start lifts it for currency).
export function floorOf2 (type: string, level: number, start = false): number {
  return start && startShowsType(type) ? 0 : tune.floor[level] ?? 0
}

// Every priced group's type and items: the ones sticky steps hold.
export function pricedGroups2 (lists: Lists2): Array<{ type: string, names: string[] }> {
  return [
    { type: 'currency->splinter', names: lists.splinters },
    { type: 'currency->essence', names: lists.essences },
    { type: 'currency->catalysts', names: lists.catalysts },
    { type: 'currency->emotions', names: lists.emotions },
    { type: 'currency->omen', names: lists.omens },
    { type: 'currency', names: lists.currency },
    { type: 'sockets->general', names: lists.augments },
    { type: 'fragments->generic', names: lists.fragments },
    { type: 'specialcurrency->wombgifts', names: lists.wombgifts },
    { type: 'gems->lineage', names: lists.lineage }
  ]
}

// One priced group: steps s..d, then e (cheap, shown), then the unpriced
// (restex, shown with a beam), then exhide (hidden).
function pricedGroup (type: string, cls: string | null, names: string[], input: Own2Input, opts: { tiers?: Record<string, string> } = {}): Rule[] {
  if (!names.length) return []
  const floor = floorOf2(type, input.level, input.start)
  const { steps, rest, hide, unpriced } = priceSteps(names, input.price, input.divine, floor)
  const tierName = (t: string) => opts.tiers?.[t] ?? t
  const base = (list: string[]) => [...(cls ? [`Class == "${cls}"`] : []), `BaseType == ${q(list)}`]
  const out: Rule[] = []
  for (const s of STEPS) {
    const list = steps.get(s.tier)!
    if (list.length) out.push({ vis: 'Show', type, tier: tierName(s.tier), conds: base(list), look: LOOKS[s.tier] })
  }
  if (rest.length) out.push({ vis: 'Show', type, tier: tierName('e'), conds: base(rest), look: LOOKS.e })
  if (unpriced.length) out.push({ vis: 'Show', type, tier: tierName('restex'), conds: base(unpriced), look: LOOKS.unpriced })
  if (hide.length) out.push({ vis: 'Hide', type, tier: 'exhide', conds: base(hide), look: LOOKS.hidden })
  return out
}

export function ownRules2 (input: Own2Input): Rule[] {
  const { level, lists, price, divine } = input
  const out: Rule[] = []
  const inMaps = 'AreaLevel >= 65'

  out.push({ vis: 'Show', type: 'questlikeexception', tier: 'questitems', conds: ['Class == "Quest Items"'], look: LOOKS.c })

  // Twice corrupted and over-quality or over-socketed items: always worth a look.
  out.push({ vis: 'Show', type: 'exotic->state', tier: 'twicecorrupted', conds: ['TwiceCorrupted True'], look: LOOKS.b })
  // Over-socketed by class, as the live filter (own-base2.ts oversocketBlocks2).
  for (const [n, cls] of [[3, OVERSOCKET_3], [2, OVERSOCKET_2]] as Array<[number, string[]]>) {
    out.push({ vis: 'Show', type: 'exotic->exceptional', tier: `oversocket${n}`, conds: ['Corrupted False', 'Rarity Normal Magic Rare', `Sockets >= ${n}`, `Class == ${cls.map(c => `"${c}"`).join(' ')}`], look: LOOKS.c })
  }
  out.push({ vis: 'Show', type: 'exotic->exceptional', tier: 'overquality', conds: ['Rarity Normal Magic Rare', 'Quality >= 21'], look: LOOKS.c })

  // Exotic bases: odd or special bases worth a look at any rarity (ours, base-ranks2.json).
  const xr = BASE_RANKS2
  if (xr.x1.length) out.push({ vis: 'Show', type: 'exoticbases', tier: 'superexoticbases', conds: ['Rarity Normal Magic Rare', `BaseType == ${q(xr.x1)}`], look: LOOKS.exotic })
  if (xr.x2.length) out.push({ vis: 'Show', type: 'exoticbases', tier: 'pseudocrafts2', conds: ['Rarity Normal Magic Rare', `BaseType == ${q(xr.x2)}`], look: LOOKS.exotic2 })
  if (xr.breach.length) {
    out.push({ vis: 'Show', type: 'exoticbases', tier: 'commonexoticbaseshigh', conds: ['ItemLevel >= 82', 'Rarity Normal Magic', `BaseType == ${q(xr.breach)}`], look: LOOKS.exotic })
    if (level <= tune.breachLowUpTo) out.push({ vis: 'Show', type: 'exoticbases', tier: 'commonexoticbases', conds: ['Rarity Normal Magic', `BaseType == ${q(xr.breach)}`], look: LOOKS.breachLow })
  }

  // Uniques by their priciest unique on the base. Never hidden: an unpriced
  // unique might be the one you want.
  const bases = [...lists.uniquesOn.keys()].sort()
  const top: string[] = []
  const good: string[] = []
  for (const b of bases) {
    const best = Math.max(0, ...lists.uniquesOn.get(b)!.map(n => price(n) ?? 0))
    if (!divine || !best) continue
    if (best >= divine * 0.5) top.push(b)
    else if (best >= divine * 0.05) good.push(b)
  }
  if (top.length) out.push({ vis: 'Show', type: 'uniques', tier: 't1', conds: ['Rarity Unique', `BaseType == ${q(top)}`], look: LOOKS.unique1 })
  if (good.length) out.push({ vis: 'Show', type: 'uniques', tier: 't2', conds: ['Rarity Unique', `BaseType == ${q(good)}`], look: LOOKS.b })
  out.push({ vis: 'Show', type: 'uniques', tier: 'any', conds: ['Rarity Unique'], look: LOOKS.unique })

  out.push(...pricedGroup('currency->splinter', 'Stackable Currency', lists.splinters, input, { tiers: { s: 't1', a: 't2', b: 't3', c: 't4', d: 't5', e: 't5', restex: 't5' } }))
  out.push(...pricedGroup('currency->essence', 'Stackable Currency', lists.essences, input))
  out.push(...pricedGroup('currency->catalysts', 'Stackable Currency', lists.catalysts, input))
  out.push(...pricedGroup('currency->emotions', 'Stackable Currency', lists.emotions, input))
  out.push(...pricedGroup('currency->omen', 'Omen', lists.omens, input))
  out.push(...pricedGroup('currency', 'Stackable Currency', lists.currency, input))
  out.push(...pricedGroup('sockets->general', 'Augment', lists.augments, input))
  out.push(...pricedGroup('fragments->generic', null, lists.fragments, input))
  out.push(...pricedGroup('specialcurrency->wombgifts', 'Wombgifts', lists.wombgifts, input))
  if (lists.vaultKeys.length) out.push({ vis: 'Show', type: 'maplike->special', tier: 'vaultkeys', conds: [`BaseType == ${q(lists.vaultKeys)}`], look: LOOKS.b })
  out.push(...pricedGroup('gems->lineage', 'Support Gems', lists.lineage, input))

  // Uncut gems by level: 20 loud, 19 a step down, low ones hide in maps.
  if (lists.uncut.length) {
    const uncut = `BaseType == ${q(lists.uncut)}`
    out.push({ vis: 'Show', type: 'gems->uncut', tier: 'level20', conds: ['GemLevel >= 20', uncut], look: LOOKS.a })
    out.push({ vis: 'Show', type: 'gems->uncut', tier: 'level19', conds: ['GemLevel >= 19', uncut], look: LOOKS.b })
    const floor = tune.uncut[level] ?? 0
    if (floor > 0) out.push({ vis: 'Hide', type: 'gems->uncut', tier: 'exhide', conds: [`GemLevel < ${floor}`, inMaps, uncut], look: LOOKS.hidden })
    out.push({ vis: 'Show', type: 'gems->uncut', tier: 'any', conds: [uncut], look: LOOKS.e })
  }

  // Waystones: 15 and up loud, 11 to 14 a step down; ones well below the map
  // you're in hide from Uber strict.
  const gap = tune.waystoneGap[level] ?? 0
  if (gap > 0) {
    for (const t of lists.waystoneTiers) {
      // Tier t's map is area level 64 + t (tier 1 is 65); hide it from area
      // level 64 + t + gap, a map `gap` tiers higher.
      out.push({ vis: 'Hide', type: 'waystone->hiders', tier: `below_t${t}`, conds: ['Class == "Waystones"', `WaystoneTier == ${t}`, `AreaLevel >= ${64 + t + gap}`], look: LOOKS.hidden })
    }
  }
  for (const t of [...lists.waystoneTiers].reverse()) {
    const look = t >= 15 ? LOOKS.a : LOOKS.e
    out.push({ vis: 'Show', type: 'waystones', tier: `waystone_t${t}`, conds: ['Class == "Waystones"', `WaystoneTier == ${t}`], look })
  }

  // Gold: big piles loud, small ones hide in maps from Very strict.
  out.push({ vis: 'Show', type: 'gold', tier: 'stack3', conds: ['BaseType == "Gold"', 'StackSize >= 5000'], look: LOOKS.c })
  out.push({ vis: 'Show', type: 'gold', tier: 'stack2', conds: ['BaseType == "Gold"', 'StackSize >= 1000'], look: LOOKS.e })
  const goldFloor = tune.gold[level] ?? 0
  if (goldFloor > 0) out.push({ vis: 'Hide', type: 'gold', tier: 'exhide', conds: ['BaseType == "Gold"', `StackSize < ${goldFloor}`, inMaps], look: LOOKS.hidden })
  out.push({ vis: 'Show', type: 'gold', tier: 'any', conds: ['BaseType == "Gold"'], look: LOOKS.low })

  // Jewels and relics always show.
  if (lists.jewels.length) {
    out.push({ vis: 'Show', type: 'jewels->generic', tier: 'anyrare', conds: ['Rarity Rare', 'Class == "Jewels"'], look: LOOKS.rareTop })
    out.push({ vis: 'Show', type: 'jewels->generic', tier: 'anymagic', conds: ['Class == "Jewels"'], look: LOOKS.e })
  }
  if (lists.relics.length) out.push({ vis: 'Show', type: 'relics->generic', tier: 'any', conds: [`BaseType == ${q(lists.relics)}`], look: LOOKS.e })

  // Flasks and charms of 18 quality and up show anywhere.
  out.push({ vis: 'Show', type: 'endgame->charms', tier: 'qualitycharms', conds: ['Class == "Charms"', 'Quality >= 18'], look: LOOKS.e })
  out.push({ vis: 'Show', type: 'endgame->flasks', tier: 'qualityflasks', conds: ['Class == "Life Flasks" "Mana Flasks"', 'Quality >= 18'], look: LOOKS.e })
  // Any quality shows too, through Very strict.
  if (level < tune.qualityFlaskHideFrom) {
    out.push({ vis: 'Show', type: 'endgame->charms', tier: 'somequalitycharms', conds: ['Rarity Normal Magic', 'Class == "Charms"', 'Quality > 0'], look: LOOKS.plain })
    out.push({ vis: 'Show', type: 'endgame->flasks', tier: 'somequalityflasks', conds: ['Rarity Normal Magic', 'Class == "Life Flasks" "Mana Flasks"', 'Quality > 0'], look: LOOKS.plain })
  }

  // Rares by base rank (item level 65 and up): better bases keep showing
  // as strictness rises; in maps, a rare no rank shows hides from Regular.
  const gearClasses = [...lists.gear.keys()].sort()
  const rareGear = gearClasses.filter(c => !['Life Flasks', 'Mana Flasks', 'Charms'].includes(c))
  if (rareGear.length) {
    const cls = `Class == ${q(rareGear)}`
    out.push(...rareRules(level, rareGear))
    if (level >= tune.rareHideFrom) out.push({ vis: 'Hide', type: 'hidelayer', tier: 'raresendgame', conds: ['Rarity Rare', cls, inMaps], look: LOOKS.hidden })
    out.push({ vis: 'Show', type: 'rr', tier: 'any', conds: ['Rarity Rare', cls], look: LOOKS.rare })
  }

  // Normal and magic gear, flasks and charms: hidden in maps, shown while
  // levelling until Strict.
  if (gearClasses.length) {
    const cls = `Class == ${q(gearClasses)}`
    if (level >= tune.plainHideFrom) out.push({ vis: 'Hide', type: 'hidelayer', tier: 'normalmagicendgame', conds: ['Rarity Normal Magic', cls, inMaps], look: LOOKS.hidden })
    if (level >= tune.levellingHideFrom) out.push({ vis: 'Hide', type: 'hidelayer', tier: 'normalmagicleveling', conds: ['Rarity Normal Magic', cls], look: LOOKS.hidden })
    out.push({ vis: 'Show', type: 'leveling->normalmagic', tier: 'any', conds: ['Rarity Normal Magic', cls], look: LOOKS.plain })
    // Flasks and charms are never rare in PoE 2: any left are shown plain.
    out.push({ vis: 'Show', type: 'leveling->normalmagic', tier: 'flasks', conds: ['Class == "Life Flasks" "Mana Flasks" "Charms"'], look: LOOKS.plain })
  }

  // Anything no rule of ours knows shows pink, so it stands out.
  out.push({ vis: 'Show', type: 'anyremaining', tier: 'restex', conds: [], look: LOOKS.odd })
  return out
}

// The rare rules by base rank at a strictness. Same tags as NeverSink's
// (rr t1_top, rr->jewellery t2, ...), so your Gear page ranks land on ours.
function rareRules (level: number, rareGear: string[]): Rule[] {
  const ranks = BASE_RANKS2
  const out: Rule[] = []
  const jewels = [ranks.j1, ranks.j2, ranks.j3, ranks.j4]
  const jewelSteps = [['rr->jewelleryeg', 82, tune.jewellery82[level] ?? 0], ['rr->jewellery', 65, tune.jewellery65[level] ?? 0]] as const
  for (const [type, min, upTo] of jewelSteps) {
    jewels.forEach((list, i) => {
      if (!list.length) return
      out.push({ vis: 'Show', type, tier: `t${i + 1}`, conds: [`ItemLevel >= ${min}`, 'Rarity Rare', `BaseType == ${q(list)}`], look: LOOKS.rareJewel, off: i + 1 > upTo })
    })
  }
  const gearRanks = [ranks.r1, ranks.r2, ranks.r3, ranks.r4]
  const restClasses = rareGear.filter(c => !JEWELLERY.includes(c))
  for (const [bi, b] of RARE_BANDS.entries()) {
    const list = b.rank <= 4 ? gearRanks[b.rank - 1] : null
    if (list && !list.length) continue
    if (!list && !restClasses.length) continue
    const conds = [`ItemLevel >= ${b.min}`, ...(b.max != null ? [`ItemLevel <= ${b.max}`] : []), 'Rarity Rare', list ? `BaseType == ${q(list)}` : `Class == ${q(restClasses)}`]
    const look = b.min >= 82 && b.rank <= 2 ? LOOKS.rareGood : b.rank <= 2 || b.min <= 69 ? LOOKS.rare : LOOKS.rareLow
    out.push({ vis: 'Show', type: 'rr', tier: b.tier, conds, look, off: level > (tune.bandUpTo[bi] ?? b.upTo) })
  }
  return out
}

export const OWN2_HEADER = '# woke\'s own PoE 2 loot filter (shadow: judged beside NeverSink, not written to the game)'

export function ownFilter2Text (input: Own2Input): string {
  return [OWN2_HEADER, '', ...ownRules2(input).map(blockText)].join('\n\n') + '\n'
}
