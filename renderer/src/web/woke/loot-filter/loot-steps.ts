// Which step a pile of an item gets: what the pile counts for, where each
// step starts in its section, what shows whatever its price, and the steps
// turned off.
import type { CStep, CurrencySettings, ItemEdit, SectionMode } from './currency-settings'
import { isPoe2Loot } from './loot-game'
import { SHARD_OF, uniqueTop } from './loot-item'
import type { CurrencyItem } from './loot-item'
import { HIGH_VAR_CAT } from './unique-classes'
import { POE2_LOOT } from './loot-numbers2'
import { isPage, kindOf, sectionMode } from './loot-sections'
import type { LootKind } from './loot-sections'
import { atLevel } from './loot-strictness'
import { NORMAL_MAP_CAT, SPECIAL_MAP_CATS, normalMapTier } from './map-classes'
import { tuning } from './tuning'

// What a pile of `stack` counts for, in chaos: its full value, price ×
// stack. Only an item whose full stack is worth less than Decent (`decent`,
// chaos) is discounted, to price × stack^0.75, so a big pile of cheap
// shards doesn't shout. (It used to be √stack for all, under which 10 Chaos
// counted 4.7c and looked like nothing.)
const CHEAP_POW = 0.75
function stackPow (it: Pick<CurrencyItem, 'chaos' | 'full'>, decent: number): number {
  return it.chaos * it.full < decent ? CHEAP_POW : 1
}
export function pileWorth (it: Pick<CurrencyItem, 'chaos' | 'full'>, stack: number, decent: number): number {
  return it.chaos * Math.max(1, stack) ** stackPow(it, decent)
}

// The least a card or a unique is worth to show, by level: the tuning's
// kindMin (tuning.ts; Woke tuned: Guy's 2c and 5c from Strict).
// Not the Foulborn, special-roll, replica and 6-link rows: their row price
// isn't what the item is worth.
const KIND_MIN_SKIP = new Set(['uniqfoul', 'uniqspec', 'uniqrep', 'uniqlinks'])
// PoE 2 takes its own prices (loot-numbers2.ts) where the tuning sets any.
const kindMinRow = (kind: LootKind): readonly number[] | undefined => {
  const row = (tuning().kindMin as Partial<Record<LootKind, readonly number[]>>)[kind]
  return isPoe2Loot() && row?.some(v => v > 0) ? (POE2_LOOT.kindMin as Partial<Record<LootKind, readonly number[]>>)[kind] : row
}
export const kindMin = (it: Pick<CurrencyItem, 'cat'>, c: Pick<CurrencySettings, 'level'>): number =>
  c.level != null && !KIND_MIN_SKIP.has(it.cat) ? atLevel(kindMinRow(kindOf(it.cat)) ?? [], c.level) ?? 0 : 0
// What shows whatever its price (Soft hides almost nothing, it's for
// learning the looks; currency and fragments are picked up until Strict,
// and only from Very strict does currency go, bar single shards): at Soft
// every currency item, fragment and card; through Strict every currency
// item and fragment but shards (Woke tuned's Strict: currency only from 0.2
// exalted each in PoE 2, currencyKeptMin).
const SOFT_KINDS = new Set<LootKind>(['currency', 'fragments', 'cards'])
const KEPT_KINDS = new Set<LootKind>(['currency', 'fragments'])
// PoE 2 keeps every currency item through Semi-strict only: from Strict its
// price decides (wisdom scrolls in maps on Strict).
const currencyKeptUntil = () => isPoe2Loot() ? Math.min(2, tuning().currencyKeptUntil) : tuning().currencyKeptUntil
// Like shards, these drop in heaps of tiny stacks: price decides (review find).
const KEPT_SKIP_CATS = new Set(['splinters', 'harvest', 'expedition'])
// League-mechanic currency: cheap each, but Breach, Legion, Simulacrum,
// Harvest and Expedition drop it in heaps (Splinter of Xoph, Timeless Karui
// Splinter, lifeforce, Exotic Coinage, PoE 2's Verisium), so every stack
// shows through the tuning's mechanicKeptUntil (Very strict), in both games;
// from Uber its price decides. Shards stay out: clutter.
const MECHANIC_CATS = new Set(['splinters', 'harvest', 'expedition', 'splinters2', 'exped2', 'verisium2'])
const isMechanic = (it: Pick<CurrencyItem, 'cat' | 'name'>): boolean =>
  !(it.name in SHARD_OF) && (MECHANIC_CATS.has(it.cat) || (/Splinter$|^Splinter of /.test(it.name) && KEPT_KINDS.has(kindOf(it.cat))))
