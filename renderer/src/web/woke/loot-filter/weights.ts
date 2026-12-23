// Rare weights (beta): a second way to decide endgame rares, kept apart from
// NeverSink's tiers so it can be tuned without touching what works.
//
// Every unidentified rare of item level 68+ gets a weight: its base rank sets
// where it starts and each condition it has multiplies it (drop tier, item
// level, influence, links, corruption, size...). One line (`need`) decides:
// under it the rare hides, over it it shows, louder at ×4, ×16 and ×64 of it.
//
// The game's filter can't multiply, so compile() walks the conditions as a
// tree and writes one rule per branch whose every rare lands in the same step.
// Branches are written in order with the "none of these" branch last, and the
// rules sit above everything NeverSink has, so NeverSink never sees these rares.
// Off (the default), nothing is written and NeverSink decides as before.
// Identified rares and magic gear score by their mods (id-mods.ts) when the
// mod table is loaded; without it identified rares are left to NeverSink.
import { tuning } from './tuning'
import { baseRankTable } from './base-ranks'
import type { FilterAction, FilterBlock, FilterCondition, FilterDoc } from './parse'
import { allGearBases, baseInfo } from './gear-bases'
import { baseFacts } from './base-facts'
import { isPoe2Loot } from './loot-game'
import { GEAR_CLASS as GEAR_CLASS2 } from './gear-classes2'
import { OVERSOCKET } from './oversocket2'
import { GEAR_LOUD_DEFAULT, ID_ROWS, LOOK_CHANNELS, LOOK_LABEL, MARK_ROWS, ORDERED_ROWS, WEIGHT_LABEL, WEIGHT_TYPE, defaultWeights } from './weight-settings'
import type { LookChannel, LookKey, RankKey, WeightKey, WeightSettings } from './weight-settings'
import { MAX_MODS, countConds, minimalCounts } from './id-mods'
import { SPECIAL_ROWS } from './special-gear'
import { setItemStep } from './currency-edit'
import type { CurrencySettings, ItemEdit } from './currency-settings'
import type { IdGroup, IdRarity } from './id-mods'

export { WEIGHT_TYPE, WEIGHT_GROUPS, WEIGHT_ROWS, WEIGHT_LABEL, NEED_MIN, NEED_MAX, MARK_ROWS, ID_ROWS, ORDERED_ROWS, PIN_ROWS, LOUD_DEFAULT, LOOK_CHANNELS, LOOK_LABEL, LOOK_KEYS, LOOK_DEFAULT, RANK_KEYS, STAGE_NEED, GEAR_LADDER, gearRung, GEAR_NEED_DEFAULT, GEAR_LOUD_DEFAULT, loudOf, loudSaved, setLoud, defaultWeights, normalizeWeights, lineAt, lineOf, needAt, setLine, withLine } from './weight-settings'

// Kept out of weight-settings (startup JS): only the Rare weights tab uses them.
// The range one multiplier may take, given the others.
export function multRange (mult: Record<WeightKey, number>, key: WeightKey): [number, number] {
  let lo = MARK_ROWS.includes(key) || ID_ROWS.includes(key) ? 1 : 0
  let hi = 1000
  for (const row of ORDERED_ROWS) {
    const i = row.indexOf(key)
    if (i < 0) continue
    if (i > 0) lo = Math.max(lo, mult[row[i - 1]])
    if (i < row.length - 1) hi = Math.min(hi, mult[row[i + 1]])
  }
  return [lo, hi]
}
export type { LookChannel, LookKey, RankKey, WeightKey, WeightRow, WeightGroup, WeightSettings } from './weight-settings'

// ---- Steps (how loud) ---------------------------------------------------------

export type Step = 0 | 1 | 2 | 3 | 4
export const STEP_NAMES = ['Hidden', 'Small', 'Normal', 'Big, sound', 'Beam'] as const
// Normal, Big and Beam start where the level's ladder puts them (withLine,
// Guy 2026-11-30); the line decides what hides (Small starts there). A line
// on or over Normal means no Small at all (Very strict and up); a step
// pushed under the one below starts with it.
export function loudAt (need: number, loud: readonly number[] = GEAR_LOUD_DEFAULT): [number, number, number] {
  const n = Math.max(loud[0], need)
  const b = Math.max(loud[1], n)
  return [n, b, Math.max(loud[2], b)]
}
// Lines and rows are rounded when kept (4 digits, flask quality to 2 decimals),
// so a score that adds up to exactly the line could read a hair under it and
// land a step lower (Guy's Fix, 2026-12-24: PoE 2's +25 on a +25 line hid). A
// line is reached from 0.05 points below, so a drop that reads +25 of +25 shows.
const reached = (at: number) => at * (1 - 3.5e-3)
export function stepOf (weight: number, need: number, loud: readonly number[] = GEAR_LOUD_DEFAULT): Step {
  if (!(weight >= reached(need))) return 0
  const l = loudAt(need, loud)
  if (weight >= reached(l[2])) return 4
  if (weight >= reached(l[1])) return 3
  if (weight >= reached(l[0])) return 2
  return 1
}

const a = (key: string, ...args: Array<string | number>): FilterAction => ({ key, args: args.map(String) })

// How loud each step is: size, sound, beam, map icon. Colours come from the
// look channels (the score step's colours are one row there).
export function stepActions (step: Step): FilterAction[] {
  switch (step) {
    case 0: return [a('SetFontSize', 18), a('DisableDropSound', 'True')]
    case 1: return [a('SetFontSize', 32)]
    case 2: return [a('SetFontSize', 38)]
    // Gear's hexagon: green on Decent, purple on Big (Guy 2026-11-29: "decent
    // green and big purple"), the beam to match. Decent's ground is teal
    // since item level 86's lime text; the icon stays green.
    case 3: return [a('SetFontSize', 42), a('PlayAlertSound', 3, 300), a('MinimapIcon', 1, 'Green', 'Hexagon')]
    // Not red: red beams are kept for sure-profit drops (Guy 2026-11-27).
    // Sound 3, not 1: sound 1 was too close to Tink's 6 (Guy 2026-12-18).
    case 4: return [a('SetFontSize', 45), a('PlayAlertSound', 3, 300), a('PlayEffect', 'Purple'), a('MinimapIcon', 0, 'Purple', 'Hexagon')]
  }
}

// ---- A rare, as the weights see it ------------------------------------------

export type WeightRarity = 'Normal' | 'Magic' | 'Rare'
export const RARITY_KEY: Record<WeightRarity, WeightKey> = { Rare: 'wr', Magic: 'wm', Normal: 'wn' }

export interface WeightItem {
  // Rare when left out.
  rarity?: WeightRarity
  rank: RankKey
  // The base's extra score, in points, its class's included (settings.extra);
  // extraCls is the class's share.
  extra?: number
  extraCls?: number
  // 0: no drop tier, counted as tier 1.
  tier: number
  itemLevel: number
  influenced: boolean
  eldritch: boolean
  quality: number
  fractured: boolean
  synthesised: boolean
  fated: boolean
  mirrored: boolean
  abyssal: boolean
  strands: number
  enchanted: boolean
  crucible: boolean
  // PoE 2: one socket more than its class rolls (oversocket2.ts).
  extraSocket?: boolean
  links: number
  rgb: boolean
  // 'no' | no corrupted implicit | one | two or more.
  corruption: 'no' | 'plain' | 'implicit' | 'double'
  width: number
  height: number
  // An armour base under drop level 40.
  old: boolean
}

// ---- Per game -----------------------------------------------------------------
// The item level rows' thresholds: PoE 1's 68/75/83/86; PoE 2's maps start at
// 65 and its best mod tiers need 81 and 82 (mod-tiers.json).
export interface IlvlSteps { i68: number, i75: number, i83: number, i86: number }
const ILVL1: IlvlSteps = { i68: 68, i75: 75, i83: 83, i86: 86 }
const ILVL2: IlvlSteps = { i68: 65, i75: 75, i83: 81, i86: 82 }
export const ilvlSteps = (): IlvlSteps => isPoe2Loot() ? ILVL2 : ILVL1
// A row's name in this game: PoE 2's item level bands are its own.
const ILVL_LABEL2: Partial<Record<WeightKey, string>> = { i68: '65 to 74', i75: '75 to 80', i83: '81', i86: '82', w86: 'White or magic, ilvl 82' }
export const weightLabel = (k: WeightKey): string => (isPoe2Loot() ? ILVL_LABEL2[k] : undefined) ?? WEIGHT_LABEL[k]
// The rows PoE 2 has no condition for (links, influence, abyss, corrupted
// implicits...): they count ×1 there and the Gear tab hides them. Fractured
// counts in both (FracturedItem loads in PoE 2: Guy, 2026-12-15).
export const POE1_ONLY_ROWS: ReadonlySet<WeightKey> = new Set<WeightKey>(['l4', 'l5', 'l6', 'rgb', 'abyss', 'infl', 'eld', 'synth', 'fated', 'strand', 'cruc', 'ci'])
// And the other way: PoE 1's sockets are links, not an exceptional base's.
export const POE2_ONLY_ROWS: ReadonlySet<WeightKey> = new Set<WeightKey>(['xsock'])
export const rowInGame = (k: WeightKey): boolean => isPoe2Loot() ? !POE1_ONLY_ROWS.has(k) : !POE2_ONLY_ROWS.has(k)
// Look rows that read one game's mark only.
const POE1_ONLY_LOOKS: ReadonlySet<string> = new Set(['synth', 'infl', 'eld', 'abyss', 'l6', 'l5', 'cruc', 'strand', 'fated'])
const POE2_ONLY_LOOKS: ReadonlySet<string> = new Set(['xsock'])
export const lookInGame = (k: string): boolean => isPoe2Loot() ? !POE1_ONLY_LOOKS.has(k) : !POE2_ONLY_LOOKS.has(k)

