// C2: a short rising chime for a big hit.
import { playAlert } from '../shared/alert-sound'

export function playHitSound (onHeard?: () => void) {
  playAlert('big card', [660, 880, 1320].map((freq, i) => (
    { freq, type: 'triangle' as const, at: i * 0.09, gain: 0.12, rise: 0.02, fade: 0.35, end: 0.36 })), onHeard)
}