// Woke tuned's Strict (tuning's currencyKeptMin): a currency item is kept
// there only from its price each; a guess keeps the old rule.
const currencyKeptMin = (level: number): number | undefined => {
  const own = tuning().currencyKeptMin[isPoe2Loot() ? 'poe2' : 'poe1']?.[level]
  return own != null && isPoe2Loot() ? POE2_LOOT.currencyKeptMin[level] ?? own : own
}
const softShows = (it: Pick<CurrencyItem, 'cat' | 'type' | 'name' | 'chaos' | 'est' | 'none'>, c: Pick<CurrencySettings, 'level' | 'keep'>): boolean => {
  if (c.level == null || it.type === 'gold' || c.keep === -1) return false
  const kind = kindOf(it.cat)
  if (c.level === 0 && tuning().softCards && SOFT_KINDS.has(kind)) return true
  if (kind === 'fragments' && tuning().fragmentsAlways) return true
  if (isMechanic(it)) return c.level <= tuning().mechanicKeptUntil
  if (!KEPT_KINDS.has(kind) || it.name in SHARD_OF || KEPT_SKIP_CATS.has(it.cat) || /Splinter$/.test(it.name)) return false
  const min = kind === 'currency' ? currencyKeptMin(c.level) : undefined
  if (min != null && !it.est && !it.none) return it.chaos >= min
  return c.level <= currencyKeptUntil()
}
// What league start mode shows whatever its price: the Currency and
// Fragments pages, never gold.
export const startShows = (it: Pick<CurrencyItem, 'cat' | 'type'>, c: Pick<CurrencySettings, 'start'>): boolean =>
  c.start != null && it.type !== 'gold' && KEPT_KINDS.has(kindOf(it.cat))
// What a guessed price counts as at least (unpriced = 1c).
export const EST_MIN = 1
const estMin = (): number => isPoe2Loot() ? POE2_LOOT.estMin : EST_MIN
// The slots an item takes: a unique or special base's size, else one.
export function slotsOf (it: Pick<CurrencyItem, 'size'>): number {
  const m = /^(\d)x(\d)$/.exec(it.size ?? '')
  return m ? Number(m[1]) * Number(m[2]) : 1
}
// How many one-slot prices a big item needs to show. PoE 1: one per slot.
// PoE 2: the square root of its slots (one per slot was too rough), so from
// Strict a 2x2 needs 2 ex and a 2x4 about 2.8 ex.
export function slotWeight (it: Pick<CurrencyItem, 'size'>): number {
  const n = slotsOf(it)
  return isPoe2Loot() ? Math.sqrt(n) : n
}

// The line for a category, after its Price bias: items counting at 125% is
// the same as every step's price at 1/1.25, on top of Strictness.
export const catMult = (c: Pick<CurrencySettings, 'bias'>, cat: string): number => 100 / (c.bias?.[cat] ?? 100)

// A section's own ruler, else its page's (a Currency bar under All loot);
// none: All loot's, with the section's bias.
const rulerOf = (c: Partial<Pick<CurrencySettings, 'rulers'>>, cat: string): number[] | undefined =>
  c.rulers?.[cat] ?? (cat ? c.rulers?.[kindOf(cat)] : undefined)
type Starts = Pick<CurrencySettings, 'line' | 'from' | 'bias'> & Partial<Pick<CurrencySettings, 'rulers'>>

// Where each step would start at its own price, not held at the line: a
// high Strictness line can rise past Normal's or Decent's price, and those
// steps are then squeezed out (stepStarts gives them no width). The rulers
// draw them in their own slot, greyed under the line.
export function stepStartsRaw (c: Starts, cat = ''): number[] {
  const own = rulerOf(c, cat)
  if (own) return [...own]
  const k = catMult(c, cat)
  return [c.line * k, ...c.from.map(f => f * k)]
}

