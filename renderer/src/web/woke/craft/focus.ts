// Which sections of the window the held currency touches: those light up and
// unfold, and while it's held the rest fade. A section's key:
// "imp" (implicits), "ess" and "emo" (the essence and emotion lists),
// "m|<side>|<row state>" (mods; "full": what only a full side keeps off), "b|<side>" (bones), "p|<side>|<pool>" (a rune's
// pool), "x|suffix|blood" (Bloodforged). Pure, both games.
import type { CraftAction, CraftOmen } from './actions'
import { corrupts } from './corrupting'
import type { Outcome } from './engine'
import type { EssenceMod, Gen } from './pool'
import { hasChances } from './rows'

export const SIDES: Gen[] = ['prefix', 'suffix']

/** What the picked currency touches. */
export function litBy (a: CraftAction | null, essence: EssenceMod | null, o: Outcome | null): string[] {
  if (!a) return []
  const on = SIDES.map(s => `m|${s}|on`)
  if (essence) return essence.emotion ? ['emo'] : ['ess']
  if (corrupts(a.op)) return ['imp']
  if (a.op === 'desecrate') return SIDES.map(s => `b|${s}`)
  // A forge mark lights what it can become; an Upgrading or Blood mark, the mods it can go on.
  if (a.op === 'forgemark' && a.mark === 'blood') return ['x|suffix|blood', ...on]
  if (a.op === 'values' || (a.op === 'forgemark' && a.mark === 'upgrade')) return on
  return hasChances(o) ? SIDES.map(s => `m|${s}|can`) : []
}

/** Whether the boxes list only the held currency's own mods (Guy, 24 Dec): a
 *  Bloodvial's Bloodforged ones, and a bone's once an omen names its lord. A plain
 *  bone and the Forgemarks show every mod. `omens`: those on for it. */
export const ownList = (a: CraftAction | null, omens: readonly CraftOmen[]) =>
  a?.mark === 'blood' || (a?.op === 'desecrate' && omens.some(o => o.lord))

/** Held, the sections it can touch: what it rolls, the item's own mods when it
 *  may take some off, and what lights up. `lands`: it can add to that side (an
 *  omen may keep it to one). null: nothing to narrow to. */
export function focusOf (o: Outcome, lit: readonly string[], lands: (s: Gen) => boolean): string[] | null {
  const { op, mark } = o.action
  // It can't go on now: nothing fades, but a list of its own still stands alone.
  if (!o.ok) return ownList(o.action, o.omens) ? [...lit] : null
  // A bone's list only on a side it can land on.
  const keys = new Set(lit.filter(k => !k.startsWith('b|') || lands(k.split('|')[1] as Gen)))
  // The Well shows the item's own mods too, unless an omen names a lord; a full side makes room.
  if (op === 'desecrate' && !ownList(o.action, o.omens)) for (const s of SIDES) if (lands(s)) { keys.add(`m|${s}|can`); keys.add(`m|${s}|full`) }
  // A Forgemark goes on one of the item's mods; a Vaal Orb can reroll them, an Orb of Sacrifice takes one.
  if (mark === 'forge' || op === 'corrupt' || op === 'sacrifice') for (const s of SIDES) keys.add(`m|${s}|on`)
  if (op === 'corrupt') for (const s of SIDES) keys.add(`m|${s}|can`)
  for (const s of SIDES) {
    if (hasChances(o) && lands(s)) keys.add(`m|${s}|can`)
    if (o.removes.some(r => r.mod.gen === s)) keys.add(`m|${s}|on`)
  }
  return keys.size ? [...keys] : null
}

/** Whether a section is lit: itself, or for a side's one list ("m|prefix") any of its row states. */
export const isLitBy = (lit: readonly string[], k: string) => lit.includes(k) || (/^m\|(prefix|suffix)$/.test(k) && lit.some(x => x.startsWith(`${k}|`)))

/** The folds to open so a lit section shows: its own, its side's list and its side. */
export function foldsOver (k: string): string[] {
  const out = [k]
  if (k.startsWith('m|')) out.push(k.split('|').slice(0, 2).join('|'))
  const side = /^(?:m|x|b)\|(prefix|suffix)\|?/.exec(k)?.[1]
  if (side) out.push(`side|${side}`)
  return out
}
