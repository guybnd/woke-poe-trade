// A PoE 1 Inscribed Ultimatum's deal: what it asks you to sacrifice and what
// it gives back (WOKEPOET-907). The copy has, in this order:
//   Challenge: Protect the Altar
//   Area Level: 83
//   Requires Sacrifice: Gemcutter's Prism x5     (or a unique, "Eclipse Solaris")
//   Reward: Doubles sacrificed Currency          (or a unique, "Jorrhast's Blacksteel")
// Wordings from the game's ClientStrings (UltimatumItemisedTrial*) and its
// UltimatumItemisedRewards table: doubled currency, doubled divination cards,
// a mirrored rare ("Mirrorable, Rare Item" for "Item and Mirrored Copy") or
// one unique for another.

/** poe.ninja's namespace for a price lookup (background/Prices.ts). */
export type PriceNs = 'ITEM' | 'UNIQUE' | 'DIVINATION_CARD'

export type DealKind = 'currency' | 'cards' | 'mirror' | 'item'

export interface DealPart {
  name: string
  count: number
  /** Where poe.ninja lists it; null: try each (a unique, mostly). */
  ns: PriceNs | null
  /** Not an item to price ("Mirrorable, Rare Item"). */
  unpriced?: true
}

export interface UltimatumDeal {
  challenge: string | null
  kind: DealKind
  sacrifice: DealPart
  reward: DealPart
}

const SACRIFICE = /^Requires Sacrifice: (.+?)(?: x(\d+))?$/
const REWARD = /^Reward: (.+?)(?: x(\d+))?$/
const CHALLENGE = /^Challenge: (.+)$/

const DOUBLES: Record<string, { kind: DealKind, ns: PriceNs }> = {
  'Doubles sacrificed Currency': { kind: 'currency', ns: 'ITEM' },
  'Doubles sacrificed Divination Cards': { kind: 'cards', ns: 'DIVINATION_CARD' }
}
const MIRROR = 'Item and Mirrored Copy'

/** The deal in an Inscribed Ultimatum's copy; null when it has none (PoE 2's). */
export function readUltimatum (rawText: string): UltimatumDeal | null {
  let challenge: string | null = null
  let sac: RegExpExecArray | null = null
  let rew: RegExpExecArray | null = null
  for (const raw of rawText.split(/\r?\n/)) {
    const line = raw.trim()
    challenge ??= CHALLENGE.exec(line)?.[1] ?? null
    sac ??= SACRIFICE.exec(line)
    rew ??= REWARD.exec(line)
  }
  if (!sac || !rew) return null
  const sacName = sac[1]
  const sacCount = sac[2] ? Number(sac[2]) : 1
  const double = DOUBLES[rew[1]]
  if (double) {
    return {
      challenge,
      kind: double.kind,
      sacrifice: { name: sacName, count: sacCount, ns: double.ns },
      reward: { name: sacName, count: sacCount * 2, ns: double.ns }
    }
  }
  if (rew[1] === MIRROR) {
    return {
      challenge,
      kind: 'mirror',
      sacrifice: { name: sacName, count: 1, ns: null, unpriced: true },
      reward: { name: rew[1], count: 1, ns: null, unpriced: true }
    }
  }
  return {
    challenge,
    kind: 'item',
    sacrifice: { name: sacName, count: sacCount, ns: null },
    reward: { name: rew[1], count: rew[2] ? Number(rew[2]) : 1, ns: null }
  }
}

const ALL_NS: PriceNs[] = ['UNIQUE', 'DIVINATION_CARD', 'ITEM']

/**
 * One copy's chaos price: `lookup` asks poe.ninja in one namespace. A Chaos
 * Orb is 1c by definition and has no poe.ninja row (as in net-worth/prices.ts).
 */
export function unitPrice (part: DealPart, lookup: (ns: PriceNs, name: string) => number | null): number | null {
  if (part.unpriced) return null
  if (part.name === 'Chaos Orb') return 1
  for (const ns of part.ns ? [part.ns] : ALL_NS) {
    const chaos = lookup(ns, part.name)
    if (chaos != null) return chaos
  }
  return null
}

export type Verdict = 'run' | 'skip'

export interface DealValue {
  /** Chaos for the whole stack; null when unpriced. */
  reward: number | null
  sacrifice: number | null
  /** Reward less sacrifice. */
  profit: number | null
  /** Run it when the profit beats selling the Ultimatum (or beats nothing, when it has no price). */
  verdict: Verdict | null
}

/** `unit`: one copy's chaos price, null if unknown. `own`: the Ultimatum's own price. */
export function valueDeal (deal: UltimatumDeal, unit: (part: DealPart) => number | null, own: number | null): DealValue {
  const total = (part: DealPart) => {
    if (part.unpriced) return null
    const one = unit(part)
    return one == null ? null : one * part.count
  }
  const reward = total(deal.reward)
  const sacrifice = total(deal.sacrifice)
  const profit = reward != null && sacrifice != null ? reward - sacrifice : null
  const verdict = profit == null ? null : profit > (own ?? 0) ? 'run' : 'skip'
  return { reward, sacrifice, profit, verdict }
}
