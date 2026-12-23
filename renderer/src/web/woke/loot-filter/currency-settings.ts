// Currency weights' settings (beta): the line, where each louder step starts,
// per-section price bias and per-item edits. Kept apart from the compiler
// (currency-weights.ts) so the saved config doesn't pull it in at startup.
import type { TuningId } from './tuning'
import { isPatch } from './edits'
import { isPoe2Loot } from './loot-game'
import { POE2_LOOT } from './loot-numbers2'
import type { StylePatch } from './edits'

export const CURRENCY_TYPE = 'woke->currency'

// PoE 2's exceptional unique kinds (currency-weights.ts EXCEPTIONAL_KINDS has
// their rules and built-in multipliers), and how far a multiplier goes.
export const EXCEPTIONAL_IDS = ['twice', 'socket', 'q28', 'socketc', 'q25', 'q23', 'q21'] as const
export type ExceptionalId = typeof EXCEPTIONAL_IDS[number]
export const EXCEPTIONAL_MIN = 1
export const EXCEPTIONAL_MAX = 500
function exceptionalOf (raw: unknown): { exceptional?: Partial<Record<ExceptionalId, number>> } {
  if (!raw || typeof raw !== 'object') return {}
  const out: Partial<Record<ExceptionalId, number>> = {}
  for (const id of EXCEPTIONAL_IDS) {
    const n = Number((raw as Record<string, unknown>)[id])
    if (Number.isFinite(n) && n >= EXCEPTIONAL_MIN && n <= EXCEPTIONAL_MAX) out[id] = Math.round(n * 100) / 100
  }
  return Object.keys(out).length ? { exceptional: out } : {}
}

// The line: a pile worth less than this (in chaos, after the stack bias) hides.
// Per slot the line is Semi-strict's Small, so a line you lowered at Uber
// plus can sit under 0.1c (Guy's F1, 2026-11-29).
export const LINE_MIN = 0.01
export const LINE_MAX = 10
// A Price bias, in % of the price (Guy 2026-11-28: 0.2 to 3x, 5% steps or 1%):
// a section's (every item in it) or an item's own.
export const BIAS_MIN = 20
export const BIAS_MAX = 300
// The strictness multiplier on every step's price (Guy 2026-11-27): it
// follows NeverSink's strictness, ×1.25 a level, until set by hand in 0.05s.
export const MULT_MIN = 0.25
export const MULT_MAX = 4

// The steps, quiet to loud (Guy's pick S2, 2026-11-27). 0 is hidden.
export type CStep = 0 | 1 | 2 | 3 | 4 | 5
export const CSTEP_NAMES = ['Hidden', 'Small', 'Normal', 'Decent', 'Big', 'Tink'] as const

// One item, set by hand. Any field left out: the price decides.
export interface ItemEdit {
  // Every pile of it gets this step.
  step?: CStep
  // Chaos each, instead of poe.ninja's.
  price?: number
  // Always shown (at least Small) from this stack: crafting supplies.
  supply?: number
  // Its Price bias as a factor on its price (0.2 to 3 from the slider).
  mult?: number
  // Its own look, on top of its step's.
  look?: StylePatch
  // Shows at least this step at any stack: a card you collect (Guy's star,
  // 2026-11-27: Collecting shows at least Normal).
  min?: CStep
  // By price, on a row that has a fixed step (a jewel row with no price).
  priced?: true
  // No rule at all (a special case turned off or under the Gear line):
  // whatever comes after decides. Set at compose time, never saved.
  gone?: true
}

