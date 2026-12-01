// The price check's loot filter chip in PoE 2 (Loot2VerdictChip.vue): which
// step of your PoE 2 filter takes the checked item, whether it hides it, and
// the one-click change its Fix menu offers.
import type { MatchResult } from '../match'
import type { Section2, Step2 } from './sections'
import { canTakeItems, homeStepIn } from './store'

// What Fix changes. A move takes only this item's base to another step of its
// group; a step change shows a whole step, so its label says so.
export type Loot2Fix =
  | { kind: 'move', label: string, type: string, base: string, to: string, toName: string }
  | { kind: 'vis', label: string, step: Step2, vis: 'Show' }

export interface Loot2Verdict {
  tone: 'bad' | 'dim' | 'quiet'
  icon: string
  label: string
  title: string
  // The step that decides it, for Go to rule.
  step?: Step2
  fix?: Loot2Fix
}

const shows = (s: Step2) => s.visibility !== 'Hide' && !s.disabled

// The nearest step that can take items and shows (or hides) them: above the
// item's step first when showing (a better look), below first when hiding.
function nearest (sec: Section2, from: Step2, want: (s: Step2) => boolean, above: boolean): Step2 | null {
  const at = sec.steps.indexOf(from)
  const ok = (s: Step2 | undefined): s is Step2 => s != null && s !== from && !s.disabled && canTakeItems(s) && want(s)
  const up = sec.steps.slice(0, Math.max(at, 0)).reverse()
  const down = sec.steps.slice(at + 1)
  for (const s of above ? [...up, ...down] : [...down, ...up]) if (ok(s)) return s
  return null
}

export function loot2Verdict (m: MatchResult | null, sections: Section2[], valuable: boolean, base?: string | null, keep = valuable): Loot2Verdict | null {
  if (!m) return null
  const b = m.final?.block
  const sec = b?.type ? sections.find(s => s.type === b.type) : undefined
  const step = sec?.steps.find(st => st.tier === b!.tier)
  const where = sec && step ? `${sec.name} › ${step.name}` : 'a rule of its own'
  // Only a base its group lists by name can move on its own.
  const movable = sec && step && base && homeStepIn(sec, base) ? base : null
  if (m.visibility === 'Hide') {
    let fix: Loot2Fix | undefined
    if (sec && step) {
      const to = movable ? nearest(sec, step, shows, true) : null
      if (to && movable) fix = { kind: 'move', label: 'Show it', type: sec.type, base: movable, to: to.tier, toName: to.name }
      else if (!step.disabled) fix = { kind: 'vis', label: `Show all of ${step.name}`, step, vis: 'Show' }
    }
    return { tone: valuable ? 'bad' : 'dim', icon: 'fas fa-eye-slash', label: 'Your filter hides this', title: `Hidden by ${where}.`, step, fix }
  }
  // Shown: only an icon, to find its step or hide it. Never a hide on an
  // item worth keeping: one click there would throw something valuable away.
  if (!step || !sec) return null
  const to = movable && !keep ? nearest(sec, step, s => s.visibility === 'Hide', false) : null
  const fix: Loot2Fix | undefined = to && movable ? { kind: 'move', label: 'Hide it', type: sec.type, base: movable, to: to.tier, toName: to.name } : undefined
  return { tone: 'quiet', icon: 'fas fa-filter', label: '', title: `Your filter shows this: ${where}.`, step, fix }
}
