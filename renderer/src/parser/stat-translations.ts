// Reads a mod's lines as the game data's stats: "+37(30-39)% to Fire
// Resistance" is the stat worded "+#% to Fire Resistance", rolled 37 of 30-39.
//
// A line can't be split into stat and numbers by looking at it: a number may be
// part of the wording ("... per 10 Strength"), and one stat may take several
// lines. So every way to read it is tried against the data's wordings, the most
// exact first.
import { CLIENT_STRINGS as _$, STAT_BY_MATCH_STR_V2, STATS_ITERATOR } from '@/assets/data'
import type { StatMatcher, Stat, StatGroup } from '@/assets/data'
import type { ModifierType } from './modifiers'
import { ItemCategory, ARMOUR, WEAPON, HEIST_EQUIPMENT } from './meta'

export interface ParsedStat {
  readonly stat: Stat
  /** The wording the line has. */
  readonly translation: StatMatcher
  roll?: {
    unscalable: boolean
    /** Outside what the mod rolls today: legacy, a corrupted unique's, a Reflecting Mist's. */
    generation?: 'legacy' | 'volatile' | 'reflecting'
    dp: boolean
    value: number
    min: number
    max: number
    /** Both numbers of a two-number line, in text order ("Adds # to #": value
     * is their average; a searchedNumber line: value is its percentage). */
    pair?: [number, number]
    /** Each number's own range, in text order, when the copy shows ranges. */
    ranges?: Array<{ min: number, max: number }>
  }
}

export interface StatString {
  string: string
  /** The line ends with "Unscalable Value": quality and the like don't raise it. */
  unscalable: boolean
}

type StatMatch = { matcher: StatMatcher, stat: Stat }
const worded = (text: string) => (m: StatMatcher) => m.string === text || m.advanced === text

// ---------------------------------------------------------------- lines

// A reminder in brackets, over one or more lines.
const REMINDER_START = /^\s*[(（]/
const REMINDER_END = /[)）]\s*$/

function withoutReminders (lines: string[]): Array<{ line: string, at: number }> {
  let inReminder = false
  return lines.map((line, at) => ({ line, at })).filter(({ line }) => {
    if (REMINDER_START.test(line)) inReminder = true
    if (!inReminder) return true
    if (REMINDER_END.test(line)) inReminder = false
    return false
  })
}

function statString (text: string): StatString {
  const unscalable = text.endsWith(_$.UNSCALABLE_VALUE)
  return { string: unscalable ? text.slice(0, -_$.UNSCALABLE_VALUE.length) : text, unscalable }
}

/** A mod's first line that isn't a reminder. */
export function firstStatString (lines: string[]): StatString | undefined {
  const first = withoutReminders(lines)[0]
  return first && statString(first.line)
}

/**
 * Goes through a mod's lines, handing `read` each run of them that may be one
 * stat until it says it read it. Returns the lines nothing was read from.
 *
 * The longest run is first, so a stat worded over two lines wins over its first
 * line's own: Andvarius's "#% increased Rarity of Items found\nYour other
 * Modifiers to Rarity of Items found do not apply" is not the plain rarity stat.
 */
export function readStatLines (lines: string[], read: (stat: StatString) => boolean): string[] {
  const unread: string[] = []
  let next = 0
  for (const { line, at } of withoutReminders(lines)) {
    if (at < next) continue
    next = at + 1
    let end = lines.length
    while (end > at && !readRun(lines.slice(at, end), read)) end -= 1
    if (end > at) next = end
    else if (line.length) unread.push(line)
  }
  return unread
}

function readRun (run: string[], read: (stat: StatString) => boolean): boolean {
  const asCopied = run.join('\n')
  // The game breaks some long lines after a space ("Added Physical \nDamage
  // per 10 Blood Loss"), which the data's wordings don't keep; others end in one
  // that the data has ("Allocates Shuriken "). The line as copied goes first.
  const tidy = run.map((line, i) => i ? line.trim() : line.trimEnd()).join('\n')
  return read(statString(asCopied)) || (tidy !== asCopied && read(statString(tidy)))
}

// ---------------------------------------------------------------- numbers

