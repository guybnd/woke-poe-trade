// PoE 2's Always on page (PoE 1's Always on, in NeverSink's terms): what
// Strictness doesn't decide. A step still shown at Uber plus strict is always
// shown; one already hidden at Soft is always hidden. Your own changes that
// do the same (a step you showed or hid, your rules, flasks and charms you
// picked) are listed with them, marked yours. Pure, for the tests.
import type { FilterDoc } from '../parse'
import { readSections } from './sections'
import type { Section2, Step2 } from './sections'
import { stepItems } from './store'
import type { Poe2LootState } from './edits'

export type AlwaysTab = 'shown' | 'hidden'

export interface AlwaysRow2 {
  key: string
  tab: AlwaysTab
  // Loot class (the page heading), from sections.ts.
  cls: string
  name: string
  // An item for the icon and tooltip, when the row names one.
  item: string | null
  count: number | null
  mine: boolean
  why: string
  // What Reset and a click act on.
  kind: 'step' | 'rule' | 'charm' | 'charmQuality'
  at?: { type: string, tier: string }
  ruleId?: number
}

function stepRow (sec: Section2, s: Step2, tab: AlwaysTab, mine: boolean): AlwaysRow2 {
  const items = stepItems(sec, s)
  return {
    key: `step|${s.key}|${tab}`,
    tab,
    cls: sec.cls,
    name: `${sec.name} › ${s.name}`,
    item: items[0] ?? null,
    count: items.length || null,
    mine,
    why: mine
      ? `You ${tab === 'shown' ? 'show' : 'hide'} this step at every strictness`
      : tab === 'shown' ? 'NeverSink shows it even at Uber plus strict' : 'NeverSink hides it even at Soft',
    kind: 'step',
    at: { type: s.type, tier: s.tier }
  }
}

// `strict`: the strictest level's file with your changes; `soft`: the softest's.
export function alwaysRows2 (strict: FilterDoc | null, soft: FilterDoc | null, s: Poe2LootState): AlwaysRow2[] {
  const out: AlwaysRow2[] = []
  const seen = new Set<string>()
  const live = (st: Step2) => !st.disabled
  if (strict) {
    for (const sec of readSections(strict)) {
      for (const st of sec.steps) {
        if (!live(st) || st.visibility === 'Hide') continue
        const r = stepRow(sec, st, 'shown', s.vis[st.key] === 'Show')
        seen.add(r.key)
        out.push(r)
      }
    }
  }
  if (soft) {
    for (const sec of readSections(soft)) {
      for (const st of sec.steps) {
        if (!live(st) || st.visibility !== 'Hide') continue
        const r = stepRow(sec, st, 'hidden', s.vis[st.key] === 'Hide')
        if (!seen.has(r.key)) out.push(r)
      }
    }
  }
  for (const r of s.rules) {
    if (!r.on) continue
    const tab: AlwaysTab = r.visibility === 'Hide' ? 'hidden' : 'shown'
    out.push({ key: `rule|${r.id}`, tab, cls: 'own', name: r.name, item: null, count: null, mine: true, why: `Your rule ${tab === 'shown' ? 'shows' : 'hides'} what it takes at every strictness`, kind: 'rule', ruleId: r.id })
  }
  for (const [base, pick] of Object.entries(s.charms.bases).sort(([a], [b]) => a.localeCompare(b))) {
    const tab: AlwaysTab = pick === 'Hide' ? 'hidden' : 'shown'
    out.push({ key: `charm|${base}`, tab, cls: 'flasks', name: base, item: base, count: null, mine: true, why: `You ${pick === 'Hide' ? 'hide' : 'show'} it on the Flasks and charms page`, kind: 'charm' })
  }
  if (s.charms.quality != null) {
    out.push({ key: 'charmQuality', tab: 'shown', cls: 'flasks', name: `Flasks and charms from ${s.charms.quality}% quality`, item: null, count: null, mine: true, why: 'Your quality rule on the Flasks and charms page', kind: 'charmQuality' })
  }
  return out
}
