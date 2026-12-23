// A Loot tab row's tick box and Always show pin (Guy's pin, 2026-12-15,
// WOKEPOET-1004), as edits of its ItemEdit. null: no edit left.
import type { ItemEdit } from './currency-settings'

const orNull = (e: ItemEdit): ItemEdit | null => Object.keys(e).length ? e : null
// The edit without these keys.
const omit = (e: ItemEdit | undefined, ...keys: Array<keyof ItemEdit>): ItemEdit =>
  Object.fromEntries(Object.entries(e ?? {}).filter(([k]) => !keys.includes(k as keyof ItemEdit))) as ItemEdit

// Pinned: every stack shows, at least Small (the editor's stack of 1). An
// unticked row isn't, whatever it kept (saved before unticking dropped it).
export const pinnedOf = (e: ItemEdit | undefined): boolean => e?.supply === 1 && e.step !== 0
// The edit without the row's own Off (unticked): what decides it once ticked.
export function withoutOff (e: ItemEdit | undefined): ItemEdit | undefined {
  return e?.step === 0 ? omit(e, 'step') : e
}

// The pin on or off. Pinning a row you'd unticked shows it again: its Off
// goes (a step of its own stays), and so does its own By price estimate.
export function pinEdit (e: ItemEdit | undefined): ItemEdit | null {
  const keep = omit(e, 'supply', ...(e?.step === 0 ? ['step' as const] : []))
  return pinnedOf(e) ? orNull(keep) : { ...omit(keep, 'priced'), supply: 1 }
}

// The row's tick: unticked hides it (its own Off), ticked again it follows
// its section. Unticking a pinned row drops the pin too: a hidden row that
// says "always" and has no pin to take off made no sense (the Off wins in
// the filter, so every stack hid).
export function tickEdit (e: ItemEdit | undefined): ItemEdit | null {
  if (e?.step === 0) return orNull(omit(e, 'step'))
  return { ...(e?.supply === 1 ? omit(e, 'supply') : e), step: 0 }
}

// The pin is offered unless a step of its own or a set step decides the row
// (unticked rows too: the pin shows them again). `fixed`: the row has a set
// step once ticked (fixedOf with withoutOff's edit).
export function pinnable (e: ItemEdit | undefined, opts: { gold: boolean, fixed: boolean }): boolean {
  return !opts.gold && (e?.step == null || e.step === 0) && !opts.fixed
}

// The row's one state spot (Guy's pick, 2026-12-19, WOKEPOET-1093): the price
// decides, hidden by you, or always shown (pinned). A click steps to the next
// one: price -> hidden -> always -> price. A row the pin isn't offered on
// (gold, its own step, a set step) steps between its own look and hidden.
export type RowState = 'price' | 'hidden' | 'always'
export function rowState (e: ItemEdit | undefined): RowState {
  return e?.step === 0 ? 'hidden' : pinnedOf(e) ? 'always' : 'price'
}
export function cycleEdit (e: ItemEdit | undefined, canPin: boolean): ItemEdit | null {
  const s = rowState(e)
  if (s === 'price') return tickEdit(e)
  if (s === 'hidden') return canPin ? pinEdit(e) : tickEdit(e)
  return pinEdit(e)
}
