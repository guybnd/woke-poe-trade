import type { XpState } from './route-parse'

// PoE 1's XP chip beside your level (pick C4): the one thing that matters.
// In the penalty, the XP you get; at the edge, how far you are from the area;
// otherwise "Full XP". The full sentence stays in the hover.
export function xpChipText (x: Pick<XpState, 'band' | 'diff' | 'multiplier'>): string {
  if (x.band === 'penalty') return `${Math.round(x.multiplier * 100)}% XP`
  if (x.band === 'edge') {
    const sign = x.diff > 0 ? '+' : x.diff < 0 ? '−' : '±'
    return `${sign}${Math.abs(x.diff)}`
  }
  return 'Full XP'
}