export interface CurrencySettings {
  on: boolean
  // Chaos a pile must count for to show (Small).
  line: number
  // Normal, Decent, Big and Tink start at these many chaos, whatever the line.
  from: [number, number, number, number]
  // Section id → its Price bias: every item in it counts at this % of its
  // price (100 is left out). Saved before 2026-11-28 as notches (`nudge`).
  bias: Record<string, number>
  items: Record<string, ItemEdit>
  // A step's look changed by hand ('1'..'5'), on top of the built-in one.
  steps: Record<string, StylePatch>
  // A category's look changed by hand (text colour, map icon), on Small to Big.
  cats: Record<string, StylePatch>
  // Steps turned off (1..4): piles that would get one hide instead (Guy
  // 2026-11-27: "turn an entire section off like small off"). 'all' is
  // every Loot page; a class page ('currency', 'uniques'...) or a section
  // that sets its own wins over it (Guy 2026-11-28: all, then page, then section).
  offBy: Record<string, number[]>
  // A section's own ruler (Guy's pick A, 2026-11-28): where Small, Normal,
  // Decent, Big and Tink start in it, before Strictness. It leaves the main
  // ruler and the section's Price bias; Strictness still moves it.
  rulers: Record<string, number[]>
  // Every step's price × this; null follows the filter's strictness.
  mult: number | null
  // A whole category set by hand (Guy 2026-11-27, Loot tab: Off / Weighted /
  // Always on every section). Off hides it; Always shows every pile at least
  // Small. An item's own Off or Always wins over its category's.
  catMode: Record<string, SectionMode>
  // The Faint step (Guy's T1 and X1): piles under the line show small and
  // see-through in the category colour instead of hiding, while the
  // Strictness multiplier is under `until`.
  faint: FaintSettings
  // Maps: normal maps under this tier hide (Guy's M1 slider); 1 shows all.
  mapFrom: number
  // Normal maps' Show it (Guy 2026-11-30): unset is From tier (the slider);
  // By price estimate judges each tier row by its price; Always show / hide.
  mapNormal?: 'auto' | 'always' | 'off'
  // Gold: the pile size where Small, Normal, Decent, Big and Tink start
  // (Guy 2026-11-28: its own sections to slide).
  gold: number[]
  // The Chase uniques look, a CHASE_LOOKS id (unique-classes.ts); unset is
  // the default one (Guy 2026-11-28: a picker on the section's header).
  chaseLook?: string
  // Special maps' style, a MAP_STYLES id (currency-weights.ts); unset is the
  // tinted card (Guy 2026-11-28: a style picker in the maps category).
  mapLook?: 'tint' | 'dark' | 'edge'
  // The palette, a PALETTES id (currency-weights.ts); unset is Classic
  // (Guy 2026-11-29), 'vivid' the look before, each section its own colours.
  palette?: 'classic' | 'vivid'
  // Gold piles' sound (Guy 2026-11-30: a switch in the Gold section for all
  // of gold): false turns it off on every step; unset is on.
  goldSound?: false
  // Small gold piles shown at Strictness levels that squeeze Small out (Very
  // strict up): true when you turned gold's Small on there; unset follows
  // Strictness (Guy 2026-12-19: "why i cant press on small on gold").
  goldSmall?: true
  // Uniques left out of their base's average drop (Guy 2026-11-28: a special
  // drop like Precursor's Emblem); toggleNotAvg flips one.
  notAvg?: string[]
  // Boss uniques counted in their base's average anyway (Guy 2026-11-30:
  // farming that boss); toggleBossIn flips one. None by default.
  bossIn?: string[]
  // Size cut on big uniques (Guy's picks S2, Z1, W2, E1, 2026-11-28): 'on',
  // 'off', or unset for Auto (on from Strict, ×1.25, up).
  sizeCut?: 'on' | 'off'
  // PoE 2's exceptional uniques: a kind's multiplier set by hand (Guy
  // 2026-12-16), by EXCEPTIONAL_IDS; left out, the built-in one.
  exceptional?: Partial<Record<ExceptionalId, number>>
  // Worked out by scaled() from sizeCut and the strictness; never saved.
  sizeOn?: boolean
  // Per slot, worked out by scaled(); never saved: the line before
  // Strictness, which a guessed price is held to (a guess never hides for
  // being stricter than Semi-strict).
  estLine?: number
  // Worked out by scaled(); never saved: the strictness level in force.
  level?: number
  // Worked out by scaled() for older settings (no per-slot line, so no
  // `level`); never saved: the filter is at Soft.
  soft?: boolean
  // Tests only, never saved: -1 turns off what shows whatever its price
  // (every currency item and fragment through Strict, every card at Soft),
  // so price rules can be checked alone.
  keep?: number
  // League start mode in force (league-start.ts); never saved: the
  // strictest level allowed, and every currency and fragment shows.
  start?: number
  // The league you turned league start mode off in.
  startOff?: string
  // 1: Strictness sets a min price per inventory slot and the step prices
  // stay where you put them (Guy's pick F1, 2026-11-29). 0: saved before,
  // when every step price moved ×1.25 a level; the store moves it once
  // (slotFollows) so nothing you see changes.
  slotV: number
  // 2: PoE 2's prices are in chaos, like PoE 1 (Guy 2026-12-19). Unset or 1:
  // saved in exalts or in two-hundredths of a divine before; the store resets
  // your own PoE 2 steps, line, rulers and prices to the defaults once
  // (loot-numbers2.ts). PoE 1 leaves it unset (chaos, as before).
  divV?: 1 | 2
  // The tuning (tuning.ts): Standard (the default, unset) or Woke tuned.
  tuning?: TuningId
  // Review price moves (step-hold.ts): a price that would move an item to
  // other steps waits on the Prices tab for Apply or Keep; 'drops': only
  // drops wait, rises move by themselves. Off: prices move items by
  // themselves (sticky steps).
  review?: true | 'drops'
}

