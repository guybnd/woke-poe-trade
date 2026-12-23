// Totals: what several mods of an item add up to (all its elemental resistance,
// its life with what Strength gives), searched by the trade site's pseudo stats
// in place of the mods themselves.
import { stat, pseudoStatByRef, isPoe2Data, type Stat } from '@/assets/data'
import { ItemRarity } from '@/parser/ParsedItem'
import { ModifierType, type StatSource } from '@/parser/modifiers'
import type { FiltersCreationContext } from '../create-stat-filters'
import { calculatedStatToFilter } from '../stat-row'
import type { StatFilter } from '../interfaces'

/** A mod that goes into a total. */
interface Part {
  ref: string
  /** How much of the total one of it gives, when not 1. */
  multiplier?: number
  /** No total without it. */
  required?: boolean
  /** On a unique it keeps its own row too: it gives something else as well. */
  keep?: boolean
  // Counted in PoE 1 only: PoE 2's attributes don't give Life or Mana the same way.
  poe1?: true
}

/** Totals that are chosen between once they're all known. */
type Family = 'elemental-res' | 'attribute' | 'all-attributes' | 'global-crit' | 'elemental-damage' | 'fire-damage' | 'spell-damage'

interface Total {
  pseudo: string
  stats: Part[]
  /** On from the start. */
  ticked?: true
  family?: Family
  /** Stands in for the totals of this family found so far. */
  replaces?: Family
  adjust?: (row: StatFilter) => void
}

type Gives<Kind extends string> = Array<[ref: string, ...gives: Kind[]]>

const RESISTANCE: Gives<'fire' | 'cold' | 'lightning' | 'chaos'> = [
  [stat('+#% to all Elemental Resistances'), 'fire', 'cold', 'lightning'],
  [stat('+#% to All Resistances'), 'fire', 'cold', 'lightning', 'chaos'],
  [stat('+#% to Fire Resistance'), 'fire'],
  [stat('+#% to Fire and Cold Resistances'), 'fire', 'cold'],
  [stat('+#% to Fire and Lightning Resistances'), 'fire', 'lightning'],
  [stat('+#% to Fire and Chaos Resistances'), 'fire', 'chaos'],
  [stat('+#% to Cold Resistance'), 'cold'],
  [stat('+#% to Cold and Lightning Resistances'), 'cold', 'lightning'],
  [stat('+#% to Cold and Chaos Resistances'), 'cold', 'chaos'],
  [stat('+#% to Lightning Resistance'), 'lightning'],
  [stat('+#% to Lightning and Chaos Resistances'), 'lightning', 'chaos'],
  [stat('+#% to Chaos Resistance'), 'chaos']
]

const ATTRIBUTE: Gives<'str' | 'dex' | 'int'> = [
  [stat('+# to all Attributes'), 'str', 'dex', 'int'],
  [stat('+# to Strength'), 'str'],
  [stat('+# to Strength and Dexterity'), 'str', 'dex'],
  [stat('+# to Strength and Intelligence'), 'str', 'int'],
  [stat('+# to Dexterity'), 'dex'],
  [stat('+# to Dexterity and Intelligence'), 'dex', 'int'],
  [stat('+# to Intelligence'), 'int']
]

/** The mods that give one kind. One that gives another too is still wanted by that one's total. */
const giving = <Kind extends string>(mods: Gives<Kind>, kind: Kind): Part[] => mods
  .filter(([, ...gives]) => gives.includes(kind))
  .map(([ref, ...gives]) => ({ ref, keep: gives.length > 1 }))

/** Half a point of life or mana for each point of the attribute. */
const halfOf = (kind: 'str' | 'int'): Part[] =>
  giving(ATTRIBUTE, kind).map(({ ref }) => ({ ref, multiplier: 0.5, keep: true, poe1: true }))

