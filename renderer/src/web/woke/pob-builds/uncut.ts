// Which uncut gem makes a PoE 2 gem, and the tooltip line that says so.
// Light on purpose: every PoE 2 gem tooltip imports it (ui/tooltip/poe2/tip.ts).
import type { Poe2Gem } from '@/assets/data/poe2/wiki'

// PoE 2 has no gem vendors: gems are cut from Uncut Skill, Spirit and Support
// Gems, and an uncut gem of level N cuts any gem of tier N or lower. Lineage
// supports drop from bosses; skills with no tier come from an item, an
// ascendancy or a passive.
export type Poe2UncutKind = 'skill' | 'spirit' | 'support'
export type Poe2Uncut = { kind: Poe2UncutKind, level: number } | { kind: 'lineage' } | { kind: 'granted' }

export const UNCUT_NAME: Record<Poe2UncutKind, string> = { skill: 'Uncut Skill Gem', spirit: 'Uncut Spirit Gem', support: 'Uncut Support Gem' }

// One line for a gem's tooltip.
export function uncutLine (u: Poe2Uncut | undefined): string | undefined {
  if (!u) return undefined
  if (u.kind === 'lineage') return 'Lineage support: no uncut gem makes it. It drops from bosses, or trade for it'
  if (u.kind === 'granted') return 'No uncut gem makes it in 1.0: an item, your ascendancy or a passive grants it, or it left the gem list'
  return `Cut from an ${UNCUT_NAME[u.kind]} of level ${u.level} or higher`
}

// Which uncut gem cuts this gem. The tier is the lowest uncut level that
// offers it. Persistent buffs (auras, heralds, banners, Cast on X, Mirage
// Archer) come from Uncut Spirit Gems ("Creates a Persistent Buff Skill
// Gem"): their tiers are all 4, 8 or 14, and Uncut Spirit Gems start at 4.
// Persistent minions without the Buff tag (Skeletal Arsonist, tier 3) are
// Skill gems. Supports all come from Uncut Support Gems.
export function uncutOf (g: Poe2Gem): Poe2Uncut {
  const tags = g.tags ?? []
  if (tags.includes('Lineage')) return { kind: 'lineage' }
  if (g.tier == null) return { kind: 'granted' }
  if (g.class === 'support') return { kind: 'support', level: g.tier }
  return { kind: tags.includes('Persistent') && tags.includes('Buff') ? 'spirit' : 'skill', level: g.tier }
}
