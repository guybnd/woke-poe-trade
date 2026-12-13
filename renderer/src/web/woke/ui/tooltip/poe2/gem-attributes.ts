// A PoE 2 gem's Str/Dex/Int requirement at a character level, from how its
// requirement splits (gem-levels.json `attributes`, the game files' SkillGems
// *RequirementPercent). The game works the numbers out in code: round(level *
// a + b) for the split's share, none under 8. The a and b here match every
// level 1 to 20 of every gem the wiki lists with the same split (7,222
// numbers on 13 Dec 2026; the gems it disagrees on are ones 1.0 changed).
// A split not listed (no gem with levels has one) gives no requirement.
export const ATTRIBUTE_FIT: Record<number, [number, number]> = {
  100: [1.7, 4],
  75: [1.31, 4.1],
  50: [0.91, 4],
  25: [0.48, 4.4]
}

export const ATTRIBUTE_NAMES = ['Str', 'Dex', 'Int'] as const

export function attributeAt (level: number, percent: number): number {
  const fit = ATTRIBUTE_FIT[percent]
  if (!fit || !level) return 0
  const n = Math.round(level * fit[0] + fit[1])
  return n < 8 ? 0 : n
}

/** Each attribute the gem needs at this character level, Str, Dex, Int order. */
export function gemAttributes (level: number, split: readonly number[] | undefined): Array<{ name: typeof ATTRIBUTE_NAMES[number], value: number }> {
  if (!split) return []
  return split.flatMap((p, k) => {
    const value = attributeAt(level, p)
    return value ? [{ name: ATTRIBUTE_NAMES[k], value }] : []
  })
}