export type SectionMode = 'off' | 'auto' | 'always'
export interface FaintSettings { on: boolean, until: number }
// Faint shows below Strict (×1.25) unless set otherwise. Off by default:
// the rules are maps-only, and T1 said off in maps until you turn it on.
export const FAINT_UNTIL = 1.25

// Count a boss unique in its base's average drop, or stop.
export function toggleBossIn (c: Pick<CurrencySettings, 'bossIn'>, name: string): string[] {
  return toggleNotAvg({ notAvg: c.bossIn }, name)
}

// Leave a unique out of its base's average drop, or count it again.
export function toggleNotAvg (c: Pick<CurrencySettings, 'notAvg'>, name: string): string[] {
  const now = new Set(c.notAvg ?? [])
  if (now.has(name)) now.delete(name)
  else now.add(name)
  return [...now].sort()
}

// PoE 2's built-in steps and currency's own: loot-numbers2.ts.
export function defaultCurrency (): CurrencySettings {
  const p2 = isPoe2Loot()
  return { on: false, line: p2 ? POE2_LOOT.line : 0.2, from: p2 ? [...POE2_LOOT.from] : [1, 3, 10, 60], bias: {}, items: {}, steps: {}, cats: {}, offBy: { all: [] }, rulers: p2 ? { currency: [...POE2_LOOT.currency] } : {}, mult: null, catMode: {}, faint: { on: false, until: FAINT_UNTIL }, mapFrom: 1, gold: [1, 500, 3000, 10000, 50000], slotV: 1 }
}