const elementalParts: Part[] = RESISTANCE.flatMap(([ref, ...gives]) => {
  const elements = gives.filter(kind => kind !== 'chaos').length
  return elements ? [{ ref, multiplier: elements, keep: elements < gives.length }] : []
})

const main = (ref: string): Part => ({ ref, required: true })

const TOTALS: Total[] = [
  { pseudo: stat('+#% total Elemental Resistance'), ticked: true, stats: elementalParts },
  { pseudo: stat('+#% total to Fire Resistance'), family: 'elemental-res', stats: giving(RESISTANCE, 'fire') },
  { pseudo: stat('+#% total to Cold Resistance'), family: 'elemental-res', stats: giving(RESISTANCE, 'cold') },
  { pseudo: stat('+#% total to Lightning Resistance'), family: 'elemental-res', stats: giving(RESISTANCE, 'lightning') },
  {
    pseudo: stat('+#% total to Chaos Resistance'),
    stats: giving(RESISTANCE, 'chaos'),
    // Worth asking for, unless it's one bench craft anybody can add.
    adjust (row) {
      const [first, ...others] = row.sources
      if (!others.length && first?.modifier.info.type === ModifierType.Crafted) row.hidden = 'filters.hide_crafted_chaos'
      else row.disabled = false
    }
  },

  // Only the mod that gives all three: the others count towards their own.
  { pseudo: stat('+# total to all Attributes'), family: 'all-attributes', stats: [{ ref: stat('+# to all Attributes') }] },
  { pseudo: stat('+# total to Strength'), family: 'attribute', stats: giving(ATTRIBUTE, 'str') },
  { pseudo: stat('+# total to Dexterity'), family: 'attribute', stats: giving(ATTRIBUTE, 'dex') },
  { pseudo: stat('+# total to Intelligence'), family: 'attribute', stats: giving(ATTRIBUTE, 'int') },
  { pseudo: stat('+# total maximum Life'), ticked: true, stats: [main(stat('+# to maximum Life')), ...halfOf('str')] },
  { pseudo: stat('+# total maximum Mana'), stats: [main(stat('+# to maximum Mana')), ...halfOf('int')] },

  // An armour's own energy shield and a weapon's own speed are other stats,
  // already in the numbers of the item (item-property.ts).
  { pseudo: stat('#% total increased maximum Energy Shield'), stats: [{ ref: stat('#% increased maximum Energy Shield') }] },
  { pseudo: stat('+# total maximum Energy Shield'), stats: [{ ref: stat('+# to maximum Energy Shield') }] },
  { pseudo: stat('+#% total Attack Speed'), stats: [{ ref: stat('#% increased Attack Speed') }] },
  { pseudo: stat('+#% total Cast Speed'), stats: [{ ref: stat('#% increased Cast Speed') }] },
  // No Movement Speed total (Guy, 2026-12-19): the site's pseudo adds a rune,
  // enchant or implicit to the mod, so a 35% search listed 30% boots with a
  // 5% rune. The row searches the boots' own mod instead.

  { pseudo: stat('#% total increased Physical Damage'), stats: [{ ref: stat('#% increased Global Physical Damage') }] },
  {
    pseudo: stat('+#% Global Critical Strike Chance'),
    family: 'global-crit',
    stats: [{ ref: stat('#% increased Global Critical Strike Chance') }]
  },
  {
    pseudo: stat('+#% total Critical Strike Chance for Spells'),
    replaces: 'global-crit',
    stats: [
      main(stat('#% increased Spell Critical Strike Chance')),
      { ref: stat('#% increased Global Critical Strike Chance') }
    ]
  },
  { pseudo: stat('+#% Global Critical Strike Multiplier'), stats: [{ ref: stat('+#% to Global Critical Strike Multiplier') }] },

  // A narrower damage takes in the wider ones, which need no row then.
  {
    pseudo: stat('#% increased Elemental Damage'),
    family: 'elemental-damage',
    stats: [{ ref: stat('#% increased Elemental Damage') }]
  },
  {
    pseudo: stat('#% increased Lightning Damage'),
    replaces: 'elemental-damage',
    stats: [main(stat('#% increased Lightning Damage')), { ref: stat('#% increased Elemental Damage') }]
  },
  {
    pseudo: stat('#% increased Cold Damage'),
    replaces: 'elemental-damage',
    stats: [main(stat('#% increased Cold Damage')), { ref: stat('#% increased Elemental Damage') }]
  },
  {
    pseudo: stat('#% increased Fire Damage'),
    family: 'fire-damage',
    replaces: 'elemental-damage',
    stats: [main(stat('#% increased Fire Damage')), { ref: stat('#% increased Elemental Damage') }]
  },
  {
    pseudo: stat('#% increased Spell Damage'),
    family: 'spell-damage',
    stats: [{ ref: stat('#% increased Spell Damage') }]
  },
  {
    pseudo: stat('#% increased Lightning Spell Damage'),
    replaces: 'spell-damage',
    stats: [main(stat('#% increased Lightning Spell Damage')), { ref: stat('#% increased Spell Damage') }]
  },
  {
    pseudo: stat('#% increased Cold Spell Damage'),
    replaces: 'spell-damage',
    stats: [main(stat('#% increased Cold Spell Damage')), { ref: stat('#% increased Spell Damage') }]
  },
  {
    pseudo: stat('#% increased Fire Spell Damage'),
    replaces: 'spell-damage',
    stats: [main(stat('#% increased Fire Spell Damage')), { ref: stat('#% increased Spell Damage') }]
  },
  {
    pseudo: stat('#% increased Elemental Damage with Attack Skills'),
    replaces: 'elemental-damage',
    stats: [main(stat('#% increased Elemental Damage with Attack Skills')), { ref: stat('#% increased Elemental Damage') }]
  },
  {
    pseudo: stat('#% increased Burning Damage'),
    replaces: 'fire-damage',
    stats: [
      main(stat('#% increased Burning Damage')),
      { ref: stat('#% increased Fire Damage') },
      { ref: stat('#% increased Elemental Damage') }
    ]
  },

  { pseudo: stat('# Life Regenerated per Second'), stats: [{ ref: stat('Regenerate # Life per second') }] },
  { pseudo: stat('#% of Life Regenerated per Second'), stats: [{ ref: stat('Regenerate #% of Life per second') }] },
  {
    pseudo: stat('#% of Physical Attack Damage Leeched as Life'),
    stats: [{ ref: stat('#% of Physical Attack Damage Leeched as Life') }]
  },
  {
    pseudo: stat('#% of Physical Attack Damage Leeched as Mana'),
    stats: [{ ref: stat('#% of Physical Attack Damage Leeched as Mana') }]
  },
  { pseudo: stat('#% increased Mana Regeneration Rate'), stats: [{ ref: stat('#% increased Mana Regeneration Rate') }] }
]