interface LineNumber {
  text: string
  roll: number
  decimal: boolean
  bounds?: { min: number, max: number }
}

// "12", "-5.5", "12(10-15)", "3(8)", and a choice's list "Level 2(Foo-Bar)". Not
// the digits right after a number or a bracket.
const NUMBER = /(?<![\d)])([+-]?\d+(?:\.\d+)?)(?:\((.[^)-]*)(?:-([^)]+))?\))?/g

/** The line as its wording and numbers: `between` has one piece more than `numbers`. */
function splitNumbers (line: string): { between: string[], numbers: LineNumber[] } {
  const text = line
    // An empty range, where the game had none to show: "Passives in Radius of Wicked Ward() can be Allocated".
    .replaceAll('()', '')
    // 3.30 folds a long option list: "Summoned Golems(...) is Doubled". What's left is the plain wording.
    .replace(/ ?\(\.\.\.\)/g, '')

  const between = ['']
  const numbers: LineNumber[] = []
  let at = 0
  for (const found of text.matchAll(NUMBER)) {
    const [whole, number, low, high = low] = found
    between[between.length - 1] += text.slice(at, found.index)
    at = found.index + whole.length
    const bounds = { min: Number(low), max: Number(high) }
    const ranged = !Number.isNaN(bounds.min) && !Number.isNaN(bounds.max)
    numbers.push({
      text: number,
      roll: Number(number),
      decimal: [number, low, high].some(part => part?.includes('.')),
      bounds: ranged ? bounds : undefined
    })
    // A range of words is part of the wording.
    between.push(ranged || low === undefined ? '' : `(${low}-${high})`)
  }
  between[between.length - 1] += text.slice(at)
  return { between, numbers }
}

const MOST_NUMBERS = 4

// Which of a line's numbers may be the stat's (its #), fewest first: the rest
// are words. No stat has three of four. Of two, the second is tried first.
function numberChoices (count: number): number[][] {
  const choices: number[][] = [[]]
  for (let at = 0; at < choices.length; at += 1) {
    for (let i = (choices[at].at(-1) ?? -1) + 1; i < count; i += 1) choices.push([...choices[at], i])
  }
  if (count === 2) return [[], [1], [0], [0, 1]]
  return choices.filter(c => count < 4 || c.length !== 3)
}
const CHOICES = Array.from({ length: MOST_NUMBERS + 1 }, (_, count) => numberChoices(count))

function * readings (line: string): Generator<{ wording: string, numbers: LineNumber[] }> {
  const { between, numbers } = splitNumbers(line)
  for (const choice of CHOICES[numbers.length] ?? []) {
    yield {
      wording: between.map((piece, i) => i === 0 ? piece : (choice.includes(i - 1) ? '#' : numbers[i - 1].text) + piece).join(''),
      numbers: choice.map(i => numbers[i])
    }
  }
  // A few wordings keep the minus outside the number: "-# seconds to Minion Revival timer".
  if (numbers.length === 1 && numbers[0].text.startsWith('-')) {
    const { text, roll, decimal, bounds } = numbers[0]
    yield {
      wording: `${between[0]}-#${between[1]}`,
      numbers: [{ text: text.slice(1), roll: -roll, decimal, bounds: bounds && { min: -bounds.max, max: -bounds.min } }]
    }
  }
  yield { wording: line, numbers: [] }
}

// ---------------------------------------------------------------- one stat

// The advanced copy adds a choice's whole list after it: Controlled
// Metamorphosis's "Only affects Passives in Medium Ring(Very Small-Massive)".
// The data has no such wording for some of them (the ring size, "Upgrades
// Radius to #"), so what doesn't read is tried without the list, and counts
// only when it is a choice.
const OPTION_LIST = / ?\([^()\d]+-[^()\d]+\)$/

export function tryParseTranslation (
  line: StatString, modType: ModifierType, itemCategory: ItemCategory | undefined
): ParsedStat | undefined {
  const found = readStat(line, modType, itemCategory)
  if (found || !OPTION_LIST.test(line.string)) return found
  const choice = readStat({ ...line, string: line.string.replace(OPTION_LIST, '') }, modType, itemCategory)
  return choice?.stat.trade.option ? choice : undefined
}

