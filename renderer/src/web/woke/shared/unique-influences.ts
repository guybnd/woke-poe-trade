// Uniques that always drop influenced, and with which influences (any of their
// variants). The app's item data doesn't say, so this comes from poewiki's
// items table (influences HOLDS ..., rarity unique, in game), checked 2026-11-29.
// An unidentified unique's copied text shows its influence ("Shaper Item"),
// which narrows the uniques on its base: an unid Prismatic Jewel with
// "Shaper Item" is Sublime Vision, not The Anima Stone.
import { ItemInfluence } from '@/parser/ParsedItem'

const { Shaper: S, Elder: E, Crusader: C, Hunter: H, Redeemer: R, Warlord: W } = ItemInfluence

export const UNIQUE_INFLUENCES: ReadonlyMap<string, readonly ItemInfluence[]> = new Map([
  ['Blasphemer\'s Grasp', [E]],
  ['Call of the Void', [S, E]],
  ['Cyclopean Coil', [E]],
  ['Disintegrator', [S, E]],
  ['Echoes of Creation', [S]],
  ['Entropic Devastation', [S]],
  ['Hopeshredder', [E]],
  ['Impresence', [S, E]],
  ['Indigon', [S, E]],
  ['Mark of the Elder', [E]],
  ['Mark of the Shaper', [S]],
  ['Nebuloch', [E]],
  ['Replica Eternity Shroud', [S, E]],
  ['Replica Voidwalker', [S]],
  ['Shaper\'s Touch', [S]],
  ['Shimmeron', [E]],
  ['Solstice Vigil', [S]],
  ['Soul Ascension', [E]],
  ['Starforge', [S]],
  ['Sublime Vision', [S]],
  ['The Devourer of Minds', [E]],
  ['The Eternity Shroud', [S, E]],
  ['The Tides of Time', [S]],
  ['The Unblinking Eye', [S]],
  ['Venarius\' Astrolabe', [S, E, C, R, H, W]],
  ['Voidfletcher', [S, E]],
  ['Voidforge', [S, E]],
  ['Voidwalker', [S]]
])

/**
 * The candidates an unidentified unique with these influences can be. With
 * influences: only uniques that carry all of them. Without: every candidate
 * (an unid copy may not show influence, so none is ruled out). When nothing
 * fits (data out of date), all of them.
 */
export function narrowByInfluence<T extends { refName: string }> (candidates: T[], influences: readonly ItemInfluence[]): T[] {
  if (!influences.length) return candidates
  const fit = candidates.filter(c => {
    const has = UNIQUE_INFLUENCES.get(c.refName)
    return has != null && influences.every(i => has.includes(i))
  })
  return fit.length ? fit : candidates
}
