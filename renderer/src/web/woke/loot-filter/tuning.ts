// The filter's tuning (Guy 2026-12-02, picks on "Default filter and Woke
// tuned"): the numbers each Strictness level uses, in two sets on the same
// rules. "FilterBlade-like" (the default) is as close to NeverSink's newest
// filter as we can get, square by square on the strictness test's chart;
// "Woke tuned" is Guy's own tuning. One switch beside Strictness picks it
// (presets.currency.tuning).
//
// The compose and the Loot/Gear tabs read the active set through tuning();
// setTuning() picks it before they run (compose.ts, the store).

export type TuningId = 'fb' | 'woke'
export const TUNING_IDS: readonly TuningId[] = ['fb', 'woke']
export const TUNING_NAMES: Record<TuningId, string> = { fb: 'FilterBlade-like', woke: 'Woke tuned' }
export const DEFAULT_TUNING: TuningId = 'fb'

// Levels are 0 Soft .. 6 Uber plus; -1 never, 7 always.
export interface Tuning {
  // The min price a slot of the inventory has to be worth to show, by level.
  slotFloor: readonly [number, number, number, number, number, number, number]
  // Rare gear: points where Small, Normal, Big and Beam start, by level
  // (null: Small hidden).
  gearLadder: ReadonlyArray<readonly [number | null, number, number, number]>
  // From this level, cards and uniques need a price of their own.
  kindMinFrom: number
  kindMin: { cards: number, uniques: number }
  // Through this level every currency item and fragment shows (bar shards,
  // splinters, lifeforce, Expedition currency); at Soft every card too.
  currencyKeptUntil: number
  softCards: boolean
  // Soft hides almost nothing: white and magic gear, the skeleton's hides
  // and levelling's hides show at Soft.
  softShowsAll: boolean
  // Levelling gear: the strictest level each step (1 Small .. 5 Tink) shows at.
  lvStepUntil: Readonly<Record<number, number>>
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
  gearLadder: [[22, 38, 54, 80], [30, 44, 58, 80], [34, 47, 60, 80], [38, 50, 62, 80], [null, 55, 64, 80], [null, 60, 68, 80], [null, 65, 72, 80]],
  kindMinFrom: 3,
  kindMin: { cards: 2, uniques: 5 },
  currencyKeptUntil: 3,
  softCards: true,
  softShowsAll: true,
  lvStepUntil: { 1: 1, 2: 2, 3: 3, 4: 6, 5: 6 },
  link5Until: 3,
  socket6Until: 2,
  rareUntil: 1,
  flasksOffFrom: 4,
  rareJewelsOffFrom: 5,
  newestFlasksUntil: 3,
  goldSmallOffFrom: 4
}

// Calibrated against NeverSink 8.21.2 on the strictness corpus
// (testing/fixtures/drops/poe1-levels.json, `ns`).
const FB: Tuning = { ...WOKE }

export const TUNINGS: Record<TuningId, Tuning> = { fb: FB, woke: WOKE }

let active: TuningId = DEFAULT_TUNING
export function setTuning (id: TuningId | null | undefined): void {
  active = id && TUNINGS[id] ? id : DEFAULT_TUNING
}
export const tuningId = (): TuningId => active
export const tuning = (): Tuning => TUNINGS[active]