// Whether anything differs from this game's defaults (the Defaults button).
// Rows and looks only the other game has don't count: nothing shows them here.
// `items`: the Loot tab's edits, which hold special gear's own steps.
export function weightsChanged (w: WeightSettings, items: Record<string, ItemEdit> = {}): boolean {
  const d = defaultWeights()
  const same = (a: readonly string[], b: readonly string[]) => a.join() === b.join()
  const pins = (l: readonly WeightKey[]) => l.filter(rowInGame).sort()
  const some = (l?: object) => Object.keys(l ?? {}).length > 0
  return w.need !== d.need || !same(pins(w.always), pins(d.always)) || some(w.off?.filter(rowInGame)) || some(w.cases) || some(w.caseOff) || some(w.caseAlways) || (!isPoe2Loot() && SPECIAL_ROWS.some(r => items[r.name]?.step != null)) ||
    w.loud.some((v, i) => v !== d.loud[i]) || LOOK_CHANNELS.some(ch => !same(w.look[ch.key].filter(lookInGame), d.look[ch.key].filter(lookInGame))) ||
    some(w.ranks) || some(w.extra) || (Object.keys(d.mult) as WeightKey[]).filter(rowInGame).some(k => w.mult[k] !== d.mult[k])
}
// Back to this game's defaults, in place. Weights on or off, single bases and flasks stay.
export function resetWeights (w: WeightSettings, loot?: Pick<CurrencySettings, 'items'>): void {
  const d = defaultWeights()
  w.look = d.look
  w.ranks = {}
  w.extra = undefined
  w.need = d.need
  w.lineV = d.lineV
  Object.assign(w.mult, d.mult)
  w.always = d.always
  w.off = []
  w.cases = {}
  w.caseOff = []
  w.caseAlways = []
  if (loot && !isPoe2Loot()) for (const r of SPECIAL_ROWS) if (loot.items[r.name]?.step != null) setItemStep(loot, r.name, null)
  w.loud = d.loud
}

// Every multiplier a rare has, base rank first.
export function termsOf (it: WeightItem): WeightKey[] {
  const out: WeightKey[] = baseTerms(it)
  out.push(RARITY_KEY[it.rarity ?? 'Rare'])
  const t = it.tier >= 2 && it.tier <= 5 ? it.tier : 1
  out.push(`${(it.rarity ?? 'Rare') === 'Rare' ? 't' : 'mt'}${t}` as WeightKey)
  const iv = ilvlSteps()
  out.push(it.itemLevel >= iv.i86 ? 'i86' : it.itemLevel >= iv.i83 ? 'i83' : it.itemLevel >= iv.i75 ? 'i75' : 'i68')
  if ((it.rarity ?? 'Rare') !== 'Rare' && it.itemLevel >= iv.i86) out.push('w86')
  if (it.corruption === 'double') out.push('dc')
  else if (it.corruption === 'implicit') out.push('ci')
  else if (it.corruption === 'plain') out.push('cp')
  if (it.links >= 6) out.push('l6')
  else if (it.links === 5) out.push('l5')
  else if (it.links === 4) out.push('l4')
  if (it.influenced) out.push('infl')
  if (it.eldritch) out.push('eld')
  if (it.quality > 20) out.push(`q${Math.min(30, Math.floor(it.quality))}` as WeightKey)
  if (it.fractured) out.push('fract')
  if (it.synthesised) out.push('synth')
  if (it.fated) out.push('fated')
  if (it.enchanted) out.push('ench')
  if (it.extraSocket) out.push('xsock')
  if (it.strands >= 70) out.push('strand')
  if (it.crucible) out.push('cruc')
  if (it.abyssal) out.push('abyss')
  if (it.rgb) out.push('rgb')
  if (it.mirrored) out.push('mirr')
  return out
}

// ---- Bases ------------------------------------------------------------------

// Endgame rare gear, as NeverSink's last rare hide rule names it.
// PoE 2's: every gear class but flasks and charms (gear-classes2.ts),
// with its three shield classes.
export const GEAR_CLASSES_POE2 = [...new Set([...Object.values(GEAR_CLASS2).filter(x => x !== 'Charms'), 'Tower Shields', 'Targes', 'Crest Shields'])].sort()
export const gearClasses = (): string[] => isPoe2Loot() ? GEAR_CLASSES_POE2 : GEAR_CLASSES
export const GEAR_CLASSES = ['Amulets', 'Belts', 'Body Armours', 'Boots', 'Bows', 'Claws', 'Daggers', 'Gloves', 'Helmets', 'One Hand Axes', 'One Hand Maces', 'One Hand Swords', 'Quivers', 'Rings', 'Rune Daggers', 'Sceptres', 'Shields', 'Staves', 'Thrusting One Hand Swords', 'Two Hand Axes', 'Two Hand Maces', 'Two Hand Swords', 'Wands', 'Warstaves']
// Old bases: armour pieces under drop level 40 (NeverSink hides them in maps).
const OLD_CLASSES = ['Body Armours', 'Boots', 'Gloves', 'Helmets']
export const OLD_DROP_LEVEL = 40
const INFLUENCES = ['Crusader', 'Elder', 'Hunter', 'Redeemer', 'Shaper', 'Warlord']

const c = (key: string, op: string, values: Array<string | number>): FilterCondition => ({ key, op, count: null, values: values.map(String) } as FilterCondition)

export type Rank = WeightItem['rank']
export interface BaseRanks { x1: string[], x2: string[], r1: string[], r2: string[], r3: string[] }

// Our own base lists (base-ranks.ts). A base takes the first list it's on.
export function baseRanks (): BaseRanks {
  const out: BaseRanks = { x1: [], x2: [], r1: [], r2: [], r3: [] }
  const seen = new Set<string>()
  const t = baseRankTable()
  for (const r of ['x1', 'x2', 'r1', 'r2', 'r3'] as const) {
    for (const b of t[r]) if (!seen.has(b)) { seen.add(b); out[r].push(b) }
  }
  return out
}

// One gear base, with what the weights read off it.
// was: the filter's rank, when you gave the base your own.
// extra: your extra score for this base and its class together, in points;
// extraCls: the class's share (none when left out).
export interface BaseRow { name: string, cls: string | null, rank: Rank, width: number, height: number, old: boolean, was?: Rank, extra?: number, extraCls?: number }
// What the cards call it.
export const EXTRA_LABEL = 'Extra score'
// Points as a multiplier: +10 is twice the score.
export const extraMult = (x: { extra?: number }): number => x.extra ? Math.pow(2, x.extra / 10) : 1

// Every rare gear base: the filter's ranked lists plus every other gear base
// the game has (rank "none"), with its size and age. `known` gives a base's
// filter Class and [drop level, width, height] when the app knows it.
export function baseTable (ranks: BaseRanks, gear: string[], known: (name: string) => { cls: string | null, facts?: readonly [number, number, number] }): BaseRow[] {
  const rankOf = new Map<string, Rank>()
  for (const r of ['x1', 'x2', 'r1', 'r2', 'r3'] as const) for (const n of ranks[r]) rankOf.set(n, r)
  const names = [...new Set([...rankOf.keys(), ...gear])].sort()
  const out: BaseRow[] = []
  for (const name of names) {
    const k = known(name)
    // Only gear the app knows: a jewel or flask on NeverSink's exotic list
    // isn't rare gear.
    if (!k.cls || !gearClasses().includes(k.cls)) continue
    const [drop, width, height] = k.facts ?? [0, 0, 0]
    out.push({ name, cls: k.cls, rank: rankOf.get(name) ?? 'r0', width, height, old: !!k.facts && !!k.cls && OLD_CLASSES.includes(k.cls) && drop < OLD_DROP_LEVEL })
  }
  return out
}

// The multipliers a base brings (rank, size, age).
export function baseTerms (b: Pick<BaseRow, 'rank' | 'width' | 'height' | 'old'>): WeightKey[] {
  const out: WeightKey[] = [b.rank]
  // An exotic base is worth its implicit, not its size or defences: never
  // Large or old (NeverSink shows them loud at any size, M8).
  const exotic = b.rank === 'x1' || b.rank === 'x2'
  if (b.width >= 2 && b.height >= 3) { if (!exotic) out.push('big') } else if (b.height === 1) out.push('tiny')
  if (b.old && !exotic) out.push('old')
  return out
}

// ---- The model's shape ------------------------------------------------------
//
// Always counted: the base (rank, size, old), drop tier, item level,
// corruption and mirrored. The rest are marks (links, influence, fractured,
// quality...): of those over ×1 only the biggest counts, so a fractured
// 6-link counts the 6-link, and only on a rare that isn't corrupted or
// mirrored. That keeps the filter to a sane number of rules, and a rare
// never shows louder than its full weight would say. Marks never go under
// ×1, and drop tiers and item levels stay in order (weight-settings.ts):
// either would multiply the rules or need rules the game can't write.

const T = (v: string) => c(v, '', ['True'])
const F = (v: string) => c(v, '', ['False'])