const NAME = /^[^"\n]{1,80}$/
// A page or section id; PoE 2's sections end in a 2 ("orbs2").
export const SECTION_ID = /^[a-z]{1,20}2?$/
const num = (v: unknown, lo: number, hi: number): number | null => typeof v === 'number' && Number.isFinite(v) && v >= lo && v <= hi ? v : null
const int = (v: unknown, lo: number, hi: number): number | null => Number.isInteger(v) ? num(v, lo, hi) : null

function patches (v: unknown, key: RegExp): Record<string, StylePatch> {
  const out: Record<string, StylePatch> = {}
  if (v && typeof v === 'object') {
    for (const [k, p] of Object.entries(v)) if (key.test(k) && isPatch(p) && Object.keys(p as object).length) out[k] = p as StylePatch
  }
  return out
}

export function normalizeItemEdit (e: unknown): ItemEdit | null {
  if (!e || typeof e !== 'object') return null
  const x = e as Record<string, unknown>
  const out: ItemEdit = {}
  const step = int(x.step, 0, 5)
  if (step != null) out.step = step as CStep
  const price = num(x.price, 0.0001, 1e7)
  if (price != null) out.price = price
  const supply = int(x.supply, 1, 100_000)
  if (supply != null) out.supply = supply
  const mult = num(x.mult, BIAS_MIN / 100, MULT_MAX)
  if (mult) out.mult = mult
  if (x.look && isPatch(x.look)) out.look = x.look as StylePatch
  const min = int(x.min, 1, 5)
  if (min) out.min = min as CStep
  // Always show wins over it (a save could hold both).
  if (x.priced === true && supply !== 1) out.priced = true
  return Object.keys(out).length ? out : null
}

// The old one list was for every page: it becomes 'all'. Saved before 'all'
// existed, it sat on the Currency page: it goes back to every page.
function offOf (c: Partial<CurrencySettings> & { off?: unknown } | undefined): Record<string, number[]> {
  const src: Record<string, unknown> = c?.offBy && typeof c.offBy === 'object' ? { ...c.offBy } : { all: c?.off }
  if (!('all' in src)) { src.all = src.currency; delete src.currency }
  const out: Record<string, number[]> = { all: [] }
  for (const [k, v] of Object.entries(src)) if (SECTION_ID.test(k) && Array.isArray(v)) out[k] = [1, 2, 3, 4].filter(n => v.includes(n))
  return out
}

function rulersOf (v: unknown): Record<string, number[]> {
  const out: Record<string, number[]> = {}
  if (v && typeof v === 'object') {
    for (const [k, r] of Object.entries(v)) {
      if (SECTION_ID.test(k) && Array.isArray(r) && r.length === 5 && r.every((x, i) => num(x, 0.01, 1e6) != null && (!i || x >= r[i - 1]))) out[k] = [...r]
    }
  }
  return out
}

export function normalizeCurrency (c: Partial<CurrencySettings> | undefined): CurrencySettings {
  const d = defaultCurrency()
  const from = [...d.from] as CurrencySettings['from']
  if (Array.isArray(c?.from) && c.from.length === 4) {
    c.from.forEach((v, i) => { const n = num(v, 0.01, 1e6); if (n != null) from[i] = n })
  }
  // Each step starts at or above the one below it.
  for (let i = 1; i < 4; i++) from[i] = Math.max(from[i], from[i - 1])
  // Old notches: one up made every step cost ×1.25, so its items counted at 80%.
  const old = (c as { nudge?: unknown } | undefined)?.nudge
  const src = c?.bias && typeof c.bias === 'object' ? c.bias : old && typeof old === 'object' ? Object.fromEntries(Object.entries(old).map(([k, n]) => [k, int(n, -4, 4) != null ? Math.round(100 * 1.25 ** -n) : 0])) : {}
  const bias: Record<string, number> = {}
  for (const [k, v] of Object.entries(src)) if (SECTION_ID.test(k) && v !== 100 && int(v, BIAS_MIN, BIAS_MAX) != null) bias[k] = v as number
  const items: Record<string, ItemEdit> = {}
  if (c?.items && typeof c.items === 'object') {
    for (const [n, e] of Object.entries(c.items)) {
      const ok = NAME.test(n) ? normalizeItemEdit(e) : null
      if (ok) items[n] = ok
    }
  }
  return {
    on: typeof c?.on === 'boolean' ? c.on : false,
    line: num(c?.line, LINE_MIN, LINE_MAX) ?? d.line,
    from,
    bias,
    items,
    steps: patches(c?.steps, /^[1-5]$/),
    cats: patches(c?.cats, SECTION_ID),
    mult: num(c?.mult, MULT_MIN, MULT_MAX) ?? null,
    offBy: offOf(c),
    rulers: rulersOf(c?.rulers),
    // Kept light (this runs at startup): what reads them takes only 'off',
    // 'always', true and a number (currency-weights.ts).
    catMode: { ...c?.catMode },
    faint: { on: c?.faint?.on === true, until: Number(c?.faint?.until) || FAINT_UNTIL },
    mapFrom: int(c?.mapFrom, 1, 17) ?? 1,
    ...(c?.mapNormal === 'auto' || c?.mapNormal === 'always' || c?.mapNormal === 'off' ? { mapNormal: c.mapNormal } : {}),
    ...(Array.isArray(c?.notAvg) && c.notAvg.length ? { notAvg: [...new Set(c.notAvg.filter(n => typeof n === 'string' && NAME.test(n)))].sort() } : {}),
    ...(Array.isArray(c?.bossIn) && c.bossIn.length ? { bossIn: [...new Set(c.bossIn.filter(n => typeof n === 'string' && NAME.test(n)))].sort() } : {}),
    ...(c?.sizeCut === 'on' || c?.sizeCut === 'off' ? { sizeCut: c.sizeCut } : {}),
    ...exceptionalOf(c?.exceptional),
    ...(typeof c?.chaseLook === 'string' && /^[A-Z][0-9]$/.test(c.chaseLook) ? { chaseLook: c.chaseLook } : {}),
    ...(c?.mapLook === 'dark' || c?.mapLook === 'edge' ? { mapLook: c.mapLook } : {}),
    ...(c?.palette === 'vivid' ? { palette: 'vivid' as const } : {}),
    ...(c?.goldSound === false ? { goldSound: false as const } : {}),
    ...(c?.goldSmall === true ? { goldSmall: true as const } : {}),
    ...(typeof c?.startOff === 'string' && c.startOff.length <= 100 ? { startOff: c.startOff } : {}),
    ...(c?.tuning === 'woke' ? { tuning: 'woke' as const } : {}),
    ...(c?.review === true || c?.review === 'drops' ? { review: c.review } : {}),
    // Saved before per slot: only a line, steps or rulers of your own need
    // moving (at the filter's level, by the store); the defaults just follow.
    ...(c?.divV === 1 || c?.divV === 2 ? { divV: c.divV } : {}),
    slotV: c == null || c.slotV === 1 || ((num(c.line, LINE_MIN, LINE_MAX) ?? d.line) === d.line && from.every((f, i) => f === d.from[i]) && !Object.keys(rulersOf(c.rulers)).length) ? 1 : 0,
    gold: Array.isArray(c?.gold) && c.gold.length === 5 && c.gold.every((g, i) => int(g, 1, 1e7) != null && (!i || g >= c.gold![i - 1])) ? [...c.gold] : d.gold
  }
}
