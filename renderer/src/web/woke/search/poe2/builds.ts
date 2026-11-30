// PoE 2's PoB builds in Ctrl+Space (WOKEPOET-735), a provider (registry.ts):
// your builds list (the saved answers list them once the list is read, as in
// PoE 1), the build in use by name, "build" or "pob", and each skill of the
// build in use by its gem's name, with its supports.
import { AppConfig } from '@/web/Config'
import { isWidgetTypeOn } from '../../modules'
import { POB_BUILDS_TYPE, lastBuildList, pobApi } from '../../pob-builds/widget'
import type { PobBuildsWidget, PobDetails, PobSkillGroup } from '../../pob-builds/widget'
import { useActiveBuild } from '../../pob-builds/active'
import { allLinkGroups, gearLayout, loadoutOf, orderedGems, shortNumber, buildDps, slotLabel } from '../../pob-builds/build-model'
import { matchRank } from '../search'
import type { Lookup, LookupCard, LookupRow, LookupSection } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

const LIST_MAX_AGE = 5 * 60_000
let listing = false

function pobWidget (): PobBuildsWidget | undefined {
  const cfg = AppConfig()
  if (!isWidgetTypeOn(cfg, POB_BUILDS_TYPE)) return undefined
  return cfg.widgets.find(w => w.wmType === POB_BUILDS_TYPE) as PobBuildsWidget | undefined
}

// The saved answers read lastBuildList: fill it when it's missing or old.
function loadList () {
  const w = pobWidget()
  const last = lastBuildList.value
  if (!w || listing || (last && Date.now() - last.at < LIST_MAX_AGE)) return
  listing = true
  const asked = Date.now()
  pobApi.list(w)
    .then(res => { if ((lastBuildList.value?.at ?? 0) < asked) lastBuildList.value = { at: Date.now(), builds: res.builds } })
    .catch(() => {})
    .finally(() => { listing = false })
}

const openBuild = (relPath: string) => ({ label: 'Open in PoB builds', open: { tool: POB_BUILDS_TYPE, id: relPath } })
const gemRow = (g: { name: string, level: number | null, quality: number | null }): LookupRow => ({
  label: g.name,
  value: [g.level, g.quality].some(v => v != null) ? `${g.level ?? '?'}/${g.quality ?? 0}` : undefined,
  item: { name: g.name, type: 'SkillGem' }
})

function buildCard (relPath: string, name: string, d: PobDetails, groups: PobSkillGroup[], slots: Parameters<typeof gearLayout>[0]): LookupCard {
  const cls = d.ascendClassName || d.className
  const st = d.stats ?? {}
  const dps = buildDps(st)
  const stats: LookupRow[] = [
    ...(cls ? [{ label: 'Class', value: d.level != null ? `${cls}, level ${d.level}` : cls }] : []),
    ...(d.mainSkill ? [{ label: 'Main skill', value: d.mainSkill }] : []),
    ...(dps ? [{ label: 'DPS', value: shortNumber(dps) }] : []),
    ...(st.Life && st.Life > 1 ? [{ label: 'Life', value: shortNumber(st.Life) }] : []),
    ...(st.EnergyShield ? [{ label: 'Energy Shield', value: shortNumber(st.EnergyShield) }] : []),
    ...(st.TotalEHP ? [{ label: 'EHP', value: shortNumber(st.TotalEHP) }] : [])
  ]
  const layout = gearLayout(slots, groups)
  const gear: LookupRow[] = [layout.main, ...layout.linked, ...layout.plain]
    .flatMap(r => r?.item ? [{
      label: slotLabel(r.slot) || r.slot,
      value: r.item.name,
      // Uniques are items with a tooltip; a rare's name is its own.
      ...(r.item.rarity === 'UNIQUE' ? { item: { name: r.item.name } } : {})
    }] : [])
  const sections: LookupSection[] = [{ rows: stats }]
  if (gear.length) sections.push({ label: 'Gear', rows: gear })
  return {
    id: `poe2-build:${relPath}`,
    group: 'Your build',
    name,
    sub: [cls, d.mainSkill].filter(Boolean).join(' · ') || 'PoB build',
    icon: 'fas fa-diagram-project',
    sections,
    actions: [openBuild(relPath)]
  }
}

function makeLookup (): Lookup {
  loadList()
  const build = useActiveBuild()
  // Read here, so the answers follow the build file.
  const d = build.details.value
  const relPath = build.relPath.value
  // A build file PoB wrote oddly never breaks the palette: no answers instead.
  return (query) => {
    try {
      return answers(query)
    } catch (e) {
      console.warn('[search] PoE 2 builds', e)
      return []
    }
  }
  function answers (query: string): LookupCard[] {
    loadList()
    const q = query.trim()
    if (!d || !relPath || q.length < 3) return []
    const name = relPath.split('/').pop()!.replace(/\.xml$/i, '')
    const loadout = loadoutOf(d, null, null, build.loadout.value)
    const groups = loadout.skillSet?.item.groups ?? []
    const slots = loadout.itemSet?.item.slots ?? []
    const cards: LookupCard[] = []
    if (/^(build|pob)/i.test(q) || matchRank(name, q) >= 0) cards.push(buildCard(relPath, name, d, groups, slots))
    // Each skill by any of its gems' names, the skill itself first.
    for (const g of allLinkGroups(groups)) {
      const gems = orderedGems(g).filter(x => x.name)
      const hit = gems.find(x => { const r = matchRank(x.name, q); return r >= 0 && r < 2 })
      if (!hit) continue
      const head = gems[0]
      cards.push({
        id: `poe2-build-skill:${relPath}:${cards.length}`,
        group: 'Your build',
        name: head.name,
        sub: hit === head ? `In ${name}` : `${hit.name} supports it · in ${name}`,
        icon: 'fas fa-gem',
        tip: { name: head.name, type: 'SkillGem' },
        sections: [{ label: g.label || 'Skill', rows: gems.map(gemRow) }],
        actions: [openBuild(relPath)]
      })
      if (cards.length >= 6) break
    }
    return cards
  }
}

export const provider: Poe2SearchProvider = { id: 'builds', order: 95, lookup: makeLookup }
