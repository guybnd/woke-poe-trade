// Rules made from the active PoB 2 build, at the top of the PoE 2 filter: the
// same rules as PoE 1's (build-rules.ts) less the two PoE 2 has no use for.
// Gems drop uncut there, never by name, and sockets have no colours or links.
import { computed } from 'vue'
import type { ComputedRef } from 'vue'
import { ITEM_BY_REF } from '@/assets/data'
import { useActiveBuild } from '../../pob-builds/active'
import { buildFacts } from '../../pob-builds/build-model'
import { buildRuleBlocks } from '../build-rules'
import type { BuildRuleGame, BuildRuleInput, BuildRuleSwitches } from '../build-rules'
import type { FilterBlock } from '../parse'

export type Build2Key = 'uniques' | 'bases' | 'hideWeapons'
export type Build2Switches = Record<Build2Key, boolean>

export const DEFAULT_BUILD2: Build2Switches = { uniques: true, bases: false, hideWeapons: false }

export const BUILD2_ROWS: Array<{ key: Build2Key, label: string }> = [
  { key: 'uniques', label: 'My uniques' },
  { key: 'bases', label: 'My rare bases' },
  { key: 'hideWeapons', label: 'Hide other weapon types while levelling' }
]

// Waystones start at area level 65: below it you are in the campaign.
export const LEVELLING_BELOW2 = 65

// The weapon classes NeverSink's PoE 2 filter names (the game rejects a class
// it doesn't have, so only these, never PoE 1's list).
export const WEAPON_CLASSES2 = [
  'Bows', 'Crossbows', 'One Hand Maces', 'Quarterstaves', 'Sceptres', 'Spears', 'Staves', 'Talismans', 'Two Hand Maces', 'Wands'
]

// PoE 2 item data category -> filter class.
const CATEGORY_CLASS2: Record<string, string> = {
  'Bow': 'Bows',
  'Crossbow': 'Crossbows',
  'One Hand Mace': 'One Hand Maces',
  'Warstaff': 'Quarterstaves',
  'Sceptre': 'Sceptres',
  'Spear': 'Spears',
  'Staff': 'Staves',
  'Talisman': 'Talismans',
  'Two Hand Mace': 'Two Hand Maces',
  'Wand': 'Wands'
}

export const POE2_BUILD_RULES: BuildRuleGame = { levellingBelow: LEVELLING_BELOW2, weaponClasses: WEAPON_CLASSES2 }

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
    const c = category ? CATEGORY_CLASS2[category] : undefined
    if (c && !out.includes(c)) out.push(c)
  }
  return out
}

export function buildRuleBlocks2 (input: BuildRuleInput | null, on: Build2Switches): FilterBlock[] {
  if (!input) return []
  const switches: BuildRuleSwitches = { gems: false, links: false, ...on }
  return buildRuleBlocks({ ...input, gems: [], linkColours: [] }, switches, POE2_BUILD_RULES)
}

// The active build, boiled down to what the rules need.
export function useBuildRuleInput2 (): ComputedRef<BuildRuleInput | null> {
  const build = useActiveBuild()
  return computed(() => {
    const d = build.details.value
    if (!d) return null
    const facts = buildFacts(d, build.level.value, build.act.value, build.loadout.value)
    const name = (build.relPath.value ?? '').split('/').pop()!.replace(/\.xml$/i, '')
    return {
      buildName: name || d.mainSkill || 'build',
      gems: [],
      linkColours: [],
      uniqueBases: [...new Set(facts.uniques.map(u => u.base).filter(Boolean))],
      rareBases: facts.bases.map(b => b.base),
      weaponClasses: weaponClassesOf2(facts.weaponBases)
    }
  })
}