// The marks, each with how a rule says "has it".
interface Mark { key: WeightKey, yes: FilterCondition[] }
const MARKS: Mark[] = [
  { key: 'l6', yes: [c('LinkedSockets', '>=', [6])] },
  { key: 'l5', yes: [c('LinkedSockets', '', [5])] },
  { key: 'l4', yes: [c('LinkedSockets', '', [4])] },
  { key: 'infl', yes: [c('HasInfluence', '', INFLUENCES)] },
  { key: 'eld', yes: [c('HasSearingExarchImplicit', '>=', [1])] },
  { key: 'eld', yes: [c('HasEaterOfWorldsImplicit', '>=', [1])] },
  // Quality per %: 21 to 29 exactly, 30 and up.
  ...([21, 22, 23, 24, 25, 26, 27, 28, 29, 30]).map(n => ({ key: `q${n}` as WeightKey, yes: [c('Quality', n === 30 ? '>=' : '', [n])] })),
  { key: 'fract', yes: [T('FracturedItem')] },
  { key: 'synth', yes: [T('SynthesisedItem')] },
  { key: 'fated', yes: [T('Fated')] },
  { key: 'ench', yes: [T('AnyEnchantment')] },
  // An extra socket: by class, as the fixed rule says it (own-base2.ts).
  ...OVERSOCKET.map(([n, cls]) => ({ key: 'xsock' as WeightKey, yes: [c('Sockets', '>=', [n]), c('Class', '==', [...cls])] })),
  { key: 'strand', yes: [c('MemoryStrands', '>=', [70])] },
  { key: 'cruc', yes: [T('HasCruciblePassiveTree')] },
  { key: 'abyss', yes: [c('SocketGroup', '', ['A'])] },
  { key: 'rgb', yes: [c('SocketGroup', '', ['RGB'])] }
]
export const MARK_KEYS: ReadonlySet<WeightKey> = new Set(MARKS.map(x => x.key))

// "Hasn't this mark", for the marks a rule can say that of (identified gear
// with one scores by it, not by its mods). Abyss and R-G-B sockets can't be.
const MARK_NOT: Partial<Record<WeightKey, FilterCondition[]>> = {
  l6: [c('LinkedSockets', '<', [6])],
  l5: [c('LinkedSockets', '<', [5])],
  l4: [c('LinkedSockets', '<', [4])],
  infl: [c('HasInfluence', '', ['None'])],
  eld: [c('HasSearingExarchImplicit', '<', [1]), c('HasEaterOfWorldsImplicit', '<', [1])],
  ...Object.fromEntries([21, 22, 23, 24, 25, 26, 27, 28, 29, 30].map(n => [`q${n}`, [c('Quality', '<', [n])]])),
  fract: [F('FracturedItem')],
  synth: [F('SynthesisedItem')],
  fated: [F('Fated')],
  ench: [F('AnyEnchantment')],
  strand: [c('MemoryStrands', '<', [70])],
  cruc: [F('HasCruciblePassiveTree')]
}
// The conditions an identified item without any mark that counts meets.
// (Links: the fewest that count, so a 6-link isn't scored by mods when only
// 4-links count... it goes to the mark rules, which leave it at its base.)
export function idUnmarked (m: Record<WeightKey, number>): FilterCondition[] {
  const up = upMarks(m).filter(k => MARK_NOT[k])
  const links = (['l4', 'l5', 'l6'] as WeightKey[]).find(k => up.includes(k))
  // Quality per %, like links: under the lowest % that counts.
  const qual = up.find(k => /^q\d+$/.test(k))
  return [...(links ? MARK_NOT[links]! : []), ...(qual ? MARK_NOT[qual]! : []), ...up.filter(k => !k.startsWith('l') && !/^q\d+$/.test(k)).flatMap(k => MARK_NOT[k]!)]
}
// ---- Look channels: border, background, text colour ----------------------
// Each channel is a ranked list (settings.look): the first thing on it an
// item has paints that channel. Steps set loudness only. Written as Continue
// rules ahead of the steps, lowest rank first, so the top one's colour is the
// one that stays. 'score' is the step's own colour, so it's set by the step
// rules themselves; whatever ranks above it there is worked out per rule.
type RGBA = [number, number, number, number]
// One way an item has a look row, most general first (over-quality: brighter
// the more quality, since a filter can't thicken a border).
interface Alt { conds: FilterCondition[], rgb: RGBA, has: (it: WeightItem) => boolean }
const op = (rgb: [number, number, number]): RGBA => [...rgb, 255]
const RARITY_TEXT: Record<WeightRarity, RGBA> = { Normal: [200, 200, 200, 255], Magic: [136, 136, 255, 255], Rare: [255, 255, 119, 255] }
const RARITY_BG: Record<WeightRarity, RGBA> = { Normal: [42, 42, 42, 255], Magic: [26, 26, 64, 255], Rare: [46, 42, 8, 255] }
const rarityOf = (it: WeightItem): WeightRarity => it.rarity ?? 'Rare'
const termHas = (k: WeightKey) => (it: WeightItem) => termsOf(it).includes(k)
const mark = (k: WeightKey, yes: FilterCondition[], rgb: [number, number, number]): Alt => ({ conds: yes, rgb: op(rgb), has: termHas(k) })

// Exotic bases' text (Guy, 2026-11-28): the valuable ones (rank x1, worth
// about a divine or more) apart from the rest (x2).
export const EXOTIC_RGB: Record<'x1' | 'x2', [number, number, number]> = { x1: [255, 50, 200], x2: [255, 120, 180] }
// The ranked bases' lists (x1, x2 exotic; r1-r3, rj your ranks).
export interface ExoticLists { x1: string[], x2: string[], r1?: string[], r2?: string[], r3?: string[], rj?: string[] }
const ANY_EXOTIC: ExoticLists = { x1: ['x'], x2: ['x'], r1: ['x'], r2: ['x'], r3: ['x'], rj: ['x'] }
// The base rank in the text colour (Guy 2026-11-29): each rarity its own
// tints, rank 1 strongest. Rares gold to olive, magic blues, whites greys;
// no rank is the last but one, Don't care the dimmest.
type Tint = Record<'r1' | 'r2' | 'r3' | 'r0' | 'rj', [number, number, number]>
export const RANK_TINT: Record<WeightRarity, Tint> = {
  Rare: { r1: [255, 165, 0], r2: [255, 210, 40], r3: [255, 255, 119], r0: [190, 180, 60], rj: [150, 140, 50] },
  Magic: { r1: [60, 100, 255], r2: [100, 130, 255], r3: [136, 136, 255], r0: [120, 120, 200], rj: [100, 100, 160] },
  Normal: { r1: [255, 255, 255], r2: [225, 225, 225], r3: [200, 200, 200], r0: [150, 150, 150], rj: [110, 110, 110] }
}
const RANKED = ['rj', 'r3', 'r2', 'r1'] as const
// Guy's pick (2026-11-28, E1 + "border and white background, tink style"):
// a valuable exotic gets magenta text and border on white, above every other
// look row in every channel.
export const EXOTIC_TOP: Record<LookChannel, [number, number, number]> = { border: EXOTIC_RGB.x1, bg: [255, 255, 255], text: EXOTIC_RGB.x1 }
export function withTop (look: Record<LookChannel, readonly LookKey[]>): Record<LookChannel, readonly LookKey[]> {
  return { border: ['exotop', ...look.border], bg: ['exotop', ...look.bg], text: ['exotop', ...look.text] }
}

// `ranked`: the text by base rank; off where a score step splits the rule
// (one variant per rank list each would blow the filter up), the rarity's
// unranked tint there.
function lookAlts (k: Exclude<LookKey, 'score'>, ch: LookChannel, exotic: ExoticLists, ranked = true): Alt[] {
  if (!lookInGame(k)) return []
  switch (k) {
    case 'qual': return ([[24, [200, 110, 175]], [26, [235, 115, 200]], [28, [255, 122, 217]], [30, [255, 60, 210]]] as Array<[number, [number, number, number]]>)
      .map(([q, rgb]) => ({ conds: [c('Quality', '>=', [q])], rgb: op(rgb), has: (it: WeightItem) => it.quality >= q }))
    case 'synth': return [mark('synth', [T('SynthesisedItem')], [110, 170, 255])]
    // White (Guy 2026-11-29): the old tan read like the drop tier's gold.
    case 'fract': return [mark('fract', [T('FracturedItem')], [255, 255, 255])]
    case 'infl': return [mark('infl', [c('HasInfluence', '', INFLUENCES)], [190, 120, 255])]
    case 'eld': return [mark('eld', [c('HasSearingExarchImplicit', '>=', [1])], [255, 150, 40]), mark('eld', [c('HasEaterOfWorldsImplicit', '>=', [1])], [255, 150, 40])]
    case 'abyss': return [mark('abyss', [c('SocketGroup', '', ['A'])], [60, 200, 140])]
    case 'ench': return [mark('ench', [T('AnyEnchantment')], [180, 225, 255])]
    // The fixed rule's red (Guy's oversock2 pick). Not corrupted, as the pin.
    case 'xsock': return OVERSOCKET.map(([n, cls]) => mark('xsock', [c('Sockets', '>=', [n]), c('Class', '==', [...cls]), F('Corrupted')], [240, 0, 0]))
    case 'l6': return [mark('l6', [c('LinkedSockets', '>=', [6])], [130, 235, 130])]
    case 'cruc': return [mark('cruc', [T('HasCruciblePassiveTree')], [255, 110, 60])]
    case 'strand': return [mark('strand', [c('MemoryStrands', '>=', [70])], [120, 230, 230])]
    case 'l5': return [mark('l5', [c('LinkedSockets', '', [5])], [0, 240, 190])]
    case 'fated': return [mark('fated', [T('Fated')], [255, 205, 130])]
    case 'mirr': return [mark('mirr', [T('Mirrored')], [160, 200, 255])]
    // Drop tier 2 to 5 (5 the best): a gold edge, stronger each tier.
    case 'tier': return ([2, 3, 4, 5] as const).map(n => ({ conds: [c('UnidentifiedItemTier', '>=', [n])], rgb: op(TIER_EDGE[n]), has: (it: WeightItem) => it.tier >= n }))
    // Item level 86 rares (Guy 2026-11-29): lime, a colour nothing else uses.
    case 'i86': { const lv = ilvlSteps().i86; return [{ conds: [c('Rarity', '', ['Rare']), c('ItemLevel', '>=', [lv])], rgb: op(I86_RGB), has: (it: WeightItem) => rarityOf(it) === 'Rare' && it.itemLevel >= lv }] }
    case 'corr': return [{ conds: [T('Corrupted')], rgb: ch === 'border' ? [210, 40, 40, 255] : [90, 0, 0, 255], has: it => it.corruption !== 'no' }]
    case 'exotop': return exotic.x1.length ? [{ conds: [c('BaseType', '==', exotic.x1)], rgb: op(EXOTIC_TOP[ch]), has: (it: WeightItem) => it.rank === 'x1' }] : []
    case 'exotic': return (['x2', 'x1'] as const).filter(r => exotic[r].length)
      .map(r => ({ conds: [c('BaseType', '==', exotic[r])], rgb: op(EXOTIC_RGB[r]), has: (it: WeightItem) => it.rank === r }))
    // Text: the rarity's tint for an unranked base, then each rank's (the
    // last an item meets wins). The background keeps the plain rarity colour.
    case 'rarity': return (['Normal', 'Magic', 'Rare'] as WeightRarity[]).flatMap(r => ch !== 'text'
      ? [{ conds: [c('Rarity', '', [r])], rgb: ch === 'bg' ? RARITY_BG[r] : RARITY_TEXT[r], has: (it: WeightItem) => rarityOf(it) === r }]
      : [
          { conds: [c('Rarity', '', [r])], rgb: op(RANK_TINT[r].r0), has: (it: WeightItem) => rarityOf(it) === r },
          ...RANKED.filter(k => ranked && exotic[k]?.length).map(k => ({ conds: [c('Rarity', '', [r]), c('BaseType', '==', exotic[k]!)], rgb: op(RANK_TINT[r][k]), has: (it: WeightItem) => rarityOf(it) === r && it.rank === k }))
        ])
  }
}
export const I86_RGB: [number, number, number] = [190, 255, 0]
const TIER_EDGE: Record<2 | 3 | 4 | 5, [number, number, number]> = { 2: [90, 80, 30], 3: [150, 130, 40], 4: [210, 180, 50], 5: [255, 215, 0] }
const LOOK_ACTION: Record<LookChannel, string> = { border: 'SetBorderColor', bg: 'SetBackgroundColor', text: 'SetTextColor' }
// The score step's colour per channel (none: the step doesn't paint it).
const STEP_PAINT: Record<LookChannel, Array<RGBA | null>> = {
  border: [null, null, null, null, null],
  // Big: dark purple (Guy 2026-11-29: "blue isn't the right color for big
  // rares"; the edge stays for a special mark only). Decent: deep teal (Guy
  // 2026-11-29, so item level 86's lime text reads and it isn't special
  // gear's green).
  bg: [null, [35, 35, 35, 230], [20, 20, 0, 255], [0, 58, 72, 255], [47, 0, 74, 255]],
  text: [null, null, null, [0, 240, 190, 255], [255, 255, 255, 255]]
}
const paint = (ch: LookChannel, rgb: RGBA) => a(LOOK_ACTION[ch], ...rgb)
// Score paints this channel at every shown step: rows after it never show,
// and rows before it are worked out in the step rules (no Continue needed).
const scoreOwns = (list: readonly LookKey[], ch: LookChannel) => list.includes('score') && STEP_PAINT[ch].slice(1).every(Boolean)

