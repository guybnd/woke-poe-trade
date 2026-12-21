import { CLIENT_STRINGS as _$, STAT_BY_MATCH_STR_V2, STATS_ITERATOR } from '@/assets/data'
import type { StatMatcher, Stat, StatGroup } from '@/assets/data'
import type { ModifierType } from './modifiers'
import { ItemCategory, ARMOUR, WEAPON, HEIST_EQUIPMENT } from './meta'

// This file is a little messy and scary,
// but that's how stats translations are parsed :-D

const LOCALIZED_PAREN_LEFT = /^\s*(?:\(|（)/
const LOCALIZED_PAREN_RIGHT = /(?:\)|）)\s*$/

export interface ParsedStat {
  readonly stat: Stat
  readonly translation: StatMatcher
  roll?: {
    unscalable: boolean
    generation?: 'legacy' | 'volatile' | 'reflecting'
    dp: boolean
    value: number
    min: number
    max: number
    /** woke: both numbers of a two-number line, in text order ("Adds # to #":
     * value is their average; a searchedNumber line: value is its percentage). */
    pair?: [number, number]
    /** woke: each number's own range, in text order, when the copy shows ranges. */
    ranges?: Array<{ min: number, max: number }>
  }
}

interface StatString {
  string: string
  unscalable: boolean
}

// woke: longest = try the longest run of lines first, so a stat worded
// over two lines wins over its first line's own stat: Andvarius's "#% increased
// Rarity of Items found\nYour other Modifiers to Rarity of Items found do not
// apply" is not the plain rarity stat. A mod's lines (Parser.ts) only; callers
// that read just the first yield keep the old order.
export function * linesToStatStrings (lines: string[], longest = false): Generator<StatString, string[], boolean> {
  const notParsedLines: string[] = []

  let reminderString = false

  outer:
  for (let start = 0; start < lines.length; start += 1) {
    if (lines[start].match(LOCALIZED_PAREN_LEFT)) {
      reminderString = true
    }
    if (reminderString && lines[start].match(LOCALIZED_PAREN_RIGHT)) {
      reminderString = false
      continue
    }
    if (reminderString) {
      continue
    }

    const last = lines.length - 1
    const ends: number[] = []
    if (longest) for (let end = last; end >= start; end -= 1) ends.push(end)
    else for (let end = start; end <= last; end += 1) ends.push(end)
    for (const end of ends) {
      const raw = lines.slice(start, end + 1).join('\n')
      // woke: the game breaks some long unique lines after a space ("Added
      // Physical \nDamage per 10 Blood Loss"), which the stat data doesn't have;
      // other data keeps one ("Allocates Shuriken "). The copy as it is first.
      // A wording broken after a space (Greentusk's "\n Hits do not...") is
      // matched without it, whichever side of the break the copy keeps it on.
      const trimmed = lines.slice(start, end + 1).map((line, i) => i ? line.trim() : line.trimEnd()).join('\n')
      for (const text of (trimmed === raw ? [raw] : [raw, trimmed])) {
        let str = text
        const unscalable = str.endsWith(_$.UNSCALABLE_VALUE)
        if (unscalable) {
          str = str.slice(0, -_$.UNSCALABLE_VALUE.length)
        }

        const isParsed: boolean = yield { string: str, unscalable }
        if (isParsed) {
          start += (end - start)
          continue outer
        }
      }
    }
    notParsedLines.push(lines[start])
  }
  return notParsedLines.filter(line => line.length)
}

const PLACEHOLDER_MAP = [
  // 0 # -> max 0 #
  [[]],
  // 1 # -> max 1 #
  [[0], []],
  // 2 # -> max 2 #
  [[0, 1], [0], [1], []],
  // 3 # -> max 3 #
  // woke: all three as # last ("Lose #% of current Runic Ward ... #% ... for # seconds")
  [[0, 1, 2], [1, 2], [0, 2], [0, 1], [2], [1], [0], []],
  // 4 # -> max 2 #, then all four (Facebreaker's "Has # to # Physical damage, # to # per Boss's Face Broken")
  [[0, 1, 2, 3], [1, 2, 3], [0, 2, 3], [0, 1, 3], [0, 1, 2], [2, 3], [1, 3], [1, 2], [0, 3], [0, 2], [0, 1], []]
]

