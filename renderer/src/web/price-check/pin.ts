// woke: a pinned price check (WOKEPOET-1092, Guy's picks A + C, 20 Dec).
// Pinned, the window stays open when the game takes focus back (a whisper, a
// trip to the seller's hideout), see-through while the mouse is off it, so you
// can buy several items from one search. Unpinned, the price check key with
// nothing under the mouse brings the last check back as it was.
// No app imports: WokeOverlay reads `hasLastCheck` at startup (startup JS budget).
import { shallowRef } from 'vue'

export const pricePinned = shallowRef(false)
// A check (window, not the small card) the window can show again.
export const hasLastCheck = shallowRef(false)

// The optional pin key's target (Config.ts shortcuts).
export const PRICE_PIN_TARGET = 'price-check-pin'
// How solid the pinned window is with the mouse off it (pins' own default look).
export const PINNED_OPACITY = 0.45

type Flag = string
// The window's flags pinned or not: a pinned window doesn't hide on blur. The
// built-in trade site keeps its own invisible-on-blur either way.
export function pinFlags<T extends Flag> (flags: readonly T[], pinned: boolean, browser: boolean): T[] {
  const rest = flags.filter(f => f !== 'hide-on-blur')
  return pinned || browser ? rest : [...rest, 'hide-on-blur' as T]
}

// What the price check key does when the game copied nothing (no item under
// the mouse): show the last check again, or nothing to do (the toast says so).
export function reopensOnMiss (target: string, last: boolean): boolean {
  return target === 'price-check' && last
}
