// PoE 2's Loot tab numbers, all in one place, all in chaos (Guy 2026-12-19:
// the PoE 2 Loot tab counts in chaos, like PoE 1; prices are shown in the
// player's unit). Change a number here and every part of the Loot tab follows.
// PoE 1's live in tuning.ts. Levels run Soft, Regular, Semi-strict, Strict,
// Very strict, Uber, Uber plus.
// At 19.3 chaos a divine (2026-12-19): 0.1c ≈ 1.4 ex, 1c ≈ 13.9 ex, 10c ≈ 0.5 div.
export const POE2_LOOT = {
  // All loot's built-in steps: Small (the line, before Strictness), then
  // where Normal, Decent, Big and Tink start. Strictness lifts the line over
  // Normal from Strict, so Small shows on currency only.
  line: 0.02,
  from: [0.1, 0.3, 1, 6] as [number, number, number, number],
  // What Strictness puts the line at, a slot of the inventory, by level
  // (Guy 2026-12-15: "when mapping, hide under 1ex items from strict").
  slotFloor: [0.005, 0.01, 0.02, 0.1, 0.2, 0.4, 0.8] as const,

  // Currency's own steps (Guy 2026-12-19): Small, Normal, Decent, Big, Tink.
  currency: [0.1, 0.25, 1, 2.5, 10] as const,
  // What Strictness multiplies currency's Small by, by level: as set until
  // Uber, then up, so Normal is squeezed out at Uber plus.
  currencyStrict: [1, 1, 1, 1, 1, 2, 4] as const,

  // Big starts at least here, by level (Guy 2026-12-18: "25 ex from strict
  // and up, on uber to 50").
  bigFloor: [0, 0, 0, 2, 2, 4, 4] as const,
  // A chase unique: at least this, and CHASE_RATIO times its base's median.
  chaseMin: 5,
  // Early league: a base's uniques sold at least this in the first days.
  earlyMin: 0.5,
  // Woke tuned only: at Strict, a currency item shows from this each (Guy
  // 2026-12-15: "0.2 ex", so Regal and Greater Augmentation stay).
  currencyKeptMin: { 3: 0.015 } as Readonly<Partial<Record<number, number>>>,
  // Woke tuned only: a unique or a card shows from this, by level.
  kindMin: { cards: [0, 0, 0, 0.2, 0.2, 0.2, 0.2], uniques: [0, 0, 0, 0.5, 0.5, 0.5, 0.5] },
  // A guessed price counts as at least this (about 1.4 ex, as before).
  estMin: 0.1,
  // The price safety net: anything worth this many divines shows.
  safetyMinDiv: 0.1,
  // Full stacks the steps reach (a pile counts up to this many); one not
  // listed counts as 10. Verisium drops in stacks up to 1000 (Guy 2026-12-19).
  stacks: { Verisium: 1000 },
  // A divine in chaos, when the day-one table doesn't say.
  divineFallback: 20
} as const