// Where each step 1..5 starts, in chaos, with the category's strictness:
// Small at the line, the louder ones at their own price, never under it.
// A section with its own ruler starts its steps there, without its bias.
export function stepStarts (c: Starts, cat = ''): number[] {
  const raw = stepStartsRaw(c, cat)
  return raw.map(v => Math.max(raw[0], v))
}
// The step a price gets on a section's ruler (0: under the line).
export function stepAtPrice (cfg: Starts, cat: string, chaos: number): CStep {
  return stepStarts(cfg, cat).filter(x => chaos >= x).length as CStep
}

// The smallest pile (1 up to a full stack) that counts for `at`, or null.
export function minStack (it: Pick<CurrencyItem, 'chaos' | 'full'>, at: number, decent: number): number | null {
  const per = it.chaos
  if (per <= 0) return null
  const pow = stackPow(it, decent)
  // k ** pow ≥ at / per; rounding can land one short, so check.
  let k = Math.max(1, Math.ceil((at / per) ** (1 / pow) - 1e-9))
  if (pileWorth(it, k, decent) < at) k++
  return k <= it.full ? k : null
}

// The size cut: 2x2 counts 75% of its price, 2x3 60%, 2x4 50%; smaller
// items keep all of it.
export function sizeCut (size: string | undefined): number {
  const cells = slotsOf({ size })
  return cells >= 8 ? 0.5 : cells >= 6 ? 0.6 : cells >= 4 ? 0.75 : 1
}
// The cut an item gets now: only with the cut on, never in an Always
// section (chase and boss-only bases show whatever their size).
export function sizeCutNow (it: Pick<CurrencyItem, 'size' | 'cat'>, c: Pick<CurrencySettings, 'sizeOn' | 'catMode'>): number {
  if (!c.sizeOn || !it.size || sectionMode(c, it.cat) === 'always') return 1
  return sizeCut(it.size)
}

// A row's set step (jewels: no price) while its section is Always and you
// haven't given the row its own step, price or By price. The section on By
// price puts every such row on the price ladder.
export function fixedOf (it: Pick<CurrencyItem, 'fixed'>, e: ItemEdit | undefined, mode?: SectionMode): CStep | undefined {
  return mode !== 'auto' && e?.step == null && e?.price == null && !e?.priced && e?.supply == null ? it.fixed : undefined
}

// The mode an item goes by: By price estimate when you picked that for it
// (`priced`), over an Always show or Always hide section; else its section's.
export function itemMode (c: Pick<CurrencySettings, 'items' | 'catMode'>, it: Pick<CurrencyItem, 'name' | 'cat'>): SectionMode {
  return c.items[it.name]?.priced ? 'auto' : sectionMode(c, it.cat)
}

// Whether a normal map row shows: its own Always show / hide, else the slider.
// A tier row set by hand (Always show or Always hide).
export function normalMapOwn (name: string, c: Pick<CurrencySettings, 'items'>): boolean {
  const e = c.items[name]
  return e?.step != null || e?.supply === 1
}
// The tier normal maps show from, after their Show it: Always show is every
// tier, Always hide none (17), From tier the slider.
export function normalMapFrom (c: Pick<CurrencySettings, 'mapFrom' | 'mapNormal'>): number {
  return c.mapNormal === 'always' ? 1 : c.mapNormal === 'off' ? 17 : c.mapFrom
}
export function normalMapOn (name: string, c: Pick<CurrencySettings, 'items' | 'mapFrom' | 'mapNormal'>): boolean {
  const e = c.items[name]
  if (e?.step === 0) return false
  if ((e?.step ?? 0) > 0 || e?.supply === 1) return true
  const from = normalMapFrom(c)
  return from <= 16 && (normalMapTier(name) ?? 0) >= from
}

