// One stash read's gain, and sums over them (session profit). Net worth
// writes them (net-worth/valuation.ts gainOf); Session story and others read
// them through stash-gains.ts. Pure: no IO.
import { resolveSpends } from './spend'
import type { SpendKind, SpendMark } from './spend'

// One refresh's net change: what came in minus what went out.
export interface StashGain {
  at: number
  // The read before this one: the gain happened between the two.
  since: number | null
  netChaos: number
  netDivine: number | null
  added: number
  removed: number
  // Purchases and their returns (spend.ts). Older gains lack them.
  cashChaos?: number
  auto?: SpendKind
  mark?: SpendMark
  markChaos?: number
  topAddChaos?: number
}

// Refreshes whose read landed in [from, to], summed. Gains are only seen at a
// read, so a session's profit counts the reads inside it. Purchases count at
// most 0 (spend.ts); `spent` is what they left out.
export function gainsBetween (gains: StashGain[], from: number, to: number) {
  // Worked out over every gain: a purchase before `from` can be cancelled inside.
  const share = resolveSpends(gains)
  const inside = gains.filter(g => g.at >= from && g.at <= to)
  const counted = (g: StashGain) => share.get(g.at)?.counted ?? g.netChaos
  const chaos = inside.reduce((s, g) => s + counted(g), 0)
  const spent = inside.reduce((s, g) => s + (share.get(g.at)?.spent ?? 0), 0)
  // Each gain in divines at its own read's rate.
  const divOf = (g: StashGain) => {
    const c = counted(g)
    if (c === g.netChaos) return g.netDivine!
    return g.netChaos ? g.netDivine! * c / g.netChaos : 0
  }
  const divine = inside.every(g => g.netDivine != null) ? inside.reduce((s, g) => s + divOf(g), 0) : null
  return { chaos, divine, spent, reads: inside.length, first: inside[0]?.at ?? null, last: inside[inside.length - 1]?.at ?? null }
}
