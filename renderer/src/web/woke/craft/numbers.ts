// The item's numbers: damage or defences with its mods, runes and quality now,
// and the totals a Divine Orb moves. Pure, both games.
import { defenceWith, type DefenceBase, type Defences } from './defence'
import { lineTotals } from './divine'
import type { Rune } from './poe2/runes'
import { transformLine, type SimItem } from './sim'
import { cleanLine, weaponWith, type WeaponBase } from './weapon'

/** What a base brings beyond its mods; at most one of the two. */
export interface BaseNumbers { weapon: WeaponBase | null, defence: DefenceBase | null }

/** The item's own mod lines, without ranges and markers. */
export const modLines = (i: SimItem) => i.mods.filter(m => !m.unrevealed).flatMap(m => m.lines.map(cleanLine))

/** What its runes turn into what ("Fire" -> "Lightning"); undefined when none does. */
export function transformOf (names: readonly string[], runes: readonly Rune[]): Record<string, string> | undefined {
  const t = Object.assign({}, ...names.map(n => runes.find(r => r.name === n)?.effect.transform)) as Record<string, string>
  return Object.keys(t).length ? t : undefined
}

/** Every line that counts on the item, `more` as if they were on it too. */
export const statLines = (i: SimItem, runes: readonly Rune[], more: { transform?: Record<string, string>, lines?: string[] } = {}): string[] => {
  const t = { ...transformOf(i.runes, runes), ...more.transform }
  return [
    ...modLines(i).map(l => transformLine(l, t)),
    ...i.runeLines,
    // A corruption's enchantments (PoE 2).
    ...[i.enchant, i.enchant2].filter((l): l is string => !!l).flatMap(l => l.split('\n').map(cleanLine)),
    ...i.runes.flatMap(name => runes.find(r => r.name === name)?.lines ?? []),
    ...more.lines ?? []
  ]
}

/** Damage or defences with these lines, at the item's quality now (a Vaal Orb can
 *  raise it), and with its own implicits where Craft changed them. */
export const numbersOf = (i: SimItem, b: BaseNumbers, lines: string[]) => {
  const now = { quality: i.quality, ...(i.implicits ? { fixed: i.implicits.map(cleanLine) } : {}) }
  return {
    weapon: b.weapon && weaponWith({ ...b.weapon, ...now }, lines),
    defence: b.defence && defenceWith({ ...b.defence, ...now }, lines)
  }
}

/** The base item's own numbers, no mods and no quality: shown before the total (Guy, 17 Dec). */
export const bareNumbers = (b: BaseNumbers) => ({
  weapon: b.weapon && weaponWith({ ...b.weapon, quality: 0, fixed: [] }, []),
  defence: b.defence && defenceWith({ ...b.defence, quality: 0, fixed: [] }, [])
})

const LABEL: Record<keyof Defences, string> = { ar: 'Armour', ev: 'Evasion', es: 'Energy Shield' }
/** The totals the Divine view follows. */
export function totalsOf (i: SimItem, b: BaseNumbers, runes: readonly Rune[]): Array<{ key: string, label: string, value: number }> {
  const lines = statLines(i, runes)
  const { weapon: w, defence: d } = numbersOf(i, b, lines)
  const out = [
    ...(w ? [{ key: 'pdps', label: 'Physical DPS', value: w.pdps }, { key: 'edps', label: 'Elemental DPS', value: w.edps + w.cdps }, { key: 'dps', label: 'Total DPS', value: w.dps }] : []),
    ...(d ? b.defence!.has.map(k => ({ key: k, label: LABEL[k], value: d[k] })) : [])
  ]
  return [...out.filter(x => x.value), ...lineTotals(lines)]
}