function * _statPlaceholderGenerator (stat: string) {
  const matches: Array<{
    roll: number
    rollStr: string
    decimal: boolean
    bounds?: { min: number, max: number }
  }> = []
  const withPlaceholders = stat
    .replace(/\(\)/gm, '') // when GGG didn't provide advanced desc, like in "Passives in Radius of Wicked Ward() can be Allocated"
    // woke: 3.30 folds a long option list to "(...)": "Maximum number of
    // Summoned Golems(...) is Doubled". The plain text is then the stat's.
    .replace(/ ?\(\.\.\.\)/gm, '')
    .replace(/(?<value>(?<!\d|\))[+-]?\d+(?:\.\d+)?)(?:\((?<min>.[^)-]*)(?:-(?<max>[^)]+))?\))?/gm, (_, roll: string, min?: string, max?: string) => {
      if (min != null && max == null) {
        // example: Sextant "# uses remaining", legacy rolls
        max = min
      }

      const captured: typeof matches[number] = {
        roll: Number(roll),
        rollStr: roll,
        decimal: roll.includes('.') || min?.includes('.') || max?.includes('.') || false,
        bounds: { min: Number(min), max: Number(max) }
      }
      matches.push(captured)

      if (Number.isNaN(captured.bounds!.min) || Number.isNaN(captured.bounds!.max)) {
        captured.bounds = undefined
        return (min != null) ? `#(${min}-${max})` : '#'
      } else {
        return '#'
      }
    })

  if (matches.length < PLACEHOLDER_MAP.length) {
    for (const replacements of PLACEHOLDER_MAP[matches.length]) {
      let idx = -1
      const replaced = withPlaceholders.replace(/#/gm, () => {
        idx += 1
        return replacements.includes(idx)
          ? matches[idx].rollStr
          : '#'
      })

      yield {
        stat: replaced,
        values: matches
          .filter((_, idx) => !replacements.includes(idx)) as
            Array<Pick<typeof matches[number], 'roll' | 'bounds' | 'decimal'>>
      }
    }
  }

  // fallback to exact stat text, without any placeholders
  // N # -> max 0 #
  yield { stat, values: [] }
}

// woke: the advanced copy adds a choice stat's list range after the choice:
// Controlled Metamorphosis's "Only affects Passives in Medium Ring(Very
// Small-Massive)". Stats whose data has no advanced wording for it (the ring
// size, "Upgrades Radius to #") didn't read at all, so the jewel's size was
// missing from the price check. Without a match, read the line without the
// range, and keep it only when it is a choice (option) stat.
const OPTION_RANGE = / ?\([^()\d]+-[^()\d]+\)$/

export function tryParseTranslation (
  stat: StatString,
  modType: ModifierType,
  itemCategory: ItemCategory | undefined
): ParsedStat | undefined {
  const found = parseTranslation(stat, modType, itemCategory)
  if (found || !OPTION_RANGE.test(stat.string)) return found
  const bare = parseTranslation({ ...stat, string: stat.string.replace(OPTION_RANGE, '') }, modType, itemCategory)
  return bare?.stat.trade.option ? bare : undefined
}