function readStat (
  line: StatString, modType: ModifierType, itemCategory: ItemCategory | undefined
): ParsedStat | undefined {
  const folded = line.string.includes(FOLDED)
  for (const { wording, numbers } of readings(line.string)) {
    const found = (folded && findFolded(wording, modType)) ||
      findStat({ matchStr: wording, modType, itemCategory, roll: numbers.length === 1 ? numbers[0].roll : undefined })
    if (!found) continue
    const { ids } = found.stat.trade
    // PoE 2 lists a relic's mods under their own "sanctum" ids only.
    if (!(modType in ids) && !(ids.sanctum && itemCategory === ItemCategory.SanctumRelic)) continue

    return { stat: found.stat, translation: found.matcher, roll: rollOf(found, numbers, line.unscalable) }
  }
  return undefined
}

function rollOf ({ stat, matcher }: StatMatch, numbers: LineNumber[], unscalable: boolean): ParsedStat['roll'] {
  // "#% reduced" is the stat's negative side.
  let sign = matcher.negate ? -1 : 1
  if (!numbers.length) {
    if (!matcher.value) return undefined
    // A wording that stands for a number, sign and all: "Curse Enemies with an additional Curse".
    sign = 1
    const { value } = matcher
    numbers = [{ text: '', roll: value, decimal: false, bounds: { min: value, max: value } }]
  }

  let legacy = false
  const rolls = numbers.map(({ roll, bounds, decimal }) => {
    const value = roll * sign
    if (stat.ref === '# uses remaining') bounds = { min: 1, max: bounds?.max ?? roll }
    if (!bounds) return { value, decimal }
    // Either end may come first: a negative side, or a legacy mod whose
    // wordings for the two signs were swapped since.
    const ends = [bounds.min * sign, bounds.max * sign]
    const min = Math.min(...ends)
    const max = Math.max(...ends)
    // A roll the mod can't have any more. Its range stretches to hold it.
    if (value < min || value > max) legacy = true
    return { value, decimal, range: { min: Math.min(min, value), max: Math.max(max, value) } }
  })

  // The number the trade site searches the line by.
  const percent = rolls.length > 1 ? searchedNumber(stat, matcher.string) : -1
  const searched = percent < 0 ? rolls : [rolls[percent]]
  return {
    unscalable,
    generation: legacy ? 'legacy' : undefined,
    dp: stat.dp || searched.some(r => r.decimal),
    value: getRollOrMinmaxAvg(searched.map(r => r.value)),
    min: getRollOrMinmaxAvg(searched.map(r => r.range?.min ?? r.value)),
    max: getRollOrMinmaxAvg(searched.map(r => r.range?.max ?? r.value)),
    pair: rolls.length === 2 ? [rolls[0].value, rolls[1].value] : undefined,
    ranges: rolls.every(r => r.range) ? rolls.map(r => r.range!) : undefined
  }
}

// Two-number lines the trade site searches by their percentage, not their
// average: the Foulborn Kitava's Thirst's "50% chance ... at least 200 Life"
// searched 125 and found nothing. Checked one by one on the live trade API
// (2026-11-22), as it isn't a rule: Death's Oath's "450 Chaos Damage per second
// for 3 seconds" and the idols' "100% chance for up to 5 Rare Monsters to be
// Possessed" are stored as the average. Kitava's Thirst (Mana, Life),
// Tinkerskin's Phasing, Deerstalker's Movement Speed. The percentage comes
// first in English, not in ko and cmn-Hant. Returns its index among the line's
// numbers, or -1. Picked by the English ref, which every language's data keeps;
// test/woke/trigger-mod-rolls.test.ts checks that this finds exactly those four
// and fails on a new stat of this shape until it's checked.
export function searchedNumber (stat: Stat, text: string): number {
  return /Upfront|Trap/.test(stat.ref)
    ? text.split('#').slice(1).findIndex(s => s[0] === '%')
    : -1
}

/** What a line's numbers count as: "Adds # to #" is its average, anything else its first. */
export function getRollOrMinmaxAvg (values: number[]): number {
  return values.length === 2 ? (values[0] + values[1]) / 2 : values[0]
}

// ---------------------------------------------------------------- the data

