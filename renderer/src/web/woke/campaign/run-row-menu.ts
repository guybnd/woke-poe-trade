// Past runs rows (Run timer › Runs, pick t5 A): the PB seal, the race flag,
// and the menu the hover ⋯ and right-click open. Remove lives in that menu
// instead of an × on every row. Same in PoE 1 and PoE 2: `timeline` is
// whether this game's runs have timelines.
import type { MenuEntry } from '../ui/layer'

export type RunRowMark = 'pb' | 'racing' | null

// The PB wins over racing: racing the PB is the default, not worth a flag.
export function runRowMark (id: number, pbId: number | null | undefined, racingId: number | null | undefined): RunRowMark {
  if (pbId != null && id === pbId) return 'pb'
  if (racingId != null && id === racingId) return 'racing'
  return null
}

export interface RunRowMenuState {
  timeline: boolean
  complete: boolean
  racing: boolean
}
export interface RunRowMenuHandlers {
  open: () => void
  race: () => void
  remove: () => void
}

export function runRowMenu (s: RunRowMenuState, on: RunRowMenuHandlers): MenuEntry[] {
  const items: MenuEntry[] = []
  if (s.timeline) items.push({ label: 'Open its timeline', icon: 'fas fa-route', action: on.open })
  if (s.complete && !s.racing) items.push({ label: 'Race this run', icon: 'fas fa-flag-checkered', action: on.race })
  items.push({ label: 'Remove', icon: 'fas fa-trash', danger: true, title: 'You can undo.', action: on.remove })
  return items
}

// What a row's mouse gestures do, for its themed tip (data-tip-acts).
export function runRowActs (s: RunRowMenuState): string {
  const click = s.timeline ? 'Timeline' : s.complete ? 'Race it' : ''
  return click ? `click:${click}|right:More` : 'right:More'
}
