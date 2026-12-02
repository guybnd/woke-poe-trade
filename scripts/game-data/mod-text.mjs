// A mod's stats as stat-text values: { stat id: [min, max] }, in the mod's own
// stat order.

/**
 * @param {Record<string, any>} mod a Mods row
 * @param {(key: number) => string} statId a Stats row key to its Id
 * @param {any[]} [buffTemplates] the BuffTemplates table: a mod that applies a
 *   buff (an Atonement Mask's Crushed) carries the buff's own stats too, which
 *   the game words through the buff, not as item lines; they are left out.
 * @returns {Record<string, [number, number]>}
 */
export function modValues (mod, statId, buffTemplates) {
  const buffStats = new Set(mod.BuffTemplate1 == null ? [] : buffTemplates?.[mod.BuffTemplate1]?.StatsKey ?? [])
  /** @type {Record<string, [number, number]>} */
  const out = {}
  for (let n = 1; n <= 8; n++) {
    const key = mod[`StatsKey${n}`]
    if (key == null || buffStats.has(key)) continue
    const id = statId(key)
    const [min, max] = [mod[`Stat${n}Min`] ?? 0, mod[`Stat${n}Max`] ?? 0]
    out[id] = [Math.min(min, max), Math.max(min, max)]
  }
  return out
}
