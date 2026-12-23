// Mirrored Tablets: which reflections a tablet is bought for.
import { stat } from '@/assets/data'
import type { StatFilter } from '../interfaces'

/** Ticked from the start. */
const WANTED = [
  stat('Reflection of Kalandra (Difficulty #)'),
  stat('Reflection of the Sun (Difficulty #)'),
  stat('Reflection of Paradise (Difficulty #)'),
  stat('Reflection of Angling (Difficulty #)')
]
/** Worth the same at any difficulty. */
const ANY_DIFFICULTY = [stat('Reflection of Delirium (Difficulty #)')]
/** Listed for the player to tick. */
const KNOWN = [
  ...WANTED,
  ...ANY_DIFFICULTY,
  stat('Reflection of the Breachlord (Difficulty #)'),
  stat('Reflection of Tyranny (Difficulty #)'),
  stat('Reflection of the Trove (Difficulty #)'),
  stat('Reflection of Thralldom (Difficulty #)'),
  stat('Reflection of Phaaryl (Difficulty #)'),
  stat('Reflection of Perverted Faith (Difficulty #)'),
  stat('Reflection of Experimentation (Difficulty #)'),
  stat('Reflection of the Monolith (Difficulty #)'),
  stat('Reflection of the Nightmare (Difficulty #)'),
  stat('Reflection of Azurite (Difficulty #)')
]
/** Any other reflection is left out below this, and folded away from it up. */
const HARD = 8

export function applyRules (rows: StatFilter[]) {
  const kept = rows.filter(row => KNOWN.includes(row.statRef) || row.roll!.value >= HARD)
  for (const row of kept) {
    if (!KNOWN.includes(row.statRef)) row.hidden = 'low_tier_reflection'
    if (ANY_DIFFICULTY.includes(row.statRef)) row.roll = undefined
    if (WANTED.includes(row.statRef)) row.disabled = false
  }
  rows.splice(0, rows.length, ...kept)
}