// The colour this item gets in one channel at this step, if any.
function lookOf (it: WeightItem, ch: LookChannel, list: readonly LookKey[], step: Step): RGBA | null {
  for (const k of list) {
    if (k === 'score') {
      const s = STEP_PAINT[ch][step]
      if (s) return s
      continue
    }
    const split = list.includes('score') && STEP_PAINT[ch][step] && list.indexOf(k) < list.indexOf('score')
    const hits = lookAlts(k, ch, ANY_EXOTIC, !split).filter(x => x.has(it))
    if (hits.length) return hits[hits.length - 1].rgb
  }
  return null
}

// The step a rare lands on: its score's, or Small at least when a pinned
// row ("always show") is one of its terms.
// The multipliers in use: a row turned off counts as ×1 (a mark then has no
// rules at all), whatever was typed into it.
// In PoE 2 the rows it has no condition for count ×1 too.
const gameOff = (off: readonly WeightKey[] | undefined): readonly WeightKey[] => [...(off ?? []), ...(isPoe2Loot() ? POE1_ONLY_ROWS : POE2_ONLY_ROWS)]
// PoE 2's Large penalty counts from Very strict (Guy 2026-12-15): at Strict
// and below a 2x3 rank 2 drop shows as a 2x2 one would.
export const POE2_BIG_FROM = 4
const sizeFree = (w: { level?: number | null }) => isPoe2Loot() && w.level != null && w.level < POE2_BIG_FROM
export function liveMult (w: Pick<WeightSettings, 'mult'> & { off?: readonly WeightKey[], level?: number | null }): Record<WeightKey, number> {
  const off = gameOff(w.off)
  const big = sizeFree(w) && w.mult.big < 1
  if (!off.length && !big) return w.mult
  return { ...w.mult, ...Object.fromEntries(off.map(k => [k, 1])), ...(big ? { big: 1 } : {}) }
}
// Pins on rows that are off don't pin.
const livePins = (w: { always: readonly WeightKey[], off?: readonly WeightKey[] }) => { const off = gameOff(w.off); return off.length ? w.always.filter(k => !off.includes(k)) : w.always }
// Pins by level (Guy's picks on the strictness test page, 2026-12-02): a
// 6-link always shows, a 5-link through Strict, whatever its base (plain
// bases' hid in white and yellow maps). 6-socket items and every rare: by
// the tuning (tuning.ts socket6Until, rareUntil).
// A row set to count nothing (×1 or off) doesn't pin by level.
export function pinnedKeys (w: { always: readonly WeightKey[], off?: readonly WeightKey[], level?: number, mult?: Partial<Record<WeightKey, number>> }): WeightKey[] {
  const out = [...livePins(w)]
  const off = gameOff(w.off)
  const add = (k: WeightKey) => { if (!out.includes(k) && !off.includes(k) && (w.mult?.[k] ?? 2) > 1) out.push(k) }
  add('l6')
  if (w.level != null && w.level <= tuning().link5Until) add('l5')
  return out
}
// Through this level every rare shows (tuning.ts rareUntil). PoE 2 stops at
// Semi-strict in both tunings: its Strict follows Guy's rule (POE2_LADDER).
export const rareKeptUntil = () => isPoe2Loot() ? Math.min(2, tuning().rareUntil) : tuning().rareUntil
// Through this level a good drop tier shows at least Small (Guy 2026-12-16):
// rares from drop tier 3, magic items from 4 (a magic tier 3 is common).
export const TIER_KEPT_FROM: Readonly<Record<'Rare' | 'Magic', number>> = { Rare: 3, Magic: 4 }
export function tierKept (it: Pick<WeightItem, 'rarity' | 'tier'>, level: number | null | undefined): boolean {
  const r = it.rarity ?? 'Rare'
  return level != null && level <= tuning().tierKeptUntil && r !== 'Normal' && it.tier >= TIER_KEPT_FROM[r]
}
type StepSettings = Pick<WeightSettings, 'mult' | 'need' | 'always' | 'loud' | 'level'> & { off?: readonly WeightKey[] }
export function stepFor (it: WeightItem, w: StepSettings): Step {
  return stepper(w)(it)
}
// stepFor for many items at the same settings: the multipliers, marks and pins
// worked out once. Per item, copying every multiplier out of the settings cost
// the Gear page about 80 ms each time it opened (2026-12-23).
export function stepper (w: StepSettings): (it: WeightItem) => Step {
  const mult = { ...liveMult(w) }
  const up = upMarks(mult)
  const need = w.need
  const loud = [...w.loud]
  const rareKept = w.level != null && w.level <= rareKeptUntil()
  const softAll = w.level === 0 && tuning().softShowsAll
  const pins = pinnedKeys(w)
  return it => {
    const step = stepOf(weightOf(it, mult, up), need, loud)
    if (step === 0 && it.rarity === 'Rare' && rareKept) return 1
    if (step === 0 && tierKept(it, w.level)) return 1
    if (step === 0 && it.rarity !== 'Rare' && softAll) return 1
    if (step > 0 || !pins.length) return step
    const has = termsOf(it)
    return pins.some(k => has.includes(k)) ? 1 : 0
  }
}

// The look the filter gives this item at this step: the step's loudness and
// each channel's colour.
// A valuable exotic (Tink level, about a divine) gets Tink's red icon (gear's
// hexagon) and beam (Guy 2026-11-29), on the rules a score channel splits it out of.
const tinkIcon = (acts: FilterAction[]): FilterAction[] => [...acts.filter(x => x.key !== 'MinimapIcon' && x.key !== 'PlayEffect'), a('PlayEffect', 'Red'), a('MinimapIcon', 0, 'Red', 'Hexagon')]
const splitsTop = (look: Record<LookChannel, readonly LookKey[]>, step: Step) => LOOK_CHANNELS.some(x => look[x.key].includes('score') && STEP_PAINT[x.key][step])
export function weightLook (it: WeightItem, look: Record<LookChannel, readonly LookKey[]>, step: Step): FilterAction[] {
  if (step === 0) return stepActions(0)
  const out: FilterAction[] = []
  for (const ch of ['border', 'bg', 'text'] as LookChannel[]) {
    const rgb = lookOf(it, ch, withTop(look)[ch], step)
    if (rgb) out.push(paint(ch, rgb))
  }
  return [...out, ...(it.rank === 'x1' && splitsTop(look, step) ? tinkIcon(stepActions(step)) : stepActions(step))]
}

// The marks over ×1: of these only the biggest counts.
export function upMarks (m: Record<WeightKey, number>): WeightKey[] {
  return [...MARK_KEYS].filter(k => m[k] > 1)
}

