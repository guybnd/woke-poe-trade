// The rail of currencies: which ones the item takes, their grades, and which
// omens go together. Pure, both games.
import type { CraftAction, CraftOmen } from './actions'
import type { SimItem } from './sim'

/** The orbs this item takes, one per currency (its grades sit under it). */
export function railFor (i: SimItem, actions: readonly CraftAction[]): CraftAction[] {
  return actions.filter(a => {
    if (a.id.includes(':') && a.op !== 'desecrate') return false
    if (!a.takes.includes(i.rarity)) return false
    const fits = !!a.classes?.test(i.itemClass)
    switch (a.op) {
      // The bone that fits: Gnawed up to item level 64, Preserved above.
      case 'desecrate': return a.name.startsWith(i.itemLevel <= 64 ? 'Gnawed' : 'Preserved') && fits
      // Only once the item is corrupted, on one they take.
      case 'architect': return i.corrupted
      case 'cultivate':
      case 'sacrifice': return i.corrupted && (!a.classes || fits)
      // Forgemarks: the metal, hide or gold for this gear (Crimson ones up to item level 35), its Bloodvials.
      case 'forgemark': return !i.corrupted && fits && (!a.maxItemLevel || i.itemLevel <= a.maxItemLevel)
      default: return true
    }
  })
}

/** A currency's grades: Normal, Greater, Perfect; a bone's Gnawed, Preserved, Ancient. */
export const gradesFor = (a: CraftAction, actions: readonly CraftAction[]): CraftAction[] => a.op === 'desecrate'
  ? actions.filter(x => x.op === 'desecrate' && x.classes === a.classes)
  : actions.filter(x => x.id.split(':')[0] === a.id)

/** A grade as the game counts them, in the orb's corner: I, II, III; a bone's first letter. */
export const gradeMark = (a: CraftAction) =>
  a.op === 'desecrate' ? a.name[0] : a.id.endsWith(':greater') ? 'II' : a.id.endsWith(':perfect') ? 'III' : 'I'

/** A currency's name where room is short: "Chaos", "essence", "Greed". */
export function shortName (a: CraftAction): string {
  if (a.id === 'emotion') return a.name.replace(/^(?:Ancient )?(?:Diluted |Concentrated |Potent )?Liquid /, '')
  if (a.op === 'essence') return / Alloy$/.test(a.name) ? 'alloy' : 'essence'
  if (a.op === 'desecrate') return a.name
  return a.name.replace(/^Orb of /, '').replace(/ Orb$/, '')
}

/** The omens on after a click on one. Those that pull the same way don't stack:
 *  Sinistral and Dextral, two counts, two lords. */
export function toggledOmens (on: readonly string[], name: string, omens: readonly CraftOmen[]): string[] {
  const rest = on.filter(n => n !== name)
  const omen = omens.find(o => o.name === name)
  if (on.includes(name) || !omen) return rest
  return [...rest.filter(n => {
    const o = omens.find(x => x.name === n)
    return !o || !((o.side && omen.side) || (o.count && omen.count) || (o.most && omen.most) || (o.lord && omen.lord))
  }), name]
}

/** One orb on the rail, as it's drawn. */
export interface RailOrb {
  id: string
  family: string
  group: CraftAction['group']
  // The grade it's set to: its id, name and mark.
  grade: string
  name: string
  mark: string
  grades: Array<{ id: string, short: string, title: string, empty: boolean }>
  on: boolean
  usable: boolean
}
