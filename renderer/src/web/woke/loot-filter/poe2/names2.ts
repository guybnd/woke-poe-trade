// Whether PoE 2 knows a base type or item class: the game refuses a whole
// filter over one it doesn't, so an own rule with a misspelt name is held back.
// Names NeverSink's PoE 2 file uses, and PoE 2's item data (the app loads
// PoE 2's data while PoE 2 is the game). Before the data has loaded, any base
// passes. Classes go by the list below plus the ones the filter itself names.
import { ITEM_BY_REF } from '@/assets/data'
import type { FilterDoc } from '../parse'
import { knownValues } from '../rules'
import type { NameCheck } from '../rules'
import { gameHasName } from './filter-names'
import { POE2_LEAGUE_STARTS } from './league-start2'

// PoE 2's item classes, as a rule's `Class ==` names them: every class
// NeverSink's PoE 2 filters name (all strictness levels), and the "Item
// Class:" line of real PoE 2 item copies (testing/fixtures/poe2). The item
// data has no filter class names, so nothing else proves one. Daggers, axes
// and swords drop from 1.0; claws and traps are in the data and the game's
// class list: listed, so a rule for them isn't held back.
export const KNOWN_CLASSES2: ReadonlySet<string> = new Set([
  // NeverSink 2
  'Amulets', 'Augment', 'Belts', 'Body Armours', 'Boots', 'Bows', 'Bucklers', 'Charms', 'Crossbows',
  'Expedition Logbook', 'Fishing Rods', 'Foci', 'Gloves', 'Helmets', 'Incubators', 'Instance Local Items',
  'Jewels', 'Life Flasks', 'Mana Flasks', 'Map Fragments', 'Omen', 'One Hand Maces', 'Pinnacle Keys',
  'Quarterstaves', 'Quest Items', 'Quivers', 'Rings', 'Sceptres', 'Shields', 'Skill Gems', 'Spears',
  'Stackable Currency', 'Staves', 'Support Gems', 'Tablet', 'Talismans', 'Two Hand Maces', 'Vault Keys',
  'Wands', 'Waystones',
  // NeverSink 2 1.0.0: assassin coins (Prospero's Coin) and Breach's wombgifts
  'Coin', 'Wombgifts',
  // Real item copies
  'Expedition Logbooks', 'Flails', 'Inscribed Ultimatums', 'Relics', 'Trial Coins',
  'Uncut Skill Gems', 'Uncut Spirit Gems', 'Uncut Support Gems',
  // In the item data: swords, daggers and axes drop from 1.0
  'Claws', 'Daggers', 'One Hand Axes', 'One Hand Swords', 'Two Hand Axes', 'Two Hand Swords', 'Traps'
])

// 1.0 splits Shields into these (GGG's 1.0.0 patch notes). The game before it
// doesn't know them, so they pass only from its launch.
const CLASSES_1_0: ReadonlySet<string> = new Set(['Tower Shields', 'Crest Shields', 'Targes'])

export function poe2NameCheck (doc: FilterDoc | null): NameCheck {
  // The filter's own classes, less the blocks the app added (own rules): a
  // misspelt class there mustn't vouch for itself.
  const source = doc ? { ...doc, blocks: doc.blocks.filter(b => !b.added) } : null
  const listed = { BaseType: new Set(knownValues(doc, 'BaseType')), Class: new Set(knownValues(source, 'Class')) }
  const dataLoaded = Boolean(ITEM_BY_REF('ITEM', 'Divine Orb')?.length)
  const check: NameCheck = (key, value) => {
    // The game's own list, once the app has it, over anything a filter says.
    const game = gameHasName(key, value)
    if (game != null) return game
    if (listed[key].has(value)) return true
    if (key === 'Class') return KNOWN_CLASSES2.has(value) || (CLASSES_1_0.has(value) && Date.now() >= POE2_LEAGUE_STARTS['Conquerors of Wraeclast'])
    if (value === 'Gold' || /^Waystone \(Tier \d+\)$/.test(value)) return true
    return !dataLoaded || (['ITEM', 'GEM'] as const).some(ns => ITEM_BY_REF(ns, value)?.length)
  }
  // PoE 2's list is whole: an unknown class holds a rule back, as a base does.
  check.classes = true
  return check
}