// The multipliers that count for this rare, in table order.
export function countedTerms (it: WeightItem, mult: Record<WeightKey, number>, up: readonly WeightKey[] = upMarks(mult)): WeightKey[] {
  const all = termsOf(it)
  const plain = it.corruption === 'no' && !it.mirrored
  const ups = plain ? all.filter(k => up.includes(k)) : []
  const best = ups.length ? ups.reduce((x, k) => mult[k] > mult[x] ? k : x) : null
  const out = all.filter(k => !MARK_KEYS.has(k) || k === best)
  // A plain white crafting base: no mark counts, not an exotic. Magic has its
  // own drop tier rows instead (Guy 2026-12-01: magic never took a cut).
  if (it.rarity === 'Normal' && !best && it.rank !== 'x1' && it.rank !== 'x2') out.push('wc')
  return out
}

export function weightOf (it: WeightItem, mult: Record<WeightKey, number>, up?: readonly WeightKey[]): number {
  return countedTerms(it, mult, up).reduce((w, k) => w * mult[k], extraMult(it))
}

// An identified rare (Guy, 2026-11-29): its base rank (and the base's extra
// score) adds to its mods, as a
// good base with bad mods can still be worth picking up. A mark that counts
// (quality, fractured...) counts instead of the mods when it's worth more:
// adding both would take thousands of rules. `mods`: the mods' multiplier.
// No drop tier, item level or corruption.
export function idRareParts (it: WeightItem, mods: number, mult: Record<WeightKey, number>): { mark: WeightKey | null, byMark: boolean, weight: number } {
  const mark = countedTerms(it, mult).find(k => MARK_KEYS.has(k)) ?? null
  const byMark = !!mark && mult[mark] > mods
  return { mark, byMark, weight: mult[it.rank] * extraMult(it) * mult.idr * (byMark ? mult[mark!] : mods) }
}

// ---- Compiling to filter rules ----------------------------------------------

export interface Compiled {
  blocks: FilterBlock[]
  // Rules per step, Hidden first.
  perStep: number[]
  // Roughly how many characters the rules add to the filter file.
  chars: number
}

// One way a dimension can appear in a rule: the bits of its choices it lets
// through (a looser option has more), its conditions, and the multiplier it
// counts for.
interface Option { mask: number, conds: FilterCondition[], factor: number }

// "This one or better" for choices in a fixed order: `cond(k)` writes the
// first k+1; the loosest is always no condition. A set that isn't the first
// k+1 (multipliers out of order) is left to a looser one.
function cumulative (factors: number[], cond: (k: number) => FilterCondition[]): Option[] {
  const order = factors.map((f, i) => ({ f, i })).sort((x, y) => y.f - x.f || x.i - y.i)
  const out: Option[] = []
  let mask = 0
  order.forEach((o, k) => {
    mask |= 1 << o.i
    const isPrefix = order.slice(0, k + 1).every(x => x.i <= k)
    if (k === order.length - 1) out.push({ mask, conds: [], factor: o.f })
    else if (isPrefix) out.push({ mask, conds: cond(k), factor: o.f })
  })
  return out
}

// A split of the rares into parts a rule can name exactly, each with the
// multipliers it brings. `rest`: the last part has no condition, so the parts
// before it hide what they don't show.
// How a rule says a pinned row: one or more alternatives.
function pinConds (k: WeightKey, bases: BaseRow[]): FilterCondition[][] {
  if (k === 'x1' || k === 'x2' || k === 'r1' || k === 'r2' || k === 'r3') {
    const names = bases.filter(b => b.rank === k).map(b => b.name)
    return names.length ? [[c('BaseType', '==', names)]] : []
  }
  if (k === 'w86') return [[c('Rarity', '', ['Normal', 'Magic']), c('ItemLevel', '>=', [ilvlSteps().i86])]]
  // PoE 2: twice corrupted, or corrupted once (no corrupted-implicit count).
  if (isPoe2Loot() && (k === 'cp' || k === 'dc')) return [[T('Corrupted'), k === 'dc' ? T('TwiceCorrupted') : F('TwiceCorrupted')]]
  if (k === 'cp' || k === 'ci' || k === 'dc') return [[T('Corrupted'), c('CorruptedMods', k === 'dc' ? '>=' : '', [k === 'dc' ? 2 : k === 'ci' ? 1 : 0])]]
  if (k === 'mirr') return [[T('Mirrored')]]
  // A corrupted socket isn't an exceptional base's extra one (Alt+F's
  // pastedRare says the same): the pin's Small skips it.
  if (k === 'xsock') return MARKS.filter(x => x.key === k).map(x => [...x.yes, F('Corrupted')])
  return MARKS.filter(x => x.key === k).map(x => x.yes)
}

// Each rarity's drop tier rows, best first.
const RARE_TIERS: readonly WeightKey[] = ['t5', 't4', 't3', 't2', 't1']
const MAGIC_TIERS: readonly WeightKey[] = ['mt5', 'mt4', 'mt3', 'mt2', 'mt1']

const extraNote = (p: number) => `your ${p > 0 ? '+' : ''}${p}`

interface Split { parts: Array<{ conds: FilterCondition[], factor: number, note: string, tiers?: readonly WeightKey[], noTier?: boolean }>, rest?: boolean }

function splits (bases: BaseRow[], m: Record<WeightKey, number>): Split[] {
  const own = (keys: WeightKey[]) => keys.reduce((p, k) => p * m[k], 1)
  interface Group { keys: WeightKey[], names: string[], extra?: number }
  const groups = new Map<string, Group>()
  for (const b of bases) {
    const keys = baseTerms(b)
    const id = [...keys, ...(b.extra ? [b.extra] : [])].join('+')
    const g = groups.get(id) ?? { keys, names: [], extra: b.extra }
    g.names.push(b.name)
    groups.set(id, g)
  }
  const worth = (g: Group) => own(g.keys) * extraMult(g)
  // Groups worth the same share one rule.
  const byFactor = new Map<number, Group>()
  for (const g of groups.values()) {
    const f = worth(g)
    const into = byFactor.get(f)
    if (into) into.names.push(...g.names)
    else byFactor.set(f, { ...g, names: [...g.names] })
  }
  // The plain no-rank bases (most of them) are the rest: no list.
  const plain = own(['r0'])
  const gs = [...byFactor.entries()].filter(([f]) => f !== plain).map(([, g]) => g).sort((x, y) => worth(y) - worth(x))
  const name = (g: Group) => [...g.keys.map(k => WEIGHT_LABEL[k].toLowerCase()), ...(g.extra ? [extraNote(g.extra)] : [])].join(', ')
  return [
    {
      // Rares: unidentified only (identified ones have mods the rules can't
      // see, NeverSink's lists do). Magic and white share a rule when they're
      // worth the same.
      parts: [
        { conds: [c('Rarity', '', ['Rare']), F('Identified')], factor: m.wr, note: '', tiers: RARE_TIERS },
        ...(m.wm === m.wn
          ? [{ conds: [c('Rarity', '', ['Normal', 'Magic'])], factor: m.wm, note: 'white or magic', tiers: MAGIC_TIERS }]
          : [
              { conds: [c('Rarity', '', ['Magic'])], factor: m.wm, note: 'magic', tiers: MAGIC_TIERS },
              { conds: [c('Rarity', '', ['Normal'])], factor: m.wn, note: 'white', tiers: MAGIC_TIERS }
            ])
      ]
    },
    {
      parts: [
        { conds: [T('Mirrored')], factor: m.mirr, note: 'mirrored' },
        { conds: [F('Mirrored')], factor: 1, note: '' }
      ]
    },
    isPoe2Loot()
      ? {
          parts: [
            { conds: [T('Corrupted'), T('TwiceCorrupted')], factor: m.dc, note: 'double corrupted' },
            { conds: [T('Corrupted'), F('TwiceCorrupted')], factor: m.cp, note: 'plain corrupted' },
            { conds: [F('Corrupted')], factor: 1, note: '' }
          ]
        }
      : {
          parts: [
            { conds: [T('Corrupted'), c('CorruptedMods', '>=', [2])], factor: m.dc, note: 'double corrupted' },
            { conds: [T('Corrupted'), c('CorruptedMods', '', [1])], factor: m.ci, note: 'corrupted implicit' },
            { conds: [T('Corrupted'), c('CorruptedMods', '', [0])], factor: m.cp, note: 'plain corrupted' },
            { conds: [F('Corrupted')], factor: 1, note: '' }
          ]
        },
    {
      // Bases worth more than the rest come first, then the rest, then...
      // the lighter ones must come before the rest too (a rule can't say "not
      // on this list"), and hide what they don't show. A base the app doesn't
      // know counts as a plain one.
      rest: true,
      parts: [
        ...gs.map(g => ({ conds: [c('BaseType', '==', g.names)], factor: worth(g), note: name(g) })),
        { conds: [], factor: plain, note: '' }
      ]
    }
  ]
}

// Unidentified rares, and white or magic gear: the two kinds a rule can name.
// Identified rares too when their mods are scored.
const SCOPES = (ids = false): FilterCondition[][] => [
  [c('Rarity', '', ['Rare']), F('Identified')],
  [c('Rarity', '', ['Normal', 'Magic'])],
  ...(ids ? [[c('Rarity', '', ['Rare']), T('Identified')]] : [])
]

// The gear the rules cover (with one of SCOPES, or the rarity split).
const BASE_CONDS = (): FilterCondition[] => [
  c('Rarity', '', ['Normal', 'Magic', 'Rare']),
  c('ItemLevel', '>=', [ilvlSteps().i68]),
  c('Class', '==', gearClasses())
]

