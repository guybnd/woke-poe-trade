// The active PoB 2 build, boiled down to what the PoE 2 filter's build rules
// need (build-rules2.ts). Kept apart so the rules themselves stay plain code.
import { computed } from 'vue'
import type { ComputedRef } from 'vue'
import { useActiveBuild } from '../../pob-builds/active'
import { buildFacts } from '../../pob-builds/build-model'
import type { BuildRuleInput } from '../build-rules'
import { weaponClassesOf2 } from './build-rules2'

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

// A build is picked but not read yet (startup, or a switch in PoB builds).
export function useBuildPending2 (): ComputedRef<boolean> {
  const build = useActiveBuild()
  return computed(() => !!build.relPath.value && !build.details.value && !build.error.value)
}
