// What a corrupting currency can do to the item, as the window lists it: in the
// two boxes on the right, and in a unique's Corruption section. Pure, both games.
import type { Op } from './actions'
import type { ImplicitRoll } from './implicits'
import type { CraftGame } from './pool'
import { pct, secondEnchants, vaalOutcomes, type CorruptShape, type SimItem } from './sim'
import { upgradeOf, type SpecialData } from './special'

const ON_CORRUPTED: Op[] = ['architect', 'cultivate', 'sacrifice']
/** The currencies that work on an item already corrupted. */
export const worksOnCorrupted = (op?: Op) => !!op && ON_CORRUPTED.includes(op)
export const corrupts = (op?: Op) => op === 'corrupt' || worksOnCorrupted(op)

/** chances: each list entry's, where the game files give them (PoE 1's implicits); else all as likely. */
export interface CorruptOutcome { id: string, label: string, list?: string[], chances?: number[] }
export interface CorruptWith { game: CraftGame, enchants: string[], shape: CorruptShape, special: SpecialData | null, implicits?: ImplicitRoll[] }

/** The outcomes of the currency `op` on this item. */
export function outcomesOf (op: Op | undefined, i: SimItem | null, x: CorruptWith): CorruptOutcome[] {
  if (op === 'cultivate' && i) {
    const own = x.special?.cultivation[i.name]
    return own
      ? [{ id: 'cult', label: '1 or 2 of its modifiers replaced from its own pool', list: own }]
      : [{ id: 'cult-other', label: "Not a Vaal unique: replaced by another corrupted unique of its class (which one isn't in our data)" }]
  }
  if (op === 'sacrifice' && i) {
    const up = (e: string) => x.special ? upgradeOf(x.special, e, i.itemClass) : null
    const ups = [i.enchant, i.enchant2].filter((e): e is string => !!e).map(e => `${e}  →  ${up(e) ?? 'its upgrade (not in our data)'}`)
    return [{ id: 'sac', label: 'Its corruption enchantment upgraded, and a random modifier removed', list: ups }]
  }
  if (op === 'architect') {
    const list = i ? secondEnchants(i, x.enchants) : []
    return [
      ...(list.length ? [{ id: 'arch-enchant', label: 'Gains a second corruption enchantment', list }] : []),
      { id: 'arch-destroy', label: 'The item is destroyed' }
    ]
  }
  return vaalOutcomes(x.game, x.enchants, x.shape, x.implicits)
}

export interface CorruptBlock { id: string, currency: string, badge: string, note: string, outcomes: CorruptOutcome[] }

/** A unique in one view (Guy, 20 Dec): what each corrupting currency can do to it
 *  now, whatever is held. Not corrupted: the Vaal Orb (with Headhunter's and
 *  Strugglescream's own outcomes). Corrupted, PoE 2: the Architect's Orb (once)
 *  and the Vaal Cultivation Orb (a Vaal unique's own pool, else another unique). */
export function uniqueBlocks (i: SimItem, x: CorruptWith): CorruptBlock[] {
  if (!i.corrupted) {
    const outcomes = outcomesOf('corrupt', i, x)
    return [{ id: 'vaal', currency: 'Vaal Orb', badge: 'Vaal', note: `each ${pct(1 / outcomes.length)} · odds not published`, outcomes }]
  }
  if (x.game !== 'poe2') return [{ id: 'none', currency: 'Vaal Orb', badge: 'Vaal', note: 'Corrupted: none of the currencies here changes it now.', outcomes: [] }]
  const cultivate: CorruptBlock = { id: 'cultivate', currency: 'Vaal Cultivation Orb', badge: 'Cultivation', note: x.special?.cultivation[i.name] ? 'a Vaal unique: its own pool' : 'not a Vaal unique', outcomes: outcomesOf('cultivate', i, x) }
  if (i.enchant2) return [cultivate]
  return [{ id: 'architect', currency: "Architect's Orb", badge: 'Architect', note: 'half and half, by guides', outcomes: outcomesOf('architect', i, x) }, cultivate]
}

/** The held currency's: its outcomes, the chance of each and where that's from. */
export interface HeldCorrupting { outcomes: CorruptOutcome[], badge: string, each: number, why: string, what: string }
const BADGE: Partial<Record<Op, string>> = { architect: 'Architect', cultivate: 'Cultivation', sacrifice: 'Sacrifice' }
export function heldCorrupting (op: Op | undefined, i: SimItem | null, x: CorruptWith): HeldCorrupting {
  // Once corrupted, a PoE 2 item lists what the Architect's Orb does.
  const architect = op === 'architect' || (!!i?.corrupted && x.game === 'poe2')
  const its = op === 'cultivate' || op === 'sacrifice' ? op : architect ? 'architect' : 'corrupt'
  const outcomes = outcomesOf(its, i, x)
  return {
    outcomes,
    badge: BADGE[its] ?? 'Vaal',
    // Whose outcomes these are, when not the held currency's own.
    what: its === 'architect' && op !== its ? "an Architect's Orb" : its === 'corrupt' && i?.corrupted ? 'a Vaal Orb' : 'it',
    each: its === 'architect' ? 0.5 : 1 / outcomes.length,
    why: its === 'architect' ? 'GGG publishes no odds: guides give half and half.' : outcomes.length === 1 ? 'The only thing it can do.' : "Vaal outcome odds aren't published: each counts as equally likely."
  }
}

// Each outcome's one word, and its colour in the odds strip.
export const OUTCOME_WORD: Record<string, string> = { 'none': 'same', 'enchant': 'enchant', 'reroll': 'reroll', 'multiply': 'values', 'socket': 'socket', 'quality': 'quality', 'headhunter': 'enchant', 'to-rare': 'rare', 'implicit': 'implicit', 'sockets': 'sockets', 'brick': 'reroll', 'arch-enchant': 'enchant', 'arch-destroy': 'destroyed' }
export const OUTCOME_TONE: Record<string, string> = { 'none': '#8a8070', 'enchant': '#b88ad8', 'headhunter': '#b88ad8', 'arch-enchant': '#b88ad8', 'implicit': '#b88ad8', 'reroll': '#d0a050', 'brick': '#d0a050', 'multiply': '#d0a050', 'socket': '#7ab0d8', 'sockets': '#7ab0d8', 'quality': '#8888ff', 'to-rare': '#e8e070', 'arch-destroy': '#c0503a' }
