// PoE 2's tiered currency: a Greater (tier 2) and a Perfect (tier 3) Chaos,
// Exalted, Regal… Orb use the very same art as the plain orb (the game's own
// files: Metadata CurrencyRerollRare2/3 both draw Art/2DItems/Currency/
// CurrencyRerollRare). Beside a chaos price that reads as "1 chaos = 29 chaos",
// so the app marks the tier on the art. A tier with art of its own (Jeweller's
// Orbs) gets no mark.
import { ITEM_BY_REF, isPoe2Data } from '@/assets/data'

const TIER = /^(Greater|Perfect) (.+)$/

export function currencyTier (name: string): 2 | 3 | null {
  if (!isPoe2Data()) return null
  const m = TIER.exec(name)
  if (!m) return null
  const own = ITEM_BY_REF('ITEM', name)?.[0]?.icon
  const base = ITEM_BY_REF('ITEM', m[2])?.[0]?.icon
  if (!own || own !== base) return null
  return m[1] === 'Greater' ? 2 : 3
}

export const TIER_MARK: Record<2 | 3, string> = { 2: 'II', 3: 'III' }