type Stacks = Array<number | null>
// One step at any stack; 0: none.
const onlyStep = (step: number): Stacks => [1, 2, 3, 4, 5].map(s => s === step ? 1 : null)
// Steps up to `upTo` start no lower than `floor` (null: they never do).
function holdOver (out: Stacks, floor: number | null, upTo = out.length) {
  for (let i = 0; i < upTo; i++) out[i] = floor == null || out[i] == null ? null : Math.max(out[i]!, floor)
}
function lower (out: Stacks, i: number, at: number) {
  out[i] = out[i] == null ? at : Math.min(out[i]!, at)
}

// For each step 1..5, the smallest pile that reaches it (null: never). A step
// set by hand gives every pile that step; a supply lowers Small. From Uber no
// currency shows Small: its line is at Normal's price or over it, and a pile
// of guesses doesn't come back as Small either. Lowering Small's price under
// Normal's on the ruler brings both back.
const SMALL_GONE_FROM = 5
const smallGone = (it: Pick<CurrencyItem, 'cat'>, c: CurrencySettings): boolean => {
  if (c.level == null || c.level < SMALL_GONE_FROM || kindOf(it.cat) !== 'currency') return false
  const [small, normal] = stepStarts(c, it.cat)
  return small >= normal
}
// A base's average is worth Tink, but the cheapest unique it can be isn't, or
// one of them has no price: it stops at Big. A step or price of your own decides itself.
function unsure (it: CurrencyItem, c: CurrencySettings): boolean {
  const e = c.items[it.name]
  if (e?.step != null || e?.price != null) return false
  const tink = stepStarts(c, it.cat)[4]
  const all = (it.uniques ?? []).filter(u => u.counted && !u.noDrop && !u.out)
  return it.chaos >= tink && (it.unpriced != null || (all.length > 1 && Math.min(...all.map(u => u.chaos)) * (e?.mult ?? 1) < tink))
}
// The section whose look it wears: such a base is one to identify, like High
// variance. Chase uniques keep their own.
export const lookCat = (it: CurrencyItem, c: CurrencySettings): string => it.cat !== 'uniqchase' && unsure(it, c) ? HIGH_VAR_CAT : it.cat
export function stacksFor (it: CurrencyItem, c: CurrencySettings): Stacks {
  const e = c.items[it.name]
  // A normal map follows the Maps slider, or its own Always show / hide.
  if (it.cat === NORMAL_MAP_CAT && !(c.mapNormal === 'auto' && !normalMapOwn(it.name, c))) {
    return onlyStep(normalMapOn(it.name, c) ? (e?.step ?? 0) > 0 ? e!.step! : 2 : 0)
  }
  if (e?.step != null) return onlyStep(e.step)
  // Its category set by hand: Off hides it unless the item itself is
  // Always; Always shows every pile at least Small.
  const mode = itemMode(c, it)
  if (mode === 'off' && e?.supply !== 1 && !e?.min) return onlyStep(0)
  if (offByDefault(it, c, e, mode)) return onlyStep(0)
  const fx = fixedOf(it, e, mode)
  // A set-step row that hides from a strictness level (rare jewels from Uber),
  // unless you set it (a step, price, supply or Collecting).
  if (fx != null && it.offFrom != null && c.level != null && c.level >= it.offFrom && e?.supply == null && !e?.min) return onlyStep(0)
  if (fx != null && !(fx === 0 && mode === 'always')) return onlyStep(fx)
  const cut = sizeCutNow(it, c)
  const worth = cut < 1 ? { ...it, chaos: it.chaos * cut } : it
  const starts = stepStarts(c, it.cat)
  const pileFor = (chaos: number, at: number) => minStack({ chaos, full: it.full }, at, c.from[1])
  const out: Stacks = it.type === 'gold' ? [...c.gold] : starts.map(at => pileFor(worth.chaos, at))
  // Per slot: under the min price a slot, no step shows (a 2x3 needs 6 times
  // Small's price), whatever its price says. A guess (no price yet, or a thin one)
  // counts as at least 1c (a 0.3c guess showed Small at Uber plus, its price deep
  // in the hidden zone): it shows while 1c clears Strictness's line, and hides
  // past it. (Maps have their own rule for a guess: from the map floor, Small in
  // its tint.)
  if (c.slotV === 1 && it.est && it.type !== 'gold' && it.type !== 'maps' && !smallGone(it, c) && worth.chaos < estMin() && c.estLine != null && worth.chaos >= c.estLine) {
    const at = pileFor(estMin(), starts[0])
    if (at != null) lower(out, 0, at)
  }
  if (it.type !== 'gold' && !it.est) {
    // A guessed price never hides an item for its size, and a unique base is
    // judged by the priciest unique that drops on it (its average is often a
    // cheap one's): the floor only hides what can't be worth its slots.
    const top = uniqueTop(worth)
    if (c.slotV === 1 && slotsOf(it) > 1) holdOver(out, pileFor(top, starts[0] * slotWeight(it)))
    // From Strict, cards and uniques need a price of their own as well
    // (kindMin): a unique base by its priciest unique, as above.
    // A unique's louder steps come from rules its row price doesn't show
    // (a base's priciest drop, a chase floor): only its Small pile is cut.
    const kmin = kindMin(it, c)
    if (kmin > 0) holdOver(out, pileFor(top, kmin), kindOf(it.cat) === 'uniques' ? 1 : out.length)
  }
  // An item with no price at all counts as 1c: it shows at least Small
  // while 1c clears the line, and hides past it. League start mode: every
  // currency and fragment shows, at least Small.
  const supply = e?.supply ?? (mode === 'always' || noPriceShows(it) || startShows(it, c) || softShows(it, c) || (it.free && (c.slotV !== 1 || estMin() >= starts[0])) ? 1 : null)
  if (supply != null) lower(out, 0, Math.min(supply, it.full))
  // Tink is for what is sure to be worth it.
  if (out[4] != null && unsure(it, c)) {
    lower(out, 3, out[4])
    out[4] = null
  }
  // A louder step never starts below a quieter one.
  for (let i = out.length - 2; i >= 0; i--) if (out[i + 1] != null && (out[i] == null || out[i]! > out[i + 1]!)) out[i] = out[i + 1]
  // A step turned off keeps where it starts: piles that would get it hide
  // (stepOfPile with offSteps), not fall to the quieter step. Collecting (a
  // floor step): every pile gets at least it, whatever hides the rest.
  if (e?.min) out[e.min - 1] = 1
  // A floor of its own ("Any unique, 6-link" at Big) until you set a price.
  else if (it.floor && e?.price == null && (it.floorTo == null || c.level == null || c.level <= it.floorTo)) out[it.floor - 1] = 1
  return out
}