const FOLDED = '(...)'

// A line whose option list 3.30 folded to "(...)" is a stat with an advanced
// form, found by that form's plain text. Another stat can own the same plain
// text ("Socketed Gems are Supported by Level 20 Added Chaos Damage" is both a
// fixed support and a random support's plain form), and the matcher index gives
// that one, so look for the advanced owner first. Only a stat with a trade id
// for the mod's kind counts; otherwise the normal lookup runs.
function findFolded (wording: string, modType: ModifierType): StatMatch | undefined {
  // A piece of the text as it is written in the data file: no line break or
  // quote, which the file escapes.
  const key = wording.split(/[\n"]/).reduce((a, b) => b.length > a.length ? b : a, '')
  if (!key) return undefined
  for (const stat of STATS_ITERATOR(key)) {
    if (!(modType in stat.trade.ids)) continue
    const matcher = stat.matchers.find(m => m.advanced && m.advanced !== m.string && m.string === wording)
    if (matcher) return { stat, matcher }
  }
  return undefined
}

interface StatQuery {
  matchStr: string
  modType: ModifierType
  itemCategory: ItemCategory | undefined
  roll: number | undefined
}

function findStat (query: StatQuery): StatMatch | undefined {
  const found = STAT_BY_MATCH_STR_V2(query.matchStr)
  const stat = found && 'stats' in found ? resolveStatGroup(found, query) : found
  const matcher = stat?.matchers.find(worded(query.matchStr))
  return matcher && { stat: stat!, matcher }
}

/** Which of the stats that share a wording this line is. An empty `matchStr` takes any wording. */
export function resolveStatGroup ({ resolve, stats }: StatGroup, query: StatQuery): Stat | undefined {
  const { matchStr, modType, itemCategory, roll } = query

  // By the item: local and global stats read the same.
  if (resolve.strat === 'select') {
    const own = resolve.test.findIndex(want => want !== null && testItemCategory(itemCategory ?? null, want))
    return stats[own >= 0 ? own : resolve.test.indexOf(null)]
  }

  const ofType = stats.filter(stat => modType in stat.trade.ids)
  if (ofType.length === 1) return ofType[0]
  const hasWording = (stat: Stat) => stat.matchers.some(worded(matchStr))

  switch (resolve.strat) {
    // The trade site lists one stat several times: search all of them.
    case 'trivial-merge': {
      const [first, ...same] = matchStr ? ofType.filter(hasWording) : ofType
      for (const stat of same) addTradeIds(first, stat)
      return first
    }
    // "Always Poison on Hit" is also the 100% roll of "#% chance to Poison on Hit".
    case 'percent-merge': {
      const percent = stats[resolve.kind.indexOf('percent')]
      if (percent.matchers.find(worded(matchStr))?.value !== 100) return stats.find(hasWording)
      const other = stats[resolve.kind.indexOf('value')]
      const isFlag = other.matchers.length === 1 && !other.matchers[0].string.includes('#')
      addTradeIds(percent, other, isFlag ? '{empty_if_100}' : '{div_by_100}')
      return percent
    }
    // One roll of a stat is listed as a stat of its own, with no number.
    case 'flag-merge': {
      if (roll === undefined) return undefined
      const value = stats[resolve.kind.indexOf('value')]
      const flag = stats[resolve.kind.indexOf('flag')]
      if (roll === flag.matchers[0].value) addTradeIds(value, flag, '{empty}')
      return value
    }
  }
}

// `prefix` tells the search how the other stat keeps its number.
function addTradeIds (stat: Stat, other: Stat, prefix = '') {
  for (const [type, [first]] of Object.entries(other.trade.ids)) {
    const ids = stat.trade.ids[type] ??= []
    if (!ids.includes(prefix + first)) ids.push(prefix + first)
  }
}

export function testItemCategory (actual: ItemCategory | null, expected: string): boolean {
  if (actual === null) return false
  switch (expected) {
    case 'WEAPON': return WEAPON.has(actual)
    case 'ARMOUR': return ARMOUR.has(actual)
    case 'HEIST_EQUIPMENT': return HEIST_EQUIPMENT.has(actual)
    default: return expected === actual
  }
}