function parseTranslation (
  stat: StatString,
  modType: ModifierType,
  itemCategory: ItemCategory | undefined
): ParsedStat | undefined {
  const folded = stat.string.includes(FOLDED)
  for (const combination of _statPlaceholderGenerator(stat.string)) {
    const found = (folded && findFolded(combination.stat, modType)) || findAndResolveTranslation({
      matchStr: combination.stat,
      modType: modType,
      itemCategory: itemCategory,
      roll: (combination.values.length === 1) ? combination.values[0].roll : undefined
    })
    const ids = found?.stat.trade.ids
    // woke: PoE 2 lists a relic's mods under their own "sanctum" ids only.
    if (!found || !ids || !(modType in ids || (ids.sanctum && itemCategory === ItemCategory.SanctumRelic))) {
      continue
    }

    // Modifiers must be upgraded to the new values with a Divine Orb
    let legacyStatRolls = false

    if (found.matcher.negate) {
      for (const stat of combination.values) {
        stat.roll *= -1
        if (stat.bounds) {
          stat.bounds.min *= -1
          stat.bounds.max *= -1
        }
      }
    }

    if (found.stat.ref === '# uses remaining') {
      const uses = combination.values[0]
      uses.bounds = {
        min: 1,
        max: uses.bounds?.max ?? uses.roll
      }
    }

    for (const stat of combination.values) {
      if (!stat.bounds) continue

      if (stat.bounds.min > stat.bounds.max) {
        // some stats granted by legacy Modifiers (not legacy rolls)
        // can have same stat translations as granted by new Modifiers
        // but swapped translation strings for positive and negative rolls
        stat.bounds = {
          max: stat.bounds.min,
          min: stat.bounds.max
        }
        // don't consider them as a legacy rolls
      }

      if (stat.roll > stat.bounds.max) {
        stat.bounds.max = stat.roll
        legacyStatRolls = true
      }
      if (stat.roll < stat.bounds.min) {
        stat.bounds.min = stat.roll
        legacyStatRolls = true
      }
    }

    if (!combination.values.length && found.matcher.value) {
      combination.values = [{
        roll: found.matcher.value,
        decimal: false,
        bounds: {
          min: found.matcher.value,
          max: found.matcher.value
        }
      }]
    }

    // woke: the number the trade site searches the line by (searchedNumber).
    const pct = searchedNumber(found.stat, found.matcher.string)
    const searched = (pct < 0 || combination.values.length < 2) ? combination.values : [combination.values[pct]]

    return {
      stat: found.stat,
      translation: found.matcher,
      roll: combination.values.length
        ? {
            unscalable: stat.unscalable,
            generation: (legacyStatRolls) ? 'legacy' : undefined,
            dp: found.stat.dp || searched.some(stat => stat.decimal),
            value: getRollOrMinmaxAvg(searched.map(stat => stat.roll)),
            min: getRollOrMinmaxAvg(searched.map(stat => stat.bounds?.min ?? stat.roll)),
            max: getRollOrMinmaxAvg(searched.map(stat => stat.bounds?.max ?? stat.roll)),
            pair: (combination.values.length === 2)
              ? [combination.values[0].roll, combination.values[1].roll]
              : undefined,
            ranges: combination.values.every(v => v.bounds)
              ? combination.values.map(v => ({ min: v.bounds!.min, max: v.bounds!.max }))
              : undefined
          }
        : undefined
    }
  }
}

// woke: two-number lines the trade site searches by their percentage, not
// their average: the Foulborn Kitava's Thirst's "50% chance ... at least 200
// Life" searched 125 and found nothing. Checked one by one on the live trade
// API (2026-11-22), as it isn't a rule: Death's Oath's "450 Chaos Damage per
// second for 3 seconds" and the idols' "100% chance for up to 5 Rare Monsters
// to be Possessed" are stored as the average. Kitava's Thirst (Mana, Life),
// Tinkerskin's Phasing, Deerstalker's Movement Speed. The percentage comes
// first in English, not in ko and cmn-Hant. Returns its index among the
// line's numbers, or -1. Picked by the English ref, which every language's
// data keeps; test/woke/trigger-mod-rolls.test.ts checks that this finds
// exactly those four and fails on a new stat of this shape until it's checked.
export function searchedNumber (stat: Stat, text: string): number {
  return /Upfront|Trap/.test(stat.ref)
    ? text.split('#').slice(1).findIndex(s => s[0] === '%')
    : -1
}

export function getRollOrMinmaxAvg (values: number[]): number {
  if (values.length === 2) {
    return (values[0] + values[1]) / 2
  } else {
    return values[0]
  }
}

const FOLDED = '(...)'

// woke: a line whose option list 3.30 folded to "(...)" is a stat with an
// advanced form, found by that form's plain text. Another stat can own the
// same plain text ("Socketed Gems are Supported by Level 20 Added Chaos
// Damage" is both a fixed support and a random support's plain form), and the
// matcher index gives that one, so look for the advanced owner first.
// Only a stat with a trade id for the mod's kind counts; otherwise the normal
// lookup runs.
function findFolded (matchStr: string, modType: ModifierType): { matcher: StatMatcher, stat: Stat } | undefined {
  // A piece of the text as it is written in the data file: no line break or
  // quote, which the file escapes.
  const key = matchStr.split(String.fromCharCode(10)).flatMap(line => line.split('"'))
    .reduce((a, b) => b.length > a.length ? b : a, '')
  if (!key) return undefined
  for (const stat of STATS_ITERATOR(key)) {
    if (!(modType in stat.trade.ids)) continue
    const matcher = stat.matchers.find(m => m.advanced && m.advanced !== m.string && m.string === matchStr)
    if (matcher) return { stat, matcher }
  }
  return undefined
}

