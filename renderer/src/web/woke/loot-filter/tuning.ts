// The filter's tuning (Guy 2026-12-02, picks on "Default filter and Woke
// tuned"): the numbers each Strictness level uses, in two sets on the same
// rules. "Standard" (the default) is as close to NeverSink's newest
// filter as we can get, square by square on the strictness test's chart;
// "Woke tuned" is Guy's own tuning. One switch beside Strictness picks it
// (presets.currency.tuning).
//
// The compose and the Loot/Gear tabs read the active set through tuning();
// setTuning() picks it before they run (compose.ts, the store).

import { shallowRef } from 'vue'
import type { LootGame } from './loot-game'

export type TuningId = 'std' | 'woke'
export const TUNING_IDS: readonly TuningId[] = ['std', 'woke']
export const TUNING_NAMES: Record<TuningId, string> = { std: 'Standard', woke: 'Woke tuned' }
export const DEFAULT_TUNING: TuningId = 'std'

// Levels are 0 Soft .. 6 Uber plus; -1 never, 7 always.
export interface Tuning {
  // The min price a slot of the inventory has to be worth to show, by level.
  slotFloor: readonly [number, number, number, number, number, number, number]
  // Rare gear: points where Small, Normal, Big and Beam start, by level
  // (null: Small hidden).
  gearLadder: ReadonlyArray<readonly [number | null, number, number, number]>
  // The least a card or a unique is worth to show, by level (0: no minimum).
  kindMin: { cards: readonly number[], uniques: readonly number[] }
  // Fragments show at every level, whatever their price.
  fragmentsAlways: boolean
  // Through this level every currency item and fragment shows (bar shards,
  // splinters, lifeforce, Expedition currency); at Soft every card too.
  currencyKeptUntil: number
  // Through this level every stack of league-mechanic currency shows:
  // splinters, lifeforce, Expedition currency, PoE 2's Verisium (Guy
  // 2026-12-16: cheap each, but they drop in heaps in their mechanic).
  mechanicKeptUntil: number
  // Through this level unidentified rares of drop tier 3+ and magic items
  // of drop tier 4+ show at least Small (Guy 2026-12-16).
  tierKeptUntil: number
  // By game, then level: at these levels a Currency page item (not
  // fragments) is kept only when one is worth this much, in the Loot tab's
  // unit (exalts in PoE 2, chaos in PoE 1); cheaper ones go by price. It
  // decides currency at its levels over currencyKeptUntil. A guessed or
  // missing price keeps the rule without it. Empty in Standard (NeverSink's).
  currencyKeptMin: Readonly<Partial<Record<LootGame, Readonly<Partial<Record<number, number>>>>>>
  softCards: boolean
  // Soft shows white and magic gear, the skeleton's hides and levelling's
  // hides (off in both: Guy picked NeverSink's Soft, 2026-12-02).
  softShowsAll: boolean
  // Levelling gear: the strictest level each step (1 Small .. 5 Tink) shows at.
  lvStepUntil: Readonly<Record<number, number>>
  // Levelling rares of your own build (your weapons and armour, boots and
  // jewellery, big or old bases too) show through at least this level,
  // whatever their step (-1: their step decides). Other builds' rares and
  // armour in other defences keep their step.
  lvMyRaresUntil: number
  // Pins by level: 5-links, 6-socket items, every rare.
  link5Until: number
  socket6Until: number
  rareUntil: number
  // Own skeleton: plain flasks in maps hide from; rare jewels hide from;
  // the newest flask sizes show through.
  flasksOffFrom: number
  rareJewelsOffFrom: number
  newestFlasksUntil: number
  // Small gold piles hide from.
  goldSmallOffFrom: number
}

const WOKE: Tuning = {
  slotFloor: [0.05, 0.1, 0.2, 0.42, 0.9, 1.9, 4],
  // Very strict's line 31, between Strict and Uber (Guy 2026-12-17: 44 was too big a step).
  // Guy's picks 2026-12-02: Standard's Small line (B), every rare through Semi-strict (C),
  // 6-sockets through Strict (B), Soft not showing all (B), newest flasks through Regular.
  gearLadder: [[18, 38, 54, 80], [18, 44, 58, 80], [18, 47, 60, 80], [18, 50, 62, 80], [31, 55, 64, 80], [44, 60, 68, 80], [null, 65, 72, 80]],
  kindMin: { cards: [0, 0, 0, 2, 2, 2, 2], uniques: [0, 0, 0, 5, 5, 5, 5] },
  fragmentsAlways: false,
  currencyKeptUntil: 3,
  mechanicKeptUntil: 4,
  tierKeptUntil: 4,
  // Guy 2026-12-15: on Strict keep currency, but only from 0.2 ex each
  // (Regal and Greater Augmentation stay; Wisdom and shards go by price).
  // PoE 2 only: PoE 1 keeps every currency item through Strict (its
  // strictness corpus wants Alchemy and Fusing there).
  currencyKeptMin: { poe2: { 3: 0.2 } },
  softCards: true,
  softShowsAll: false,
  lvStepUntil: { 1: 1, 2: 2, 3: 3, 4: 6, 5: 6 },
  // Guy 2026-12-16: on Strict the campaign showed no rares at all; keep
  // your build's rares through Strict.
  lvMyRaresUntil: 3,
  link5Until: 3,
  socket6Until: 3,
  rareUntil: 2,
  flasksOffFrom: 4,
  rareJewelsOffFrom: 5,
  newestFlasksUntil: 1,
  goldSmallOffFrom: 4
}

// Calibrated against NeverSink 8.21.2 on the strictness corpus
// (testing/fixtures/drops/poe1-levels.json, `ns`): a search over these
// numbers for the fewest item-levels apart, stricter never showing more.
const STD: Tuning = {
  // Price floors as Woke tuned's: the search's stricter ones hid cards and
  // cluster jewels NeverSink calls valuable (filter-own-proof.test.ts).
  slotFloor: [0.05, 0.1, 0.2, 0.42, 0.9, 1.9, 4],
  gearLadder: [[18, 38, 54, 80], [18, 44, 58, 80], [18, 47, 60, 80], [18, 50, 62, 80], [31, 55, 64, 80], [44, 60, 68, 80], [null, 65, 72, 80]],
  kindMin: { cards: [0, 0, 0, 0, 0, 0, 0], uniques: [0, 0, 0, 0, 0, 0, 0] },
  fragmentsAlways: true,
  currencyKeptUntil: 4,
  mechanicKeptUntil: 4,
  tierKeptUntil: 4,
  currencyKeptMin: {},
  softCards: true,
  softShowsAll: false,
  lvStepUntil: { 1: 3, 2: 4, 3: 4, 4: 4, 5: 6 },
  lvMyRaresUntil: -1,
  link5Until: 4,
  socket6Until: 3,
  rareUntil: 3,
  flasksOffFrom: 4,
  rareJewelsOffFrom: 5,
  newestFlasksUntil: -1,
  goldSmallOffFrom: 7
}

export const TUNINGS: Record<TuningId, Tuning> = { std: STD, woke: WOKE }

// Tests only: try other numbers for a tuning (the calibration against NeverSink).
export function overrideTuning (id: TuningId, t: Tuning): void {
  TUNINGS[id] = t
}

// A ref, so the tabs' computeds follow a switch (review find).
const active = shallowRef<TuningId>(DEFAULT_TUNING)
export function setTuning (id: TuningId | null | undefined): void {
  active.value = id && TUNINGS[id] ? id : DEFAULT_TUNING
}
export const tuningId = (): TuningId => active.value
export const tuning = (): Tuning => TUNINGS[active.value]
