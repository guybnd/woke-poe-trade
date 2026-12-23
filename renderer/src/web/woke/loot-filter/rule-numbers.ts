// The Rules tab's number fields (item level, passives...): in a group's rows
// and in the side panel, and what each writes.
import { computed } from 'vue'
import type { Ref } from 'vue'
import { toast } from '../ui/layer'
import { addEdit, nextEditId } from './edits'
import type { NumberBound } from './edits'
import type { TierNode } from './groups'
import { NUMBER_KEYS, numberChecks } from './numbers'
import type { NumberCheck } from './numbers'
import { firstLive } from './rule-rows'
import type { RulesCtx } from './rule-select'

export const BOUND_OPTIONS = [
  { value: 'min', label: 'at least' },
  { value: 'max', label: 'at most' },
  { value: 'exact', label: 'exactly' }
]
const boundLabel = (b: NumberBound) => BOUND_OPTIONS.find(o => o.value === b)!.label

// A lowest above the highest (or the other way) catches nothing: stop at the
// other end, and say why.
export function insideRange (checks: NumberCheck[], key: string, bound: NumberBound, value: number): { value: number, why?: string } {
  const lo = checks.find(c => c.key === key && c.bound === 'min')?.value
  const hi = checks.find(c => c.key === key && c.bound === 'max')?.value
  if (bound === 'min' && hi != null && value > hi) return { value: hi, why: `${NUMBER_KEYS[key].label} can't start above ${hi}, where this rule stops` }
  if (bound === 'max' && lo != null && value < lo) return { value: lo, why: `${NUMBER_KEYS[key].label} can't stop below ${lo}, where this rule starts` }
  return { value }
}

export function useRuleNumbers ({ store, config, sel, anchor }: RulesCtx, isSwitchGroup: Ref<boolean>) {
  const { selType, tier, lad, isOwnGroup } = sel

  // The group's rules differ by numbers (passives, item level): rows lead with them.
  // Your own rules and the safety net (woke->) hold copies and keep their words.
  const hasNumbers = computed(() => !isOwnGroup.value && !selType.value?.startsWith('woke->') && !isSwitchGroup.value && lad.value.rows.some(r => numberChecks(firstLive(r.tiers[0]).conditions).length > 0))

  // Your own rules and the safety net hold copies: those change with what made them.
  function numbersEditable (t: TierNode, orGroup = false): boolean {
    if (!selType.value || selType.value.startsWith('woke->')) return false
    return numberChecks(firstLive(t).conditions).length > 0 || (orGroup && hasNumbers.value)
  }

  // The side panel's number fields: NeverSink's rules (yours and the net hold
  // copies), not hide-only switches, and rules that check a number or whose
  // group does.
  const numberPanel = computed(() => Boolean(tier.value) && !isOwnGroup.value && !isSwitchGroup.value && numbersEditable(tier.value!, true))

  const addNumberOptions = computed(() => {
    const have = new Set(tier.value ? numberChecks(firstLive(tier.value).conditions).map(c => c.key) : [])
    return [{ value: '', label: '+ Check another number' }, ...Object.entries(NUMBER_KEYS).filter(([k]) => !have.has(k)).map(([value, s]) => ({ value, label: s.label }))]
  })

  function addNumber (t: TierNode, key: string) {
    const spec = NUMBER_KEYS[key]
    if (spec) setNumber(t, key, 'min', spec.min)
  }

  function changeBound (t: TierNode, key: string, from: NumberBound, value: number, to: NumberBound) {
    const type = selType.value
    if (from === to || !type) return
    const label = NUMBER_KEYS[key].label
    // Already has that bound: one rule can't say "at most" twice.
    if (numberChecks(firstLive(t).conditions).some(c => c.key === key && c.bound === to)) {
      toast(`${label} already has an "${boundLabel(to)}" here: change or remove that one`, { anchor: anchor() })
      return
    }
    const dropsRange = to === 'exact' && numberChecks(firstLive(t).conditions).filter(c => c.key === key).length > 1
    const undo = store.changeWithUndo(c => {
      c.edits = c.edits.filter(e => !(e.kind === 'number' && e.type === type && e.tier === t.tier && e.key === key && (e.bound === from || e.bound === to)))
      const src = (b: NumberBound) => store.sourceNumber(type, t.tier, key, b)
      if (src(from) != null) c.edits = addEdit(c.edits, { id: nextEditId(), kind: 'number', type, tier: t.tier, key, bound: from, value: null })
      if (src(to) !== value) c.edits = addEdit(c.edits, { id: nextEditId(), kind: 'number', type, tier: t.tier, key, bound: to, value })
    })
    toast(`${label}: ${boundLabel(to)} ${value}${dropsRange ? ', in place of the range' : ''}`, { anchor: anchor(), undo })
  }

  // Esc puts the field back and leaves it, without closing the editor.
  function resetField (e: Event, was: number) {
    const input = e.target as HTMLInputElement
    input.value = String(was)
    input.blur()
  }

  function onNumberField (t: TierNode, key: string, bound: NumberBound, was: number, e: Event) {
    const input = e.target as HTMLInputElement
    const spec = NUMBER_KEYS[key]
    const n = Math.round(Number(input.value))
    if (input.value.trim() === '' || !Number.isFinite(n)) { input.value = String(was); return }
    const v = Math.min(spec.max, Math.max(spec.min, n))
    input.value = String(v)
    setNumber(t, key, bound, v)
  }

  // Sets one number bound on a tier. Back to what NeverSink has is no edit.
  function setNumber (t: TierNode, key: string, bound: NumberBound, value: number | null) {
    const type = selType.value
    if (!type || type.startsWith('woke->')) return
    const checks = numberChecks(firstLive(t).conditions)
    const now = checks.find(c => c.key === key && c.bound === bound)?.value ?? null
    if (value != null) {
      const fit = insideRange(checks, key, bound, value)
      value = fit.value
      if (fit.why) toast(fit.why, { anchor: anchor() })
    }
    if (now === value) return
    const mine = config().edits.find(e => e.kind === 'number' && e.type === type && e.tier === t.tier && e.key === key && e.bound === bound)
    if (mine && store.sourceNumber(type, t.tier, key, bound) === value) store.removeEdit(mine.id)
    else store.edit({ kind: 'number', type, tier: t.tier, key, bound, value })
  }

  return { hasNumbers, numbersEditable, numberPanel, addNumberOptions, addNumber, changeBound, resetField, onNumberField, setNumber }
}