/** Whether a mod's ref is a total's line. PoE 2's refs drop PoE 1's leading "+"
 *  ("#% to Fire Resistance"), and the totals are written in PoE 1's wording. */
export function ruleStatMatches (ruleRef: string, ref: string): boolean {
  return ruleRef === ref || (isPoe2Data() && ruleRef === '+' + ref)
}

/** The mods a total counts in the game that's on. */
const partsOf = ({ stats }: Total) => isPoe2Data() ? stats.filter(part => !part.poe1) : stats

/** What adds up to a pseudo stat, so a listing's total can be worked out from its mods. */
export function pseudoRuleStats (pseudoRef: string): Part[] | undefined {
  const total = TOTALS.find(({ pseudo }) => ruleStatMatches(pseudo, pseudoRef))
  return total && partsOf(total)
}

/** The trade site's stat for a total. PoE 2's data lacks some of them, and
 *  has others without the "+" ("#% total Elemental Resistance"). */
function pseudoOf ({ pseudo }: Total): Stat | undefined {
  const found = pseudoStatByRef(pseudo)
  if (found || !isPoe2Data() || !pseudo.startsWith('+')) return found
  const bare = pseudoStatByRef(pseudo.slice(1))
  return bare?.trade.ids?.pseudo ? bare : undefined
}