interface FindResolveParams {
  matchStr: string
  modType: ModifierType
  itemCategory: ItemCategory | undefined
  roll: number | undefined
}

function findAndResolveTranslation (
  params: FindResolveParams
): { matcher: StatMatcher, stat: Stat } | undefined {
  const { matchStr } = params
  const statOrGroup = STAT_BY_MATCH_STR_V2(matchStr)
  if (!statOrGroup) return undefined

  let stat: Stat | undefined
  if (!('stats' in statOrGroup)) {
    stat = statOrGroup
  } else {
    stat = _resolveTranslation(statOrGroup, params)
  }

  if (stat) {
    const matcher = stat.matchers.find(m =>
      m.string === matchStr || m.advanced === matchStr)
    if (!matcher) return undefined
    return { stat, matcher }
  }
  return undefined
}

export function _resolveTranslation (
  statGroup: StatGroup,
  params: FindResolveParams
): Stat | undefined {
  const { resolve, stats } = statGroup
  const { matchStr, modType, itemCategory, roll } = params
  if (resolve.strat === 'select') {
    // give priority to exact match
    let idx = resolve.test.findIndex(expected => expected !== null &&
      testItemCategory(itemCategory ?? null, expected))
    // fallback to any match (if it exists at all)
    if (idx === -1) idx = resolve.test.indexOf(null)
    return (idx !== -1) ? stats[idx] : undefined
  }

  const onTradeStats = stats.filter(stat => (modType in stat.trade.ids))
  if (onTradeStats.length === 1) return onTradeStats[0]

  if (resolve.strat === 'trivial-merge') {
    const withMatchStr = (matchStr.length)
      ? onTradeStats.filter(stat =>
          stat.matchers.some(m => m.string === matchStr || m.advanced === matchStr))
      : onTradeStats
    if (!withMatchStr.length) return undefined
    const merged = withMatchStr[0]
    for (const stat of withMatchStr) {
      if (merged === stat) continue
      _mergeTradeIdsInto(merged, stat)
    }
    return merged
  } else if (resolve.strat === 'percent-merge') {
    const pctStat = stats[resolve.kind.indexOf('percent')]
    const matcher = pctStat.matchers.find(m =>
      m.string === matchStr || m.advanced === matchStr)
    const roll100 = (matcher !== undefined && matcher.value === 100)
    if (roll100) {
      const otherStat = stats[resolve.kind.indexOf('value')]
      const flag = (otherStat.matchers.length === 1 && !otherStat.matchers[0].string.includes('#'))
      _mergeTradeIdsInto(pctStat, otherStat, flag ? '{empty_if_100}' : '{div_by_100}')
      return pctStat
    }
    return stats.find(stat =>
      stat.matchers.some(m => m.string === matchStr || m.advanced === matchStr))
  } else if (resolve.strat === 'flag-merge') {
    if (roll === undefined) return undefined
    const valStat = stats[resolve.kind.indexOf('value')]
    const flagStat = stats[resolve.kind.indexOf('flag')]
    const flagRoll = flagStat.matchers[0].value!
    if (roll === flagRoll) {
      _mergeTradeIdsInto(valStat, flagStat, '{empty}')
    }
    return valStat
  }
  return undefined
}

function _mergeTradeIdsInto (dest: Stat, source: Stat, prefix?: string) {
  for (const modType in source.trade.ids) {
    let tradeId = source.trade.ids[modType][0]
    if (prefix) tradeId = prefix + tradeId
    if (modType in dest.trade.ids) {
      if (!dest.trade.ids[modType].includes(tradeId)) {
        dest.trade.ids[modType].push(tradeId)
      }
    } else {
      dest.trade.ids[modType] = [tradeId]
    }
  }
}

export function testItemCategory (actual: ItemCategory | null, expected: string): boolean {
  if (actual === null) return false

  switch (expected) {
    case 'WEAPON':
      return WEAPON.has(actual)
    case 'ARMOUR':
      return ARMOUR.has(actual)
    case 'HEIST_EQUIPMENT':
      return HEIST_EQUIPMENT.has(actual)
    default:
      return expected === actual
  }
}
