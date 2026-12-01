// Our PoE 1 filter as a new player gets it, for tests and reports that run
// every item through it: our own skeleton (own-base.ts) at a NeverSink
// strictness, the Loot tab and rare weights on, prices from `lookup`.
// Settled as the store settles it, so the matcher's index skips blocks that
// can't take an item's class and base. Call loadGameData() and
// loadOwnTables() first.
import { composeFilter } from '@/web/woke/loot-filter/compose'
import { DEFAULT_BUILD_RULES } from '@/web/woke/loot-filter/build-rules'
import { defaultPresets } from '@/web/woke/loot-filter/presets'
import type { PriceLookup } from '@/web/woke/loot-filter/economy'
import { ownBaseText } from '@/web/woke/loot-filter/own-base'
import { ownTables } from '@/web/woke/loot-filter/own-lists'
import { settleDoc } from '@/web/woke/loot-filter/match'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import type { ComposeInput } from '@/web/woke/loot-filter/compose'
import type { TuningId } from '@/web/woke/loot-filter/tuning'

const BASIC: Record<string, number> = { 'Divine Orb': 160, 'Chaos Orb': 1 }
// Two prices only: the rows fall back to last league's guesses.
export const basicLookup: PriceLookup = (_g, base) => BASIC[base] != null ? { chaos: BASIC[base], thin: false } : null

// `extra`: what the store adds once it has prices and the tooltip data
// (divination card sets, poe.ninja's gem lines).
// `tuning`: Woke tuned for tests of Guy's own numbers; unset is the default (Standard).
export function ownFilter (level: string, lookup: PriceLookup = basicLookup, extra: Pick<ComposeInput, 'cards' | 'gems'> = {}, tuning?: TuningId): FilterDoc {
  const p = defaultPresets()
  if (tuning) p.currency.tuning = tuning
  p.currency.on = true
  p.weights.on = true
  return settleDoc(composeFilter(ownBaseText(level), {
    presets: p,
    rules: [],
    edits: [],
    buildRules: { ...DEFAULT_BUILD_RULES },
    build: null,
    moves: [],
    safetyNet: { on: false, minChaos: 20 },
    prices: { lookup, safety: null, breakdown: null },
    dustList: null,
    heldBack: () => false,
    stackHeld: () => false,
    own: ownTables.value,
    ownBase: true,
    ...extra
  }).doc)
}