// A row Off by default (white top flasks) from Regular up, until you set a
// price, By price, supply or Collecting, or its section is Always. A step of
// your own is checked before this.
function offByDefault (it: Pick<CurrencyItem, 'off'>, c: Pick<CurrencySettings, 'level' | 'soft'>, e: ItemEdit | undefined, mode: SectionMode): boolean {
  const soft = c.level != null ? c.level === 0 : Boolean(c.soft)
  return Boolean(it.off) && !soft && mode !== 'always' && e?.step == null && e?.price == null && !e?.priced && e?.supply == null && !e?.min
}

// Hidden by hand, so never Faint either: the item's own Off, or its
// category's Off without the item's own Always.
export function forcedHidden (it: Pick<CurrencyItem, 'name' | 'cat' | 'fixed' | 'off'>, c: Pick<CurrencySettings, 'items' | 'catMode' | 'level' | 'soft'>): boolean {
  const e = c.items[it.name]
  const mode = itemMode(c, it)
  return e?.step === 0 || offByDefault(it, c, e, mode) || (mode === 'off' && e?.supply !== 1 && e?.step == null && !e?.min) || (fixedOf(it, e, mode) === 0 && mode !== 'always')
}

// PoE 2: an item with no price now or last league (`none`) is always shown,
// at least Small, whatever steps are off, until you set a step or price ("we
// should show if we do not know price"; Calamity fragments hid). PoE 1 keeps
// its 1c rule until Guy decides.
const noPriceShows = (it: { none?: true }): boolean => Boolean(it.none) && isPoe2Loot()

