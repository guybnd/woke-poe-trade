// Reads the text the game puts on the clipboard for an item (Ctrl+C or
// Ctrl+Alt+C on it) into a ParsedItem.
import { Result, ok, err } from '@/util/result'
import { CLIENT_STRINGS as _$ } from '@/assets/data'
import type { BaseType } from '@/assets/data'
import { failureReason } from './failure'
import { ItemCategory } from './meta'
import { ItemRarity, type ParsedItem } from './ParsedItem'
import { dustValue } from './number-steps'
import { POE1_STEPS } from './poe1-steps'
import { runSteps, type ParserState, type ParserStep } from './steps'

/** How one game's copies are read. */
export interface GameReader {
  steps: readonly ParserStep[]
  /** Goes over the text first. */
  prepare?: (sections: string[][]) => void
}
const POE1_READER: GameReader = { steps: POE1_STEPS }
let gameReader = POE1_READER
/** PoE 2's (parser/poe2/steps.ts) is set only when the overlay runs for PoE 2; PoE 1 never loads it. */
export function useGameReader (reader: GameReader | null) { gameReader = reader ?? POE1_READER }

// 3.30 marks skill and keyword links ("Trigger Level 10 [VoidGaze|Void Gaze]
// when...") with a zero-width space in the copy, which no stat's wording has.
const ZERO_WIDTH_SPACE = '\u200B'
const SECTION_BREAK = '--------'

export { failureReason } from './failure'
let failure = ''
/** Why the last copy wasn't read, for the app log. Empty when it was. */
export const lastParseFailure = () => failure

export function parseClipboard (clipboard: string): Result<ParsedItem, string> {
  failure = ''
  try {
    const text = clipboard.replaceAll(ZERO_WIDTH_SPACE, '')
    const [namePlate, ...sections] = itemSections(text)
    const item = readNamePlate(namePlate, text)
    const error = item ? runSteps(gameReader.steps, sections, item) : 'item.parse_error'
    return error ? err(error) : ok(item!)
  } catch (e) {
    console.log(e)
    failure = failureReason(e)
    return err('item.parse_error')
  }
}

function itemSections (text: string): string[][] {
  const sections: string[][] = [[]]
  for (const line of text.replace(/\r?\n$/, '').split(/\r?\n/)) {
    if (line === SECTION_BREAK) sections.push([])
    else sections[sections.length - 1].push(line)
  }
  gameReader.prepare?.(sections)
  sections.forEach(dropAltarLines)

  const filled = sections.filter(section => section.length)
  // An item the character can't use says so under its class and rarity, and
  // its name comes after a break.
  if (filled[0]?.[2] === _$.CANNOT_USE_ITEM) {
    const [[itemClass, rarity], named, ...rest] = filled
    return [[itemClass, rarity, ...named], ...rest]
  }
  return filled
}

// "Searing Exarch Item" and "Eater of Worlds Item" have no place of their own:
// they end whichever section is last (mods, "Corrupted", "Mirrored"). The
// implicits say the same. (poe.ninja gives them a section, which goes.)
function dropAltarLines (section: string[]) {
  while (section.length && [_$.ITEM_EATER, _$.ITEM_EXARCH].includes(section[section.length - 1])) section.pop()
}

function readNamePlate (lines: string[], rawText: string): ParserState | undefined {
  // Copies from poe.ninja, trade sites and older tools start at the rarity
  // line. The category comes from the base, so the class isn't needed.
  const hasClass = lines[0].startsWith(_$.ITEM_CLASS)
  if (!hasClass && !lines[0].startsWith(_$.RARITY)) {
    failure = "no item class or rarity line in the app's language"
    return undefined
  }
  const [first, ...others] = lines.slice(hasClass ? 1 : 0)
  const hasRarity = first?.startsWith(_$.RARITY)
  const [name, baseType] = hasRarity ? others : [first, ...others]
  if (name === undefined) {
    failure = 'the copy ends before the name'
    return undefined
  }

  return {
    ...hasRarity ? rarityOf(first.slice(_$.RARITY.length)) : {},
    name: plainText(name),
    baseType: baseType && plainText(baseType),
    isUnidentified: false,
    isCorrupted: false,
    newMods: [],
    statsByType: [],
    unknownModifiers: [],
    influences: [],
    rawText,
    // The steps fill these in, or the item isn't read.
    info: undefined!,
    infoVariants: undefined!
  }
}

// The line says a gem's, a card's or a currency's kind where others have their rarity.
function rarityOf (text: string): Pick<ParsedItem, 'rarity' | 'category'> {
  switch (text) {
    case _$.RARITY_CURRENCY: return { category: ItemCategory.Currency }
    case _$.RARITY_DIVCARD: return { category: ItemCategory.DivinationCard }
    case _$.RARITY_GEM: return { category: ItemCategory.Gem }
    case _$.RARITY_NORMAL: return { rarity: ItemRarity.Normal }
    case _$.RARITY_QUEST: return { rarity: ItemRarity.Normal }
    case _$.RARITY_MAGIC: return { rarity: ItemRarity.Magic }
    case _$.RARITY_RARE: return { rarity: ItemRarity.Rare }
    case _$.RARITY_UNIQUE: return { rarity: ItemRarity.Unique }
    default: return {}
  }
}

// Some languages bend an adjective to its noun with markup in the name:
// "<<set:MS>>" states the noun's form, "<if:MS>{...}<elif:FS>{...}<else>{...}"
// picks by it. The first choice reads right for the names in our data.
function plainText (name: string): string {
  return name
    .replace(/<<set:.+?>>/g, '')
    .replace(/<(if:.+?|elif:.+?|else)>{(.+?)}/g, (_, choice: string, text: string) => choice.startsWith('if:') ? text : '')
}

/** The unique an unidentified one was picked to be. */
export function makeIdentifiedUnique (unique: BaseType, unidentified: ParsedItem): ParsedItem {
  const item: ParsedItem = { ...unidentified, info: unique, uniqueBase: unidentified.info }
  dustValue(item)
  return Object.freeze(item)
}
