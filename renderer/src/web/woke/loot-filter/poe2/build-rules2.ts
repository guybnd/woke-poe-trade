// Rules made from the active PoB 2 build, at the top of the PoE 2 filter: the
// same rules as PoE 1's (build-rules.ts) less the two PoE 2 has no use for.
// Gems drop uncut there, never by name, and sockets have no colours or links.
// PoE 2's weapon classes and levelling end live in build-rules.ts, shared.
import { ITEM_BY_REF } from '@/assets/data'
import { CATEGORY_CLASSES2, LEVELLING_BELOW2, POE2_BUILD_RULES, WEAPON_CLASSES2, buildRuleBlocks } from '../build-rules'
import type { BuildRuleInput, BuildRuleSwitches } from '../build-rules'
import type { FilterBlock } from '../parse'

export { LEVELLING_BELOW2, POE2_BUILD_RULES, WEAPON_CLASSES2 }

export type Build2Key = 'uniques' | 'bases' | 'hideWeapons'
export type Build2Switches = Record<Build2Key, boolean>

export const DEFAULT_BUILD2: Build2Switches = { uniques: true, bases: false, hideWeapons: false }

export function normalizeBuild2 (raw: unknown): Build2Switches {
  const r = (raw && typeof raw === 'object' ? raw : {}) as Partial<Build2Switches>
  const out = { ...DEFAULT_BUILD2 }
  for (const k of Object.keys(DEFAULT_BUILD2) as Build2Key[]) if (typeof r[k] === 'boolean') out[k] = r[k]!
  return out
}

export function weaponClassesOf2 (bases: string[]): string[] {
  const out: string[] = []
  for (const base of bases) {
    const category = ITEM_BY_REF('ITEM', base)?.[0]?.craftable?.category
    for (const c of (category && CATEGORY_CLASSES2[category]) || []) if (!out.includes(c)) out.push(c)
  }
  return out
}

export function buildRuleBlocks2 (input: BuildRuleInput | null, on: Build2Switches): FilterBlock[] {
  if (!input) return []
  const switches: BuildRuleSwitches = { gems: false, links: false, ...on }
  return buildRuleBlocks({ ...input, gems: [], linkColours: [] }, switches, POE2_BUILD_RULES)
}