// Steps turned off (they hide, they don't fall to the quieter step) for
// this item: never its own step or its Collecting floor.
export function offSteps (it: Pick<CurrencyItem, 'name' | 'cat'> & Partial<Pick<CurrencyItem, 'fixed' | 'est' | 'own' | 'floor' | 'type' | 'none'>>, c: Pick<CurrencySettings, 'items' | 'offBy'> & Partial<Pick<CurrencySettings, 'catMode' | 'start'>>): number[] {
  const e = c.items[it.name]
  if (e?.step != null || fixedOf(it, e, sectionMode({ catMode: c.catMode ?? {} }, it.cat))) return []
  // League start mode shows them on any step.
  if (it.type != null && startShows({ cat: it.cat, type: it.type }, c)) return []
  // A guessed special map never hides on a step turned off (Originator T16
  // at a 4c guess hid with Normal off, real price 30c).
  if (it.est && !it.own && SPECIAL_MAP_CATS.has(it.cat)) return []
  // A section set Always (Chase uniques, Boss drops by default) shows
  // whatever steps are turned off (chase bases hid with Small and Normal
  // off).
  if (!e?.priced && sectionMode({ catMode: c.catMode ?? {} }, it.cat) === 'always') return []
  // No price now or last league: shown whatever steps are off, as above.
  if (noPriceShows(it) && e?.price == null && !e?.priced) return []
  // A row's own floor (6-links at Big) stays on, like Collecting: turning
  // Big off on the Uniques page mustn't hide every 6-linked unique.
  const floor = it.floor && e?.price == null ? it.floor : undefined
  return stepsOffIn(c, it.cat).filter(s => s >= 1 && s <= 4 && s !== e?.min && s !== floor)
}
// The steps off in a section: its own when it sets them, else its page's,
// else every page's.
export const stepsOffIn = (c: Pick<CurrencySettings, 'offBy'>, cat: string): number[] => c.offBy?.[cat] ?? c.offBy?.[kindOf(cat)] ?? c.offBy?.all ?? []

// Step s turned off (or on) at key ('all', a page or a section), and in
// every page and section under it that sets its own steps (Normal off on
// All loot left single tattoos on Normal through the Tattoos section's own
// list). A list left the same as the one above it is dropped, so it follows
// again.
export function stepDown (offBy: Readonly<Record<string, readonly number[]>>, key: string, s: number, off: boolean): Record<string, number[]> {
  const next: Record<string, number[]> = Object.fromEntries(Object.entries(offBy).map(([k, v]) => [k, [...v]]))
  if (!next[key]) next[key] = [...(key === 'all' ? [] : isPage(key) ? next.all ?? [] : next[kindOf(key)] ?? next.all ?? [])]
  const under = (k: string) => k === key || key === 'all' || (isPage(key) && k !== 'all' && !isPage(k) && kindOf(k) === key)
  for (const k of Object.keys(next)) {
    if (!under(k)) continue
    const list = next[k].filter(x => x !== s)
    if (off) list.push(s)
    next[k] = list.sort((a, b) => a - b)
  }
  const above = (k: string): number[] => (isPage(k) ? undefined : next[kindOf(k)]) ?? next.all ?? []
  return Object.fromEntries(Object.entries(next).filter(([k, v]) => k === 'all' || !under(k) || v.join() !== above(k).join()))
}

// The step a pile of `stack` gets: Hidden when it lands on a step turned off.
export function stepOfPile (stacks: ReadonlyArray<number | null>, stack: number, off: readonly number[] = []): CStep {
  for (let s = stacks.length - 1; s >= 0; s--) if (stacks[s] != null && stack >= stacks[s]!) return off.includes(s + 1) ? 0 : (s + 1) as CStep
  return 0
}

// The piles of one item that reach each step, loudest first: [step, stack,
// hidden]. A step that starts where the next louder one does never applies;
// a step turned off keeps its place in the order but hides.
export function pileSteps (stacks: ReadonlyArray<number | null>, off: readonly number[] = []): Array<[CStep, number, boolean]> {
  const out: Array<[CStep, number, boolean]> = []
  for (let s = 5; s >= 1; s--) {
    const k = stacks[s - 1]
    if (k == null) continue
    const louder = s < 5 ? stacks[s] : null
    if (louder != null && louder <= k) continue
    out.push([s as CStep, k, off.includes(s)])
  }
  return out
}
