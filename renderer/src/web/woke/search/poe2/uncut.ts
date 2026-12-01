// Uncut gems in PoE 2's Ctrl+Space: each uncut gem priced by level (poe.ninja
// prices them as "Uncut Skill Gem (Level 20)"), with the gem tiers each level
// can engrave. "uncut", or "uncut skill" / "uncut spirit" / "uncut support".
// A provider of registry.ts; a gem's "Where to get" card (cards.ts) uses the
// same prices for the cheapest uncut gem that makes it.
//
// A gem's tier is the lowest uncut level that makes it (cards.ts gemSource):
// skills odd tiers 1-13, Spirit gems 4, 8 and 14, supports 1-5. A higher level
// makes it too, and the gem starts at that level.
import { matchRank } from '../search'
import type { Lookup, LookupCard, LookupContext, LookupRow, LookupSection } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

export type UncutKind = 'skill' | 'spirit' | 'support'
export const UNCUT: Record<UncutKind, { name: string, label: string, levels: number[], tiers: number[] }> = {
  skill: { name: 'Uncut Skill Gem', label: 'Skill gems', levels: range(1, 20), tiers: [1, 3, 5, 7, 9, 11, 13] },
  spirit: { name: 'Uncut Spirit Gem', label: 'Spirit gems', levels: range(4, 20), tiers: [4, 8, 14] },
  support: { name: 'Uncut Support Gem', label: 'Support gems', levels: range(1, 5), tiers: [1, 2, 3, 4, 5] }
}
function range (a: number, b: number): number[] {
  return Array.from({ length: b - a + 1 }, (_, i) => a + i)
}

export const uncutName = (kind: UncutKind, level: number) => `${UNCUT[kind].name} (Level ${level})`

// The gem tiers a level makes: "tiers 1-7", "tier 4", "every tier".
export function tiersMade (kind: UncutKind, level: number): string {
  const tiers = UNCUT[kind].tiers
  const made = tiers.filter(t => t <= level)
  if (made.length === tiers.length) return 'every tier'
  if (made.length === 1) return `tier ${made[0]}`
  return `tiers ${made[0]}-${made[made.length - 1]}`
}

// Which uncut gem makes a gem of this tier: the uncut kind the gem is cut from.
export function uncutKindFor (gemClass: string | undefined, tier: number): UncutKind {
  if (gemClass === 'support') return 'support'
  return tier % 2 === 0 ? 'spirit' : 'skill'
}

// The cheapest priced uncut gem that makes a gem of this tier: its level and price.
export function cheapestUncut (kind: UncutKind, tier: number, price: (name: string) => number | null): { level: number, chaos: number } | null {
  let best: { level: number, chaos: number } | null = null
  for (const level of UNCUT[kind].levels) {
    if (level < tier) continue
    const chaos = price(uncutName(kind, level))
    if (chaos != null && chaos > 0 && (!best || chaos < best.chaos)) best = { level, chaos }
  }
  return best
}

function levelRows (kind: UncutKind, ctx: LookupContext): LookupRow[] {
  return UNCUT[kind].levels.map(level => ({
    label: uncutName(kind, level),
    item: { name: uncutName(kind, level) },
    note: tiersMade(kind, level),
    chaos: ctx.price(uncutName(kind, level)),
    bulk: true
  }))
}

const ORDER: UncutKind[] = ['skill', 'spirit', 'support']
export const UNCUT_GROUP = 'Uncut gems'

function card (kinds: UncutKind[], ctx: LookupContext): LookupCard {
  const one = kinds.length === 1 ? kinds[0] : null
  const sections: LookupSection[] = kinds.map(k => ({ label: kinds.length > 1 ? UNCUT[k].label : undefined, rows: levelRows(k, ctx) }))
  const priced = kinds.some(k => UNCUT[k].levels.some(l => ctx.price(uncutName(k, l)) != null))
  sections.push({
    text: [
      'A level makes every gem of its tier or lower, and the gem starts at that level.',
      ...priced ? [] : ['poe.ninja has no uncut gem prices for this league yet.'],
      "Cut gems have no poe.ninja price, so which gem is worth cutting isn't shown."
    ]
  })
  return {
    id: `poe2:uncut:${kinds.join('-')}`,
    group: UNCUT_GROUP,
    name: one ? UNCUT[one].name : 'Uncut gems',
    sub: one ? `Levels ${UNCUT[one].levels[0]}-${UNCUT[one].levels.at(-1)}, priced` : 'Skill, Spirit and Support, by level',
    icon: 'fas fa-gem',
    tip: one ? { name: UNCUT[one].name } : undefined,
    sections,
    actions: [{ label: 'Find in stash', stash: 'Uncut' }]
  }
}

export const uncutLookup: Lookup = (query, ctx) => {
  const q = query.trim().toLowerCase()
  if (q.length < 4) return []
  if ('uncut gems'.startsWith(q) || q === 'uncut gem') return [card(ORDER, ctx)]
  // "uncut spirit gems": the name says gem.
  const one = q.replace(/gems$/, 'gem')
  const kind = ORDER.find(k => matchRank(UNCUT[k].name, one) === 0)
  // "uncut skill gem 20": the item answers have that row; this is the ladder.
  if (kind && !/\d/.test(q)) return [card([kind], ctx)]
  return []
}

export const provider: Poe2SearchProvider = { id: 'uncut-gems', order: 30, lookup: () => uncutLookup }
