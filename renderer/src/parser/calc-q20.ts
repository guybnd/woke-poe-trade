// A defence or damage number on an item is (base + flat mods) x (1 + increases)
// x (1 + quality). These take one apart and put it together again.
import { stat, isPoe2Data } from '@/assets/data'
import type { ParsedItem } from './ParsedItem'
import { statSourcesTotal, type StatRoll, type StatSource } from './modifiers'

/** The mods inside a property's number, by ref. */
interface PropStats { flat: string[], incr: string[] }

export const QUALITY_STATS = {
  ARMOUR: {
    flat: [stat('+# to Armour')],
    incr: [
      stat('#% increased Armour'),
      stat('#% increased Armour and Energy Shield'),
      stat('#% increased Armour and Evasion'),
      stat('#% increased Armour, Evasion and Energy Shield')
    ]
  },
  EVASION: {
    flat: [stat('+# to Evasion Rating')],
    incr: [
      stat('#% increased Evasion Rating'),
      stat('#% increased Armour and Evasion'),
      stat('#% increased Evasion and Energy Shield'),
      stat('#% increased Armour, Evasion and Energy Shield')
    ]
  },
  ENERGY_SHIELD: {
    flat: [stat('+# to maximum Energy Shield')],
    incr: [
      stat('#% increased Energy Shield'),
      stat('#% increased Armour and Energy Shield'),
      stat('#% increased Evasion and Energy Shield'),
      stat('#% increased Armour, Evasion and Energy Shield')
    ]
  },
  WARD: {
    flat: [stat('+# to Ward')],
    incr: [stat('#% increased Ward')]
  },
  PHYSICAL_DAMAGE: {
    flat: [stat('Adds # to # Physical Damage')],
    incr: [stat('#% increased Physical Damage')]
  }
}

export const QUALITY_CHANGING_ENCHANT = [
  stat('Quality does not increase Defences'),
  stat('Quality does not increase Physical Damage')
]

const qualityDoesNothing = (item: ParsedItem) =>
  item.statsByType.some(calc => QUALITY_CHANGING_ENCHANT.includes(calc.stat.ref))

/** The quality that is in the item's own numbers. */
export function getPropQuality (item: ParsedItem): number {
  return qualityDoesNothing(item) ? 0 : item.quality ?? 0
}

/** The quality the trade site counts: 20%, or more if the item has it, mirrored items too. */
export function getTradeMaxQuality (item: ParsedItem): number {
  return qualityDoesNothing(item) ? 0 : Math.max(20, item.quality ?? 0)
}

/** PoE 2's refs have no leading "+": "# to Armour". */
export function hasRef (refs: string[], ref: string): boolean {
  return refs.includes(ref) || (isPoe2Data() && refs.includes('+' + ref))
}

const compose = (flat: number, incr: number, quality = 0) => flat * (1 + incr / 100) * (1 + quality / 100)
// Not a number when an increase or quality of -100% wiped the base out.
const takeApart = (total: number, incr: number, quality = 0) => total / (1 + quality / 100) / (1 + incr / 100)

const NUMBERS = /\d+(?:\.\d+)?/g

function modsIn (stats: PropStats, item: ParsedItem) {
  const flat: StatRoll = { value: 0, min: 0, max: 0 }
  const incr: StatRoll = { value: 0, min: 0, max: 0 }
  const sources: StatSource[] = []
  const sideOf = (ref: string) => hasRef(stats.flat, ref) ? flat : hasRef(stats.incr, ref) ? incr : undefined
  const add = (side: StatRoll, roll: StatRoll) => {
    side.value += roll.value
    side.min += roll.min
    side.max += roll.max
  }

  for (const calc of item.statsByType) {
    const side = sideOf(calc.stat.ref)
    const roll = side && statSourcesTotal(calc.sources)
    if (!roll) continue
    add(side, roll)
    sources.push(...calc.sources)
  }
  // A PoE 2 rune or soul core's line ("54% increased Armour, Evasion and
  // Energy Shield (rune)") is in the number too; it doesn't roll.
  for (const line of item.runeMods ?? []) {
    const numbers = (line.match(NUMBERS) ?? []).map(Number)
    const side = numbers.length ? sideOf(line.replace(NUMBERS, '#').replace(/^\+/, '')) : undefined
    if (!side) continue
    const value = numbers.reduce((a, b) => a + b, 0) / numbers.length
    add(side, { value, min: value, max: value })
  }
  return { flat, incr, sources }
}

/** The base's own part of a property's total (PoE 2 picks between bases by it). */
export function propBase (total: number, stats: PropStats, item: ParsedItem): number {
  const { flat, incr } = modsIn(stats, item)
  return takeApart(total, incr.value, getPropQuality(item)) - flat.value
}

const uncounted = (sources: StatSource[]) => sources.map(source => ({ ...source, contributes: undefined }))

/** The property at the quality the trade site counts, and what it could be with other rolls. */
export function propAt20Quality (
  total: number, stats: PropStats, bounds: [min: number, max: number] | undefined, item: ParsedItem
): { roll: StatRoll, sources: StatSource[] } {
  const { flat, incr, sources } = modsIn(stats, item)
  const base = propBase(total, stats, item)
  const [low, high] = bounds ?? [base, base]
  const quality = getTradeMaxQuality(item)
  return {
    roll: Number.isNaN(base)
      ? { value: 0, min: 0, max: 0 }
      : {
          value: compose(base + flat.value, incr.value, quality),
          min: compose(low + flat.min, incr.min, quality),
          max: compose(high + flat.max, incr.max, quality)
        },
    sources: uncounted(sources)
  }
}

/** What a property quality doesn't change could be with other rolls, and what each mod gives. */
export function calcPropBounds (
  total: number, stats: PropStats, item: ParsedItem
): { roll: StatRoll, sources: StatSource[] } {
  const { flat, incr, sources } = modsIn(stats, item)
  const base = takeApart(total, incr.value) - flat.value
  const roll = {
    value: compose(base + flat.value, incr.value),
    min: compose(base + flat.min, incr.min),
    max: compose(base + flat.max, incr.max)
  }
  // With both kinds at work, one mod's part depends on the others'.
  if (stats.flat.length && stats.incr.length) return { roll, sources: uncounted(sources) }
  if (!stats.incr.length) return { roll, sources }
  const share = (percent: number) => base * percent / 100
  return {
    roll,
    sources: sources.map(source => ({
      ...source,
      contributes: {
        value: share(source.contributes!.value),
        min: share(source.contributes!.min),
        max: share(source.contributes!.max)
      }
    }))
  }
}

/** How good the base's own roll is, from 0 to 100. */
export function calcPropPercentile (
  total: number, [min, max]: [min: number, max: number], stats: PropStats, item: ParsedItem
): number {
  const percent = Math.round((propBase(total, stats, item) - min) / (max - min) * 100)
  return Math.min(Math.max(percent, 0), 100)
}