// The rares are split into parts a rule can name exactly (mirrored or not,
// corruption, base group). In each part, a step's rules are the rares heavy
// enough for it, loudest step first (louder ones are already taken above).
// Drop tier, item level and the biggest mark are tried best first ("this
// one", "this one or better"...), each counted at its lowest multiplier, so a
// rule never shows a rare that's too light. A rule another kept rule covers
// is dropped.
// Whether a rule's conditions settle an item having these: 'yes' (always),
// 'no' (never) or '?' (can't tell).
const eqOp = (o: string) => o === '' || o === '=' || o === '=='
// `inX`: whether x's list has a value (a set per list for one compile: the
// exotic base lists run to hundreds of names, asked thousands of times).
type InList = (x: FilterCondition, v: string) => boolean
const inPlain: InList = (x, v) => x.values.includes(v)
function implies (r: FilterCondition, x: FilterCondition, inX: InList): boolean {
  if (eqOp(r.op) && eqOp(x.op)) return r.values.every(v => inX(x, v))
  if (x.op === '>=') {
    const n = Number(x.values[0])
    if (r.op === '>=') return Number(r.values[0]) >= n
    if (eqOp(r.op)) return r.values.every(v => Number(v) >= n)
  }
  return false
}
function clashes (r: FilterCondition, x: FilterCondition, inX: InList): boolean {
  if (eqOp(r.op) && eqOp(x.op)) return !r.values.some(v => inX(x, v))
  if (x.op === '>=' && eqOp(r.op)) return r.values.every(v => Number(v) < Number(x.values[0]))
  if (eqOp(x.op) && r.op === '>=') return x.values.every(v => Number(v) < Number(r.values[0]))
  return false
}
function know (rule: FilterCondition[], alt: FilterCondition[], inX: InList = inPlain): 'yes' | 'no' | '?' {
  let all = true
  for (const x of alt) {
    const same = rule.filter(r => r.key === x.key)
    if (same.some(r => clashes(r, x, inX))) return 'no'
    if (!same.some(r => implies(r, x, inX))) all = false
  }
  return all ? 'yes' : '?'
}

