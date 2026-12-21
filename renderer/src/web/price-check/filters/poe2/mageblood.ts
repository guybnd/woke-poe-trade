// PoE 2's Mageblood lookup (Guy's picks, 21 Dec 2026): tick the Mage's
// Legacies you want and how many extra copies, "3 and 1 extra" or "2 and 2
// extra". Only one copy of a legacy gives its bonus, but the belt's last line
// makes every duplicate boost all of them, which is why people hunt copies.
//
// Extra copies are copies of the legacies you ticked, unless you switch them
// to "any legacy". Both count at least that many, so a belt with more copies
// still shows.
//
// trade2 (checked live 21 Dec 2026): "Legacy of #" is one stat with an option
// per legacy, searched as `explicit.stat_264262054|<option>`, and its value
// is how many times that legacy is on the belt. So:
// - copies of your picks: a count group of "<pick> at least 2/3/4" for every
//   pick, needing N matches (Topaz x2 + Bismuth x2 matches two of them);
// - copies of any legacy: a count group of every legacy being there, needing
//   at most 4 - N matches (4 lines, N of them copies, leaves 4 - N legacies).
// PoE 1's Mageblood has no legacies: this never runs there.
import type { ParsedItem } from '@/parser'
import type { FilterOrGroup, ItemFilters, MagebloodFilter, StatFilter } from '../interfaces'
import type { TradeRequest } from '../../trade/pathofexile-trade'

export const LEGACY_REF = 'Legacy of #'
export const LEGACY_STAT = 'explicit.stat_264262054'
// A belt rolls this many legacies.
export const LEGACY_SLOTS = 4

// By the trade site's option number, with what each grants (the game's own
// keyword text, shortened).
export const LEGACIES: ReadonlyArray<{ id: number, name: string, grants: string }> = [
  { id: 1, name: 'Amethyst', grants: '+45% to Chaos Resistance' },
  { id: 2, name: 'Basalt', grants: '150% increased Armour' },
  { id: 3, name: 'Bismuth', grants: '+45% to all Elemental Resistances' },
  { id: 4, name: 'Diamond', grants: '75% increased Critical Hit Chance' },
  { id: 5, name: 'Gold', grants: '45% increased Rarity of Items found' },
  { id: 6, name: 'Granite', grants: '+2000 to Armour' },
  { id: 7, name: 'Jade', grants: '+2000 to Evasion Rating' },
  { id: 8, name: 'Quicksilver', grants: '30% increased Movement Speed' },
  { id: 9, name: 'Ruby', grants: '+60% to Fire Resistance, +5% to Maximum' },
  { id: 10, name: 'Sapphire', grants: '+60% to Cold Resistance, +5% to Maximum' },
  { id: 11, name: 'Silver', grants: '30% increased Skill Speed' },
  { id: 12, name: 'Stibnite', grants: '150% increased Evasion Rating' },
  { id: 13, name: 'Sulphur', grants: '60% increased Damage, Consecrated Ground while stationary' },
  { id: 14, name: 'Topaz', grants: '+60% to Lightning Resistance, +5% to Maximum' }
]

export function isMageblood (item: ParsedItem): boolean {
  return item.info.refName === 'Mageblood'
}

// The legacies on the belt, each with how many times it rolled.
export function legacyCounts (item: ParsedItem): Map<number, number> {
  const out = new Map<number, number>()
  for (const calc of item.statsByType) {
    if (calc.stat.ref !== LEGACY_REF) continue
    for (const src of calc.sources) {
      const id = src.stat.roll?.value
      if (typeof id === 'number') out.set(id, (out.get(id) ?? 0) + 1)
    }
  }
  return out
}

// The lookup as the price check opens it: the belt's legacies ticked, its
// copies counted. A Mageblood checked by name (Ctrl+Space) has none: it opens
// empty.
export function initMageblood (item: ParsedItem): MagebloodFilter {
  const counts = legacyCounts(item)
  const lines = [...counts.values()].reduce((a, b) => a + b, 0)
  return { picks: [...counts.keys()].sort((a, b) => a - b), extra: lines - counts.size, copiesOf: 'picks', disabled: false }
}

// Most extra copies the ticks leave room for.
export function maxExtra (filter: MagebloodFilter): number {
  return Math.max(0, LEGACY_SLOTS - Math.max(1, filter.picks.length))
}

const legacyId = (id: number) => `${LEGACY_STAT}|${id}`

type StatGroup = TradeRequest['query']['stats'][number]

// The trade site's stat groups for the lookup: the ticks go in the And
// group, the copies in a count group of their own.
export function magebloodGroups (filter: MagebloodFilter): { and: StatGroup['filters'], groups: StatGroup[] } {
  if (filter.disabled) return { and: [], groups: [] }
  const picks = filter.picks.slice(0, LEGACY_SLOTS)
  const and = picks.map(id => ({ id: legacyId(id), disabled: false }))
  const extra = Math.min(filter.extra, maxExtra(filter))
  if (extra <= 0) return { and, groups: [] }
  // With no ticks, "copies of your picks" has nothing to copy: any legacy.
  if (filter.copiesOf === 'picks' && picks.length) {
    return {
      and,
      groups: [{
        type: 'count',
        value: { min: extra },
        filters: picks.flatMap(id => [2, 3, 4].map(min => ({ id: legacyId(id), value: { min }, disabled: false })))
      }]
    }
  }
  return {
    and,
    groups: [{
      type: 'count',
      value: { max: LEGACY_SLOTS - extra },
      filters: LEGACIES.map(l => ({ id: legacyId(l.id), disabled: false }))
    }]
  }
}

// Price check presets: the lookup takes the legacy rows' place.
export function useMagebloodLookup (item: ParsedItem, filters: ItemFilters, stats: FilterOrGroup[]): FilterOrGroup[] {
  if (!isMageblood(item)) return stats
  filters.mageblood = initMageblood(item)
  return stats.filter(s => s.group || (s as StatFilter).statRef !== LEGACY_REF)
}

// Into the request, beside the price check's own groups.
export function magebloodRequest (query: TradeRequest['query'], filters: ItemFilters) {
  if (!filters.mageblood) return
  const { and, groups } = magebloodGroups(filters.mageblood)
  if (!and.length && !groups.length) return
  query.stats[0].filters.push(...and)
  query.stats.push(...groups)
}