/** What the item's mods give towards a total. */
function sourcesOf (total: Total, { statsByType }: FiltersCreationContext): StatSource[] {
  const parts = partsOf(total)
  const sources: StatSource[] = []
  for (const mod of statsByType) {
    const part = parts.find(({ ref }) => ruleStatMatches(ref, mod.stat.ref))
    if (!part) continue
    const times = part.multiplier ?? 1
    for (const source of mod.sources) {
      const { value, min, max } = source.contributes!
      sources.push({ ...source, contributes: { value: value * times, min: min * times, max: max * times } })
    }
  }
  const complete = parts.every(({ required, ref }) =>
    !required || sources.some(source => ruleStatMatches(ref, source.stat.stat.ref)))
  return complete ? sources : []
}

/** A unique's mods stay as they are, unless two or more of its rolls add up.
 *  A corrupted one's implicit counts as one. */
function addsUpOnUnique (sources: StatSource[], isCorrupted: boolean) {
  const counted = isCorrupted ? sources : sources.filter(source => source.modifier.info.type === ModifierType.Explicit)
  return counted.length >= 2
}

export function filterPseudo (ctx: FiltersCreationContext) {
  const { item } = ctx
  const isUnique = item.rarity === ItemRarity.Unique
  const families = new Map<Family, StatFilter[]>()
  const drop = (rows: StatFilter[]) => { ctx.filters = ctx.filters.filter(row => !rows.includes(row)) }

  const used: Total[] = []
  for (const total of TOTALS) {
    const sources = sourcesOf(total, ctx)
    if (!sources.length || (isUnique && !addsUpOnUnique(sources, item.isCorrupted))) continue
    const pseudo = pseudoOf(total)
    if (!pseudo) continue

    const row = calculatedStatToFilter({ stat: pseudo, type: ModifierType.Pseudo, sources }, ctx.searchInRange, item)
    row.disabled = !total.ticked
    total.adjust?.(row)
    ctx.filters.push(row)
    used.push(total)

    if (total.replaces) drop(families.get(total.replaces) ?? [])
    if (total.family) families.set(total.family, [...families.get(total.family) ?? [], row])
  }

  // The mods inside a total need no row of their own.
  ctx.statsByType = ctx.statsByType.filter(mod => !used.some(total => partsOf(total).some(part =>
    !(part.keep && isUnique) && ruleStatMatches(part.ref, mod.stat.ref))))

  const highestFirst = (family: Family) =>
    (families.get(family) ?? []).sort((a, b) => b.roll!.value - a.roll!.value)

  // Of the three elements, only one that stands out, folded away.
  const [best, second, ...rest] = highestFirst('elemental-res')
  if (best) {
    const standsOut = best.roll!.value !== second?.roll!.value
    if (standsOut) best.hidden = 'filters.hide_ele_res'
    drop([...(standsOut ? [] : [best]), ...(second ? [second] : []), ...rest])
  }

  const attributes = highestFirst('attribute')
  if (attributes.length === 3) {
    const toAll = families.get('all-attributes')
    const [most, middle, least] = attributes.map(row => row.roll!.value)
    if (toAll && most === least) {
      drop(attributes)
    } else {
      if (toAll) drop(toAll)
      // Too little of the last one to look for.
      if (least / most < 0.3) {
        if (middle === least) {
          attributes[1].hidden = attributes[2].hidden = 'hide_attr_same_2nd_n_3rd'
        } else {
          attributes[2].hidden = 'hide_attr_smallest_total'
        }
      }
    }
  }
}
