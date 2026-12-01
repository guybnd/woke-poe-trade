// Shadow mode's judge: one item through NeverSink's PoE 2 filter and ours,
// and whether they disagree. Guy's pick (A): shown vs hidden counts, and so
// does how loud a shown item is (Big, Medium, Small); colours and sounds
// alone don't, since our looks were never meant to copy NeverSink's.
import type { FilterAction } from '../../parse'
import type { MatchResult } from '../../match'

export type Band = 'hidden' | 'small' | 'medium' | 'big'
export const BANDS: Band[] = ['hidden', 'small', 'medium', 'big']
export const BAND_NAMES: Record<Band, string> = { hidden: 'Hidden', small: 'Small', medium: 'Medium', big: 'Big' }

// How loud a shown item is: a lasting beam is Big; a sound, a minimap icon or
// a short beam is Medium; a plain label is Small.
export function bandOf (m: Pick<MatchResult, 'visibility' | 'actions'> | null): Band {
  if (!m) return 'small'
  if (m.visibility === 'Hide') return 'hidden'
  const has = (k: string) => m.actions.find((a: FilterAction) => a.key === k)
  const beam = has('PlayEffect')
  if (beam && !beam.args.includes('Temp') && beam.args[0] !== 'None') return 'big'
  const sound = has('PlayAlertSound') ?? has('PlayAlertSoundPositional') ?? has('CustomAlertSound')
  const icon = has('MinimapIcon')
  if (beam || (sound && sound.args[0] !== 'None') || (icon && icon.args[0] !== '-1')) return 'medium'
  return 'small'
}

export type DiffKind = 'oursHides' | 'oursShows' | 'louder' | 'quieter'
export const DIFF_NAMES: Record<DiffKind, string> = {
  oursHides: 'Ours hides',
  oursShows: 'Ours shows',
  louder: 'Ours louder',
  quieter: 'Ours quieter'
}

export interface Verdict2 {
  ns: Band
  own: Band
  // The rules that decided, as `type|tier` (null: no rule, the game's default).
  nsStep: string | null
  ownStep: string | null
  diff: DiffKind | null
}

const stepOf = (m: MatchResult | null) => {
  const b = m?.final?.block
  return b ? `${b.type ?? '?'}|${b.tier ?? '?'}` : null
}

export function judge2 (ns: MatchResult | null, own: MatchResult | null): Verdict2 {
  const a = bandOf(ns)
  const b = bandOf(own)
  let diff: DiffKind | null = null
  if (a !== b) {
    if (b === 'hidden') diff = 'oursHides'
    else if (a === 'hidden') diff = 'oursShows'
    else diff = BANDS.indexOf(b) > BANDS.indexOf(a) ? 'louder' : 'quieter'
  }
  return { ns: a, own: b, nsStep: stepOf(ns), ownStep: stepOf(own), diff }
}
