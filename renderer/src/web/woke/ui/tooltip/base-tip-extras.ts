// What a gear base's tooltip adds (Guy's pick I7 in the tooltip audit,
// 2026-11-25): the item level the top tiers of the mods players care about
// need, from public/data/mod-tiers.json. The uniques on the base are listed
// by item-tip.ts. Pure; loaded on the first base hover.
import type { TierData } from './mod-tiers'
import type { TipLine, TipPart } from './tip-content'
import type { TipBaseUnique } from './tooltip'

const part = (text: string, tone: TipPart['tone']): TipPart => ({ text, tone })

// The data's mod families players look at, by a short name. Families that
// share a name (the three resistances) count as one.
const KEY_FAMILIES: Record<string, string> = {
  IncreasedLife: 'Life',
  IncreasedEnergyShield: 'Energy Shield',
  DefencesPercent: 'Defences %',
  EnergyShieldPercent: 'Energy Shield %',
  FireResistance: 'Resistances',
  ColdResistance: 'Resistances',
  LightningResistance: 'Resistances',
  ChaosResistance: 'Chaos Res',
  AllResistances: 'All Res',
  MovementVelocity: 'Movement Speed',
  ChanceToSuppressSpells: 'Suppression',
  IncreasedAttackSpeed: 'Attack Speed',
  IncreasedCastSpeed: 'Cast Speed',
  LocalPhysicalDamagePercent: 'Physical %',
  CriticalStrikeMultiplier: 'Crit Multi',
  CriticalStrikeChanceIncrease: 'Crit Chance',
  GlobalSkillGemLevel: '+1 Gems',
  IncreaseSocketedGemLevel: 'Socketed Gems',
  IncreasedWeaponElementalDamagePercent: 'Elemental Damage',
  WeaponCasterDamagePrefix: 'Spell Damage',
  SpellDamage: 'Spell Damage',
  GlobalDamageOverTimeMultiplier: 'DoT Multi',
  AllAttributes: 'All Attributes'
}

/** The item level the top tier of the mods players look at needs, three
 *  levels at most, highest first:
 *    Top tier needs
 *    Movement Speed: item level 86
 *    Suppression: item level 85
 *  Each on its own line, the level marked as one: "86 Movement Speed" in a
 *  row read like a roll (Guy, 15 Dec). Null when the data doesn't know the class. */
export function topTierLines (data: TierData, key: string): TipLine[] | null {
  const rows = data.classes[key]
  if (!rows) return null
  return topTierLinesOf(rows.map(([, family, , level]) => ({ family, level })), KEY_FAMILIES)
}

/** The same lines from a kind of gear's mods (PoE 2's mod tiers), with the
 *  families to name. */
export function topTierLinesOf (mods: Iterable<{ family: string, level: number }>, families: Record<string, string>): TipLine[] | null {
  const top = new Map<string, number>()
  for (const { family, level } of mods) {
    const name = families[family]
    if (name) top.set(name, Math.max(top.get(name) ?? 0, level))
  }
  const byLevel = new Map<number, string[]>()
  for (const [name, level] of top) byLevel.set(level, [...(byLevel.get(level) ?? []), name])
  const levels = [...byLevel.keys()].sort((a, b) => b - a).slice(0, 3)
  if (!levels.length) return null
  return [
    [part('Top tier needs', 'label')],
    ...levels.map((level): TipLine => [part(`${byLevel.get(level)!.slice(0, 3).join(', ')}: `, 'label'), part(`item level ${level}`, 'value')])
  ]
}

// The game's words for the drop tiers T0..T5 (loot-filter/drop-tier.ts).
const RARITY_WORD = ['extremely rare', 'very rare', 'very rare', 'rare', 'uncommon', 'common']

// Each unique on a base says how often it turns up, and a T0 one says
// "chase": the Loot tab leaves it out of the base's average-drop price and
// shows the base in Chase uniques.
export function rarityLabels (list: TipBaseUnique[], tiers: Record<string, number> | undefined): TipBaseUnique[] {
  if (!tiers) return list
  return list.map(u => {
    const t = tiers[u.name]
    if (t == null) return u
    const chase = t === 0
    return { ...u, grade: chase ? 'high' : 'unknown', label: chase ? 'chase' : RARITY_WORD[t] ?? '' }
  })
}
