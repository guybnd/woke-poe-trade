// Session analytics reads prices in the app's one unit (divine units pick
// "where" A; the window's own orb toggle went, pick a1 B): divines when the
// player picked them, else the small unit ('chaos' here, which is exalts in
// PoE 2 through exaltChaos).
import type { PriceUnit } from '../ui/small-unit'

export const analyticsUnit = (unit: PriceUnit): 'div' | 'chaos' => unit === 'div' ? 'div' : 'chaos'
