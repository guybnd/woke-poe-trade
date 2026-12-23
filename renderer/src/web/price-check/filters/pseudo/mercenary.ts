// Mercenary Warrants: a row for each skill, in a group with its support gems,
// and a Not group with the skills the build can have but this one hasn't.
import { stat, type MercenaryBuild, type Stat } from '@/assets/data'
import { ItemCategory, type ParsedItem } from '@/parser'
import { ModifierType, type StatSource } from '@/parser/modifiers'
import { FilterTag, type FilterGroup, type FilterOrGroup, type StatFilter } from '../interfaces'
import { propToFilter } from './item-property'
import { findAndResolveByRef, metaNotFilter } from './utils'

/** How a ticked support is searched: "all but one of these" or "must have". */
export enum SearchMode {
  Optional = 0,
  Required = 1
}

/** Skills that make a warrant of the build worse. */
const BAD_SKILLS: Record<string, string[]> = {
  Combatant: [stat('Spectral Helix'), stat('Wild Strike')],
  Kineticist: [stat('Kinetic Bolt')],
  Manyshot: [stat('Icicle Rain')]
}

const SKILL_TAGS = {
  primary: FilterTag.MercenaryPrimary,
  secondary: FilterTag.MercenarySecondary,
  utility: FilterTag.MercenaryUtility
}

const FULL_LINK = 5

type Gem = NonNullable<ParsedItem['mercenarySkills']>[number][number]

const gem = (name: string) => findAndResolveByRef(name, ModifierType.Pseudo, ItemCategory.MercenaryWarrant)
const idsOf = (gems: Stat[]) => gems.flatMap(({ trade }) => trade.ids[ModifierType.Pseudo])
const tierOf = (gem: Stat) => gem.mercenary!.tier!
/** The top tier: 3 and up, or the last of a family with fewer. */
const isTop = (gem: Stat) => tierOf(gem) >= 3 || gem.modFamily?.at(-1) === gem.ref

/** The tiers of each support the skill can have. */
const familiesOf = (skill: Stat) => (skill.mercenary!.supports ?? []).map(name => {
  const first = gem(name)
  return first.modFamily?.map(gem) ?? [first]
})

export function createMercenaryFilters (item: ParsedItem): FilterOrGroup[] {
  const { refName, mercenaryBuild } = item.mercenaryBuild!
  const buildSkills = (mercenaryBuild as MercenaryBuild).skills
  const badSkills = BAD_SKILLS[refName] ?? []
  const skills = item.mercenarySkills!

  const rows = skills.map(([{ stat: skill }, ...supports]) => {
    const { type } = buildSkills.find(({ name }) => name === skill.ref)!
    const row = skillRow(skill, type, badSkills)
    if (type === 'primary' && !supports.length) row.hidden = 'filters.mercenary_primary_no_support'
    return skillWithSupports(item, row, skill, supports)
  })

  const missing = buildSkills
    .filter(({ name }) => !skills.some(([skill]) => skill.stat.ref === name))
    .map(({ name, type }) => skillRow(gem(name), type, badSkills))
  // A bad skill it hasn't got is worth asking for.
  for (const row of missing) row.disabled = row.tag !== FilterTag.Brick

  return [...rows, {
    group: 'not',
    expanded: false,
    meta: metaNotFilter({ disabled: missing.every(row => row.disabled) }),
    stats: missing
  }]
}

function skillRow (skill: Stat, type: keyof typeof SKILL_TAGS, badSkills: string[]): StatFilter {
  return {
    tradeId: skill.trade.ids[ModifierType.Pseudo],
    statRef: skill.ref,
    text: skill.matchers[0].string,
    tag: badSkills.includes(skill.ref) ? FilterTag.Brick : SKILL_TAGS[type],
    mercenary: { icon: skill.mercenary!.icon },
    sources: [],
    disabled: true
  }
}

function skillWithSupports (item: ParsedItem, meta: StatFilter, skill: Stat, linked: Gem[]): FilterOrGroup {
  // A support of a family the game doesn't name is only searched at its top tier.
  const supports = linked.map(({ stat }) => stat).filter(gem => !gem.mercenary!.syntheticFamily || tierOf(gem) === 3)
  if (!supports.length) return meta

  // Best tier first, the ones above 3 (they come alone) last.
  const place = (gem: Stat) => tierOf(gem) % 4
  supports.sort((a, b) => place(b) - place(a))
  const group: FilterGroup = { group: 'mercenary', expanded: false, meta, stats: supports.map(supportRow) }

  const families = familiesOf(skill)
  if (supports.length === FULL_LINK && families.length) {
    group.stats.unshift(propToFilter({
      ref: '6-Link',
      tradeId: 'item.mercenary_6link',
      roll: { min: 0, max: FULL_LINK, value: supports.filter(isTop).length },
      sources: families.map(encodeFamilyToSource),
      disabled: true
    }, { filters: [], groups: [], item, searchInRange: 0, statsByType: [] }))
    group.stats.push(...families.filter(family => !linked.some(({ stat }) => isOfFamily(stat, family))).map(unwantedRow))
  }
  return group
}

const isOfFamily = (gem: Stat, [first]: Stat[]) => first.mercenary!.canonical
  ? gem.mercenary!.canonical === first.mercenary!.canonical
  : gem.ref === first.ref

/** A support it has, searched at its tier or better. */
function supportRow (support: Stat): StatFilter {
  const { canonical } = support.mercenary!
  const tier = tierOf(support)
  const named = canonical ? gem(canonical) : support
  const asGood = tier === 3 ? undefined : support.modFamily?.map(gem).filter(other => tierOf(other) >= tier)
  return {
    tradeId: idsOf(asGood ?? [support]),
    statRef: named.ref,
    text: named.matchers[0].string,
    tag: FilterTag.MercenarySupport,
    mercenary: { tier, maxTier: isTop(support) },
    sources: [],
    option: { value: SearchMode.Required },
    disabled: true
  }
}

/** A support a 6-link could have in place of a better one: off until the player rules it out. */
function unwantedRow (family: Stat[]): StatFilter {
  const { canonical } = family[0].mercenary!
  const named = canonical ? family.find(({ ref }) => ref === canonical)! : family[0]
  return {
    tradeId: idsOf(family),
    statRef: named.ref,
    text: named.matchers[0].string,
    tag: FilterTag.MercenarySupport,
    sources: [],
    not: true,
    disabled: true
  }
}

// The 6-link row carries its skill's support families where other rows carry their mods.
const encodeFamilyToSource = (family: Stat[]): StatSource => ({
  modifier: { info: undefined!, stats: family.map(stat => ({ stat, translation: undefined! })) },
  stat: undefined!
})
export const decodeFamilyFromSource = ({ modifier }: StatSource): Stat[] => modifier.stats.map(({ stat }) => stat)