export function compileWeights (wIn: WeightSettings, bases: BaseRow[], ids: IdGroup[] = []): Compiled {
  const w = gameOff(wIn.off).length || sizeFree(wIn) ? { ...wIn, mult: liveMult(wIn), always: [...livePins(wIn)] } : wIn
  const m = w.mult
  const up = upMarks(m)
  const listSets = new WeakMap<readonly string[], Set<string>>()
  // A list set is made once per list: lookAlts is asked once per look key
  // and channel, so its lists are the same arrays all through the compile.
  const inX: InList = (x, v) => {
    if (x.values.length < 16) return x.values.includes(v)
    let set = listSets.get(x.values)
    if (!set) listSets.set(x.values, set = new Set(x.values))
    return set.has(v)
  }
  const iv = ilvlSteps()
  const ILVL: Array<[number, WeightKey]> = [[iv.i86, 'i86'], [iv.i83, 'i83'], [iv.i75, 'i75'], [iv.i68, 'i68']]
  // Drop tier and item level, for one rarity's tier rows (best first).
  // On white and magic gear ilvl 86 also counts the crafting-base row.
  // Identified items have no drop tier (counted as tier 1).
  const dimsFor = (tiers: readonly WeightKey[], noTier = false) => {
    const craft = tiers === MAGIC_TIERS ? m.w86 : 1
    const opts: Option[][] = [
      ...(noTier ? [] : [cumulative(tiers.map(t => m[t]), k => [c('UnidentifiedItemTier', '>=', [5 - k])])]),
      cumulative(ILVL.map(x => m[x[1]] * (x[1] === 'i86' ? craft : 1)), k => [c('ItemLevel', '>=', [ILVL[k][0]])])
    ]
    // No drop tier counts as tier 1.
    const t1 = noTier ? m[tiers[tiers.length - 1]] : 1
    const full = opts.map(o => o[o.length - 1].mask)
    const lo: number[] = []
    const hi: number[] = []
    lo[opts.length] = t1
    hi[opts.length] = t1
    for (let i = opts.length - 1; i >= 0; i--) {
      const fs = opts[i].map(o => o.factor)
      lo[i] = lo[i + 1] * Math.min(...fs)
      hi[i] = hi[i + 1] * Math.max(...fs)
    }
    return { opts, full, lo, hi }
  }
  type Dims = ReturnType<typeof dimsFor>

  const blocks: FilterBlock[] = []
  const perStep = [0, 0, 0, 0, 0]
  let chars = 0
  const look = withTop(w.look)
  const named = (r: string) => bases.filter(b => b.rank === r).map(b => b.name)
  const exotic: ExoticLists = { x1: named('x1'), x2: named('x2'), r1: named('r1'), r2: named('r2'), r3: named('r3'), rj: named('rj') }
  const altsSeen = new Map<string, Alt[]>()
  const altsFor = (k: Exclude<LookKey, 'score'>, ch: LookChannel, ranked: boolean): Alt[] => {
    const key = `${k}|${ch}|${ranked ? 1 : 0}`
    let alts = altsSeen.get(key)
    if (!alts) altsSeen.set(key, alts = lookAlts(k, ch, exotic, ranked))
    return alts
  }
  // Where the step rules paint a channel themselves ('score' on its list),
  // rows ranked above it: an item that has one gets that colour instead. A
  // rule that can't tell is split: first the ones that have it, then the rest.
  // `top`: the variant is a valuable exotic's (it gets Tink's red star).
  type Variant = { conds: FilterCondition[], acts: FilterAction[], top?: boolean }
  const variants = (conds: FilterCondition[], step: Step, chans: LookChannel[]): Variant[] => {
    if (!chans.length) return [{ conds, acts: [] }]
    const [ch, ...more] = chans
    const list = look[ch]
    const out: Variant[] = []
    const tail = (cs: FilterCondition[], rgb: RGBA, top = false) => variants(cs, step, more).map(v => ({ conds: v.conds, acts: [paint(ch, rgb), ...v.acts], top: top || v.top }))
    const rule = [...BASE_CONDS(), ...conds]
    for (const k of list.slice(0, list.indexOf('score'))) {
      if (k === 'score') break
      for (const alt of [...altsFor(k, ch, false)].reverse()) {
        const got = know(rule, alt.conds, inX)
        if (got === 'no') continue
        if (got === 'yes') return [...out, ...tail(conds, alt.rgb, k === 'exotop')]
        out.push(...tail([...conds, ...alt.conds], alt.rgb, k === 'exotop'))
      }
    }
    return [...out, ...tail(conds, STEP_PAINT[ch][step]!)]
  }
  const emit = (conds: FilterCondition[], step: Step, note: string) => {
    const chans = LOOK_CHANNELS.map(x => x.key).filter(ch => look[ch].includes('score') && STEP_PAINT[ch][step])
    for (const v of step === 0 ? [{ conds, acts: [] as FilterAction[] } as Variant] : variants(conds, step, chans)) push(v.conds, step, note, v.acts, v.top)
  }
  const push = (conds: FilterCondition[], step: Step, note: string, paints: FilterAction[], top = false) => {
    perStep[step]++
    // A rule with a base list doesn't need the class list.
    const listed = conds.some(x => x.key === 'BaseType' || x.key === 'Class')
    const all = [...BASE_CONDS().filter(x => !(listed && x.key === 'Class')), ...conds].map(x => ({ ...x, values: [...x.values] }))
    chars += all.reduce((n, x) => n + x.key.length + 12 + x.values.reduce((k, v) => k + v.length + 3, 0), 120)
    blocks.push({
      kind: 'block',
      index: -1,
      line: 1,
      visibility: step === 0 ? 'Hide' : 'Show',
      disabled: false,
      comment: `$type->${WEIGHT_TYPE} $tier->s${step} woke: rare weights, ${STEP_NAMES[step].toLowerCase()}${note ? `: ${note}` : ''}`,
      type: WEIGHT_TYPE,
      tier: `s${step}`,
      conditions: all,
      actions: [...paints, ...(top ? tinkIcon(stepActions(step)) : stepActions(step))],
      continue: false,
      section: '[[0050]] Rare weights (woke)',
      subsection: '',
      raw: [],
      dirty: true,
      added: true
    } as FilterBlock)
  }

  // Where each step starts: Small at the line, the louder ones at their own
  // weight (never under the line).
  const louds = loudAt(w.need, w.loud)
  const atOf = (step: Step) => reached(step === 1 ? w.need : louds[step - 2])
  // The rules for one part.
  const part = (prefix: FilterCondition[], start: number, note: string, { opts, full, lo, hi }: Dims) => {
    if (start * hi[0] < atOf(1)) return
    for (const step of [4, 3, 2, 1] as Step[]) {
      const at = atOf(step)
      if (step < 4 && at === atOf((step + 1) as Step)) continue
      const rules: Array<{ masks: number[], conds: FilterCondition[] }> = []
      const picked: number[] = []
      const walk = (i: number, weight: number) => {
        if (weight * hi[i] < at) return
        if (weight * lo[i] >= at) {
          // Only rules that can't be loosened on any dimension and stay over.
          for (let d = 0; d < i; d++) {
            const o = opts[d][picked[d]]
            const looser = opts[d].slice(picked[d] + 1).find(x => (x.mask & o.mask) === o.mask)
            if (looser && weight / o.factor * looser.factor * lo[i] >= at) return
          }
          rules.push({ masks: [...picked.map((k, d) => opts[d][k].mask), ...full.slice(i)], conds: picked.flatMap((k, d) => opts[d][k].conds) })
          return
        }
        for (let k = opts[i].length - 1; k >= 0; k--) {
          const o = opts[i][k]
          if (weight * o.factor * hi[i + 1] < at) continue
          picked.push(k)
          walk(i + 1, weight * o.factor)
          picked.pop()
        }
      }
      walk(0, start)
      const loose = (r: { masks: number[] }) => r.masks.reduce((n, x) => n + popcount(x), 0)
      rules.sort((p, q) => loose(q) - loose(p))
      const kept: typeof rules = []
      for (const r of rules) {
        if (kept.some(k => k.masks.every((x, d) => (x & r.masks[d]) === r.masks[d]))) continue
        kept.push(r)
      }
      for (const r of kept) emit([...prefix, ...r.conds], step, note)
    }
  }

  // The look channels' Continue rules, lowest rank first (the last one an
  // item meets is the colour it keeps).
  for (const ch of LOOK_CHANNELS.map(x => x.key)) {
    const list = look[ch]
    if (scoreOwns(list, ch)) continue
    for (const k of [...list].reverse()) {
      if (k === 'score') continue
      for (const alt of altsFor(k, ch, true)) {
        for (const scope of SCOPES(ids.length > 0)) {
          if (know([...BASE_CONDS(), ...scope], alt.conds, inX) === 'no') continue
          const conds = [...BASE_CONDS(), ...scope, ...alt.conds].map(x => ({ ...x, values: [...x.values] }))
          chars += 160 + alt.conds.reduce((n, x) => n + x.values.reduce((q, v) => q + v.length + 3, 0), 0)
          blocks.push({
            kind: 'block',
            index: -1,
            line: 1,
            visibility: 'Show',
            disabled: false,
            comment: `$type->${WEIGHT_TYPE} $tier->deco woke: rare weights, ${ch === 'bg' ? 'background' : ch} for ${LOOK_LABEL[k].toLowerCase()}`,
            type: WEIGHT_TYPE,
            tier: 'deco',
            conditions: conds,
            actions: [paint(ch, alt.rgb)],
            continue: true,
            section: '[[0050]] Rare weights (woke)',
            subsection: '',
            raw: [],
            dirty: true,
            added: true
          } as FilterBlock)
        }
      }
    }
  }

  const ss = splits(bases, m)
  // Pinned rows ("always show"): what reaches a Hide with one of them shows
  // Small instead (louder ones were shown above already).
  const pins: Array<{ k: WeightKey | null, conds: FilterCondition[], label: string }> = pinnedKeys(w).flatMap(k => pinConds(k, bases).map(conds => ({ k, conds, label: WEIGHT_LABEL[k].toLowerCase() })))
  // A base set to Always show (Guy's R1 card): its rares pin like a row.
  const baseAlways = Object.keys(w.bases ?? {}).filter(n => w.bases[n] === 'always')
  if (baseAlways.length) pins.push({ k: null, conds: [c('Rarity', '', ['Rare']), c('BaseType', '==', baseAlways)], label: 'this base' })
  // Every 6-socket item, whatever its base, through the tuning's level.
  if (w.level != null && w.level <= tuning().socket6Until) pins.push({ k: null, conds: [c('Sockets', '>=', [6])], label: '6 sockets' })
  if (w.level != null && w.level <= rareKeptUntil()) pins.push({ k: null, conds: [c('Rarity', '', ['Rare'])], label: 'every rare at this Strictness' })
  if (w.level != null && w.level <= tuning().tierKeptUntil) {
    for (const r of ['Rare', 'Magic'] as const) pins.push({ k: null, conds: [c('Rarity', '', [r]), c('UnidentifiedItemTier', '>=', [TIER_KEPT_FROM[r]])], label: `${r.toLowerCase()} of drop tier ${TIER_KEPT_FROM[r]}+` })
  }
  // A tuning whose Soft shows white and magic gear (neither does now).
  if (w.level === 0 && tuning().softShowsAll) pins.push({ k: null, conds: [c('Rarity', '', ['Normal', 'Magic'])], label: 'white and magic at Soft' })
  const bare = new Set<WeightKey>()
  const hide = (pre: FilterCondition[], note: string) => {
    const plain = pre.some(x => x.key === 'Corrupted' && x.values[0] === 'False') && pre.some(x => x.key === 'Mirrored' && x.values[0] === 'False') && !pre.some(x => x.key === 'Identified' && x.values[0] === 'True')
    const always = (label: string) => `${note ? `${note}, ` : ''}always: ${label}`
    for (const p of pins) {
      // A mark's pin after its own rules (below) already took what reaches here.
      if (plain && p.k && bare.has(p.k)) continue
      // Only where the pin can meet this Hide (a 5-link pin never meets a
      // 6-link Hide, an exotic base never a plain base's list).
      const conds = joinConds(pre, p.conds)
      if (!conds) continue
      // Everything here has it: Small instead of the Hide.
      if (JSON.stringify(conds) === JSON.stringify(pre)) { emit(pre, 1, always(p.label)); return }
      emit(conds, 1, always(p.label))
    }
    emit(pre, 0, note)
  }
  const ups = MARKS.filter(x => up.includes(x.key)).sort((p, q) => m[q.key] - m[p.key])
  // A base set to Always hide (Guy's R1 card): its rares hide before any
  // score rule sees them. Never (Base ranks) hides its white and magic ones
  // too. In maps only, and under the special cases' rules (PoE 1): a white
  // influenced one, or a rare while levelling, still shows by its own rule.
  const baseNever = Object.keys(w.bases ?? {}).filter(n => w.bases[n] === 'never')
  if (baseNever.length) emit([c('Rarity', '', ['Normal', 'Magic', 'Rare']), c('BaseType', '==', baseNever)], 0, 'never: these bases')
  const baseOff = Object.keys(w.bases ?? {}).filter(n => w.bases[n] === 'off')
  if (baseOff.length) emit([c('Rarity', '', ['Rare']), c('BaseType', '==', baseOff)], 0, 'always hide: these bases')
  const ptsOf = (x: number) => x > 0 ? 10 * Math.log2(x) : -Infinity
  // Identified rares (Guy, 2026-11-29): their base rank's points plus their
  // mods', or plus their biggest mark's when that's more (idRareParts),
  // loudest step first. Each rule counts one rank and the mods or one mark,
  // so it never counts more than the item has. Ranks worth more than a
  // plain base first, then the lighter ones (each hides what it didn't show,
  // so the plain rules don't count it heavier), then the plain ones. What
  // shows nowhere hides with the rest.
  if (ids.length) {
    const own = ptsOf(m.idr)
    const idc = [c('Rarity', '', ['Rare']), T('Identified')]
    const marks = [
      ...ups.map(x => ({ conds: [...x.yes, F('Corrupted'), F('Mirrored')], pts: ptsOf(m[x.key]), note: WEIGHT_LABEL[x.key].toLowerCase() })),
      { conds: [] as FilterCondition[], pts: 0, note: '' }
    ]
    // Base rank only (size and age are about an unidentified base's rolls).
    // An extra score of its own counts with the rank.
    const byF = new Map<number, { names: string[], notes: Set<string> }>()
    for (const r of ['x1', 'x2', 'r1', 'r2', 'r3', 'r0', 'rj'] as const) {
      for (const x of bases) {
        const f = m[r] * extraMult(x)
        if (x.rank !== r || f === m.r0) continue
        const g = byF.get(f) ?? { names: [], notes: new Set() }
        g.names.push(x.name)
        g.notes.add(WEIGHT_LABEL[r].toLowerCase() + (x.extra ? ` ${extraNote(x.extra)}` : ''))
        byF.set(f, g)
      }
    }
    const groups = [...byF.entries()].sort((x, y) => y[0] - x[0]).map(([f, g]) => ({ conds: [c('BaseType', '==', g.names)], factor: f, note: [...g.notes].join(', ') }))
    const plain = { conds: [] as FilterCondition[], factor: m.r0, note: '' }
    // A rule for some classes lists only their bases (none: no rule).
    const clsOf = new Map(bases.map(x => [x.name, x.cls]))
    const inClasses = (gconds: FilterCondition[], classes: readonly string[]): FilterCondition[] | null => {
      if (!gconds.length) return []
      const names = gconds[0].values.filter(n => classes.includes(clsOf.get(n) ?? ''))
      return names.length ? [c('BaseType', '==', names)] : null
    }
    const k1 = (g: IdGroup) => g.levels.filter(l => l.pts >= ptsOf(m.ig1) - 1e-6).length
    const rules = (gconds: FilterCondition[], gpts: number, gnote: string) => {
      const done = new Set<number>()
      for (const step of [4, 3, 2, 1] as Step[]) {
        const at = atOf(step)
        if (step < 4 && at === atOf((step + 1) as Step)) continue
        marks.forEach((mk, i) => {
          if (done.has(i)) return
          const need = ptsOf(at) - own - gpts - mk.pts
          const note = ['identified rare', gnote, mk.note].filter(Boolean).join(', ')
          // The base and mark alone are enough: any mods.
          if (need <= 1e-9) { emit([...idc, ...gconds, ...mk.conds], step, note); done.add(i); return }
          if (mk.pts) return
          for (const g of ids) {
            const gc = inClasses(gconds, g.classes)
            if (!gc) continue
            for (const counts of minimalCounts(g.levels.map(l => l.pts), need, MAX_MODS.Rare)) {
              const n = counts[counts.length - 1]
              emit([...idc, c('Class', '==', g.classes), ...gc, ...mk.conds, ...countConds(g, counts)], step, `${note}, ${n} mod${n === 1 ? '' : 's'}`)
            }
          }
        })
      }
      // Great mod pinned: one is enough for Small (louder ones went above).
      if (!w.always.includes('ig1')) return
      for (const g of ids) {
        const k = k1(g)
        const gc = inClasses(gconds, g.classes)
        if (k && gc) emit([...idc, c('Class', '==', g.classes), ...gc, ...countConds({ ...g, levels: g.levels.slice(0, k) }, g.levels.slice(0, k).map((_, j) => j === k - 1 ? 1 : 0))], 1, `identified rare, always: ${WEIGHT_LABEL.ig1.toLowerCase()}`)
      }
    }
    const heavy = groups.filter(p => p.factor > plain.factor)
    const light = groups.filter(p => p.factor < plain.factor)
    for (const p of heavy) rules(p.conds, ptsOf(p.factor), p.note)
    for (const p of light) {
      rules(p.conds, ptsOf(p.factor), p.note)
      hide([...idc, ...p.conds], `identified rare, ${p.note}`)
    }
    rules([], ptsOf(plain.factor), '')
  }
  // Identified magic: its mods' points over the rarity's own, loudest step
  // first; what doesn't show goes on to the base rules below (its base can
  // still make it worth it). An item with a mark that counts (6-link,
  // influence, fractured...) skips these and scores like an unidentified
  // one, so its mark is never lost.
  const unmarked = idUnmarked(m)
  for (const g of ids) {
    const levels = g.levels.map(l => l.pts)
    for (const rarity of ['Magic'] as IdRarity[]) {
      const own = ptsOf(m[rarity === 'Rare' ? 'idr' : 'idm'])
      for (const step of [4, 3, 2, 1] as Step[]) {
        const at = atOf(step)
        if (step < 4 && at === atOf((step + 1) as Step)) continue
        // Magic needs one counted mod at least (its rarity alone is its base's call).
        const need = rarity === 'Magic' ? Math.max(ptsOf(at) - own, 1e-3) : ptsOf(at) - own
        for (const counts of minimalCounts(levels, need, MAX_MODS[rarity])) {
          const n = counts[counts.length - 1]
          // Magic its rarity alone shows is left to its base's rules.
          if (rarity === 'Magic' && !n) continue
          emit([c('Rarity', '', [rarity]), T('Identified'), c('Class', '==', g.classes), ...unmarked, ...(rarity === 'Magic' && m.w86 > 1 ? [c('ItemLevel', '<', [ilvlSteps().i86])] : []), ...countConds(g, counts)], step, `identified ${rarity.toLowerCase()}, ${n} mod${n === 1 ? '' : 's'}`)
        }
      }
      // Great mod pinned: one is enough for Small (louder ones went above).
      const k = g.levels.filter(l => l.pts >= ptsOf(m.ig1) - 1e-6).length
      if (w.always.includes('ig1') && k) {
        const counts = g.levels.slice(0, k).map((_, j) => j === k - 1 ? 1 : 0)
        emit([c('Rarity', '', [rarity]), T('Identified'), c('Class', '==', g.classes), ...unmarked, ...countConds({ ...g, levels: g.levels.slice(0, k) }, counts)], 1, `identified ${rarity.toLowerCase()}, always: ${WEIGHT_LABEL.ig1.toLowerCase()}`)
      }
    }
  }

  const rareDims = dimsFor(RARE_TIERS)
  const walkSplits = (list: Split[], i: number, prefix: FilterCondition[], start: number, notes: string[], dims = rareDims) => {
    if (i === list.length) { part(prefix, start, notes.filter(Boolean).join(', '), dims); return }
    const sp = list[i]
    const rest = sp.parts[sp.parts.length - 1].factor
    sp.parts.forEach((p, k) => {
      const pre = [...prefix, ...p.conds]
      walkSplits(list, i + 1, pre, start * p.factor, [...notes, p.note], p.tiers ? dimsFor(p.tiers, p.noTier) : dims)
      // A part before a "rest" that's lighter than the rest hides what it
      // didn't show, so the rest doesn't count it heavier than it is.
      if (sp.rest && k < sp.parts.length - 1 && p.factor < rest) hide(pre, [...notes, p.note].filter(Boolean).join(', '))
    })
  }
  // Rares with a mark over ×1 (not corrupted or mirrored), biggest mark
  // first. One that doesn't show here is never heavier further down.
  const pinned = pinnedKeys(w)
  ups.forEach((x, i) => {
    walkSplits([ss[0], ...ss.slice(3)], 0, [...x.yes, F('Corrupted'), F('Mirrored')], m[x.key], [WEIGHT_LABEL[x.key].toLowerCase()])
    // A pinned mark, after its last rules: whatever has it and wasn't shown
    // scores less everywhere below (marks go biggest first, the rest has
    // none), so it shows Small here instead of at every Hide below.
    if (pinned.includes(x.key) && ups[i + 1]?.key !== x.key) {
      for (const y of MARKS.filter(z => z.key === x.key)) {
        for (const p of ss[0].parts) emit([...y.yes, F('Corrupted'), F('Mirrored'), ...p.conds], 1, `${p.note ? `${p.note}, ` : ''}always: ${WEIGHT_LABEL[x.key].toLowerCase()}`)
      }
      bare.add(x.key)
    }
    // White with a mark lighter than the plain crafting base cut:
    // the rest's crafting rules (no mark counts there) would count it
    // heavier than it is, so what the mark's rules didn't show hides here.
    if (m[x.key] < m.wc && ups[i + 1]?.key !== x.key) {
      for (const y of MARKS.filter(z => z.key === x.key)) hide([...y.yes, F('Corrupted'), F('Mirrored'), c('Rarity', '', ['Normal'])], `${WEIGHT_LABEL[x.key].toLowerCase()}, white`)
    }
  })
  // The rest (no mark counts): rares and magic by their bases and drop
  // tiers, then white, whose plain crafting bases (not the exotic ones) take
  // their own cut.
  const magic = { conds: [c('Rarity', '', ['Magic'])], factor: m.wm, note: 'magic', tiers: MAGIC_TIERS }
  const white = { conds: [c('Rarity', '', ['Normal'])], factor: m.wn, note: 'white', tiers: MAGIC_TIERS, noTier: true }
  walkSplits([{ parts: [ss[0].parts[0], magic] }, ...ss.slice(1)], 0, [], 1, [])
  const craft = splits(bases, { ...m, ...Object.fromEntries((['r0', 'r1', 'r2', 'r3', 'rj'] as WeightKey[]).map(k => [k, m[k] * m.wc])) })
  walkSplits([{ parts: [white] }, ...craft.slice(1)], 0, [], 1, [])
  for (const scope of SCOPES(ids.length > 0)) hide(scope, 'the rest')
  return { blocks, perStep, chars }
}

