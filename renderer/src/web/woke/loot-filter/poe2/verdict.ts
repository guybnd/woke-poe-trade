// The price check's loot filter chip in PoE 2 (Loot2VerdictChip.vue): which
// step of your PoE 2 filter takes the checked item, whether it hides it, and
// the one-click change its Fix menu offers.
import type { MatchResult } from '../match'
import { canTakeItems, homeStepIn } from './sections'
import type { Section2, Step2 } from './sections'
import { BUILD_RULE_TYPE } from '../build-rules'

export interface Loot2Verdict {
  tone: 'bad' | 'dim' | 'quiet'
  icon: string
  label: string
  title: string
  // The step that decides it, for Go to rule.
  step?: Step2
}

// What Fix changes. A move takes this base to another step of its group (so
// every item of that base, which the label says for gear); a step change
// shows a whole step, so its label says that too.
export type Loot2Fix =
  | { kind: 'move', label: string, type: string, base: string, to: string, toName: string }
  | { kind: 'vis', label: string, step: Step2, vis: 'Show' }

export function loot2Verdict (m: MatchResult | null, sections: Section2[], valuable: boolean): Loot2Verdict | null {
  if (!m) return null
  const { sec, step } = stepOf(m, sections)
  const where = sec && step ? `${sec.name} › ${step.name}` : m.final?.block?.type === BUILD_RULE_TYPE ? "your PoB build's rule (PoB builds › Filter)" : 'a rule of its own'
  if (m.visibility === 'Hide') {
    return { tone: valuable ? 'bad' : 'dim', icon: 'fas fa-eye-slash', label: 'Your filter hides this', title: `Hidden by ${where}.`, step }
  }
  // Shown: only an icon, to find its step or hide it.
  if (!step) return null
  return { tone: 'quiet', icon: 'fas fa-filter', label: '', title: `Your filter shows this: ${where}.`, step }
}

function stepOf (m: MatchResult, sections: Section2[]) {
  const b = m.final?.block
  const sec = b?.type ? sections.find(s => s.type === b.type) : undefined
  const step = sec?.steps.find(st => st.tier === b!.tier)
  return { sec, step }
}

export interface FixOptions {
  // The item's filter base (BaseType).
  base: string | null
  // Worth keeping, or no price to tell: Fix never offers to hide it.
  keep: boolean
  // "unique", "rare"…: hiding moves the whole base, so the label names it.
  every?: string
  // The item's visibility with this change made (store.previewEdit).
  visibilityWith: (fix: Loot2Fix) => string | null
}

/**
 * The change Fix offers, only if it really turns the item the other way:
 * NeverSink's steps differ by more than their item lists (area level, stack
 * size, sockets…), and a rule with no item list (corrupted uniques…) takes
 * the item before its own step. Steps nearest to the item's own come first,
 * above it for Show (a bigger look), below it for Hide.
 */
export function loot2Fix (m: MatchResult | null, sections: Section2[], o: FixOptions): Loot2Fix | null {
  if (!m) return null
  const { sec, step } = stepOf(m, sections)
  if (!sec || !step) return null
  const hidden = m.visibility === 'Hide'
  if (!hidden && o.keep) return null
  const want = hidden ? 'Show' : 'Hide'
  const flips = (fix: Loot2Fix) => {
    const v = o.visibilityWith(fix)
    return v != null && (want === 'Hide' ? v === 'Hide' : v !== 'Hide')
  }
  // Only a base whose own step decided it can move on its own.
  if (o.base && homeStepIn(sec, o.base) === step) {
    const at = sec.steps.indexOf(step)
    const up = sec.steps.slice(0, at).reverse()
    const down = sec.steps.slice(at + 1)
    const label = hidden ? 'Show it' : (o.every ? `Hide every ${o.every} ${o.base}` : 'Hide it')
    for (const to of hidden ? [...up, ...down] : [...down, ...up]) {
      if (to.disabled || !canTakeItems(to) || (to.visibility === 'Hide') !== !hidden) continue
      const fix: Loot2Fix = { kind: 'move', label, type: sec.type, base: o.base, to: to.tier, toName: to.name }
      if (flips(fix)) return fix
    }
  }
  if (hidden && !step.disabled) {
    const fix: Loot2Fix = { kind: 'vis', label: `Show all of ${step.name}`, step, vis: 'Show' }
    if (flips(fix)) return fix
  }
  return null
}
