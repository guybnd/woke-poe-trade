// The active build, boiled down to what the loot filter's build rules need.
import { computed } from 'vue'
import type { ComputedRef } from 'vue'
import { ITEM_BY_REF } from '@/assets/data'
import { useActiveBuild } from '../pob-builds/active'
import { buildFacts, linkColours, loadoutOf, mainGroupOf } from '../pob-builds/build-model'
import { gemsLoaded } from '../pob-builds/gems'
import { gameCategoryClasses } from './build-rules'
import { isPoe2Loot } from './loot-game'
import type { BuildRuleInput } from './build-rules'

export function weaponClassesOf (bases: string[]): string[] {
  const out: string[] = []
  for (const base of bases) {
    const category = ITEM_BY_REF('ITEM', base)?.[0]?.craftable?.category
    for (const c of (category && gameCategoryClasses()[category]) || []) if (!out.includes(c)) out.push(c)
  }
  return out
}

export function useBuildRuleInput (): ComputedRef<BuildRuleInput | null> {
  const build = useActiveBuild()
  return computed(() => {
    const d = build.details.value
    // Wait for the gem table too, so the filter never saves build rules
    // without the build's gems and link colours. PoE 2 has neither: gems drop
    // uncut, sockets have no colours (build-rules2.ts).
    const poe2 = isPoe2Loot()
    if (!d || (!poe2 && !gemsLoaded.value)) return null
    const level = build.level.value
    const act = build.act.value
    const pick = build.loadout.value
    const facts = buildFacts(d, level, act, pick)
    const set = loadoutOf(d, level, act, pick).skillSet?.item
    const main = set ? mainGroupOf(set.groups) : null
    const name = (build.relPath.value ?? '').split('/').pop()!.replace(/\.xml$/i, '')
    return {
      buildName: name || d.mainSkill || 'build',
      gems: poe2 ? [] : facts.gems,
      linkColours: main && !poe2 ? linkColours(main) : [],
      uniqueBases: [...new Set(facts.uniques.map(u => u.base).filter(Boolean))],
      rareBases: facts.bases.map(b => b.base),
      weaponClasses: weaponClassesOf(facts.weaponBases)
    }
  })
}