// Conditions `add` on top of `pre`, or null when no item can meet both:
// base lists and rarities are intersected, numbers kept to the range both
// allow, a True/False the other contradicts drops the pair.
const NUMERIC = new Set(['LinkedSockets', 'ItemLevel', 'Quality', 'MemoryStrands', 'CorruptedMods', 'AreaLevel', 'HasSearingExarchImplicit', 'HasEaterOfWorldsImplicit'])
function range (cs: readonly FilterCondition[]): [number, number] {
  let lo = -Infinity
  let hi = Infinity
  for (const x of cs) {
    const v = Number(x.values[0])
    if (x.op === '>=') lo = Math.max(lo, v)
    else if (x.op === '>') lo = Math.max(lo, v + 1)
    else if (x.op === '<=') hi = Math.min(hi, v)
    else if (x.op === '<') hi = Math.min(hi, v - 1)
    else { lo = Math.max(lo, v); hi = Math.min(hi, v) }
  }
  return [lo, hi]
}
export function joinConds (pre: readonly FilterCondition[], add: readonly FilterCondition[]): FilterCondition[] | null {
  const out = pre.map(x => ({ ...x, values: [...x.values] }))
  for (const a of add) {
    const same = out.filter(x => x.key === a.key)
    if ((a.key === 'BaseType' && a.op === '==') || (a.key === 'Rarity' && a.op === '')) {
      const lists = same.filter(x => x.op === a.op)
      if (lists.length) {
        for (const x of lists) {
          x.values = x.values.filter(v => a.values.includes(v))
          if (!x.values.length) return null
        }
        continue
      }
    } else if (NUMERIC.has(a.key)) {
      const [lo, hi] = range([...same, a])
      if (lo > hi) return null
    } else if (a.values.length === 1 && (a.values[0] === 'True' || a.values[0] === 'False')) {
      if (same.some(x => x.values.length === 1 && x.values[0] !== a.values[0])) return null
      if (same.some(x => x.values[0] === a.values[0])) continue
    } else if (a.key === 'HasInfluence') {
      const none = (x: FilterCondition) => x.values.length === 1 && x.values[0] === 'None'
      if (same.some(x => none(x) !== none(a))) return null
    }
    out.push({ ...a, values: [...a.values] })
  }
  return out
}

function popcount (x: number): number {
  let n = 0
  while (x) { n += x & 1; x >>>= 1 }
  return n
}

// Writes the rules above everything else in the filter (applied before the
// build rules, presets and your own rules, which then go on top of them).
// The base table for this filter, from the app's item data.
export function filterBases (doc: FilterDoc, own: Record<string, Rank> = {}, extra: Record<string, number> = {}): BaseRow[] {
  // Before the item data loads nothing is known (and baseInfo would remember
  // that): every base counts as a plain one until then.
  if (!allGearBases().length) return []
  return withRanks(baseTable(baseRanks(), allGearBases(), n => ({ cls: baseInfo(n).cls, facts: baseFacts(n) })), own).map(b => withExtra(b, extra))
}

function withExtra (b: BaseRow, extra: Record<string, number>): BaseRow {
  const cls = (b.cls && extra[b.cls]) || 0
  const all = cls + (extra[b.name] ?? 0)
  return all || cls ? { ...b, extra: all, ...(cls ? { extraCls: cls } : {}) } : b
}

// Your own ranks over the filter's.
export function withRanks (rows: BaseRow[], own: Record<string, Rank>): BaseRow[] {
  return rows.map(b => own[b.name] && own[b.name] !== b.rank ? { ...b, rank: own[b.name], was: b.rank } : b)
}

export function applyWeights (doc: FilterDoc, w: WeightSettings, bases = filterBases(doc, w.ranks, w.extra), ids: IdGroup[] = []): Compiled | null {
  // Without the item data every base would count as plain (exotic white
  // bases hidden): leave it all to NeverSink until the data is in.
  if (!w.on || !bases.length) return null
  const compiled = compileWeights(w, bases, ids)
  const first = doc.chunks.findIndex(ch => ch.kind === 'block')
  const at = first < 0 ? doc.chunks.length : first
  doc.chunks.splice(at, 0, ...compiled.blocks)
  const line = doc.blocks[0]?.line ?? 1
  compiled.blocks.forEach(b => { b.line = line })
  doc.blocks.unshift(...compiled.blocks)
  doc.blocks.forEach((b, i) => { b.index = i })
  return compiled
}
