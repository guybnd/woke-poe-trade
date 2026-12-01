// The price check's loot filter chip in PoE 2 (Loot2VerdictChip.vue): which
// step of your PoE 2 filter takes the checked item, and whether it hides it.
import type { MatchResult } from '../match'
import type { Section2, Step2 } from './sections'
import { BUILD_RULE_TYPE } from '../build-rules'

export interface Loot2Verdict {
  tone: 'bad' | 'dim' | 'quiet'
  icon: string
  label: string
  title: string
  // The step that decides it, for Go to rule and Show it.
  step?: Step2
}

export function loot2Verdict (m: MatchResult | null, sections: Section2[], valuable: boolean): Loot2Verdict | null {
  if (!m) return null
  const b = m.final?.block
  const sec = b?.type ? sections.find(s => s.type === b.type) : undefined
  const step = sec?.steps.find(st => st.tier === b!.tier)
  const where = sec && step ? `${sec.name} › ${step.name}` : b?.type === BUILD_RULE_TYPE ? "your PoB build's rule (PoB builds › Filter)" : 'a rule of its own'
  if (m.visibility === 'Hide') {
    return { tone: valuable ? 'bad' : 'dim', icon: 'fas fa-eye-slash', label: 'Your filter hides this', title: `Hidden by ${where}.`, step }
  }
  // Shown: only an icon, to find its step.
  if (!step) return null
  return { tone: 'quiet', icon: 'fas fa-filter', label: '', title: `Your filter shows this: ${where}.`, step }
}
