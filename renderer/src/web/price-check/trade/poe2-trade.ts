// PoE 2's trade site (WOKEPOET-732): same JSON as PoE 1's, at /trade2 with
// the "poe2" realm in the path, and a few filter groups laid out differently.
// Price check builds a PoE 1 request as always; in PoE 2 it is rewritten here
// just before it is sent. Every function is a no-op in PoE 1.
import { isPoe2Data } from '@/assets/data'
import type { TradeRequest } from './pathofexile-trade'

type Kind = 'search' | 'exchange'

// The API paths. PoE 1: /api/trade/search/<league>; PoE 2:
// /api/trade2/search/poe2/<league>.
export function tradeApiPath (kind: Kind | 'fetch' | 'whisper', league?: string, poe2 = isPoe2Data()): string {
  if (!poe2) return league != null ? `/api/trade/${kind}/${league}` : `/api/trade/${kind}`
  return league != null ? `/api/trade2/${kind}/poe2/${league}` : `/api/trade2/${kind}`
}

// The trade site's pages, opened in the browser.
export function tradeSitePath (kind: Kind, league: string, poe2 = isPoe2Data()): string {
  return poe2 ? `/trade2/${kind}/poe2/${league}` : `/trade/${kind}/${league}`
}

// Category ids PoE 1 and PoE 2 spell differently.
const CATEGORY_RENAMES: Record<string, string> = { 'map': 'map.waystone', 'azmeri.charm': 'flask.charm' }

// Filters PoE 2's site has, by group, and where PoE 1's go there.
const MOVES: Record<string, Record<string, [group: string, key: string]>> = {
  armour_filters: { ar: ['equipment_filters', 'ar'], ev: ['equipment_filters', 'ev'], es: ['equipment_filters', 'es'], block: ['equipment_filters', 'block'], ward: ['equipment_filters', 'ward'] },
  weapon_filters: { dps: ['equipment_filters', 'dps'], pdps: ['equipment_filters', 'pdps'], edps: ['equipment_filters', 'edps'], crit: ['equipment_filters', 'crit'], aps: ['equipment_filters', 'aps'] },
  misc_filters: {
    ilvl: ['type_filters', 'ilvl'],
    quality: ['type_filters', 'quality'],
    corrupted: ['misc_filters', 'corrupted'],
    fractured_item: ['misc_filters', 'fractured_item'],
    gem_level: ['misc_filters', 'gem_level'],
    stack_size: ['misc_filters', 'stack_size'],
    identified: ['misc_filters', 'identified'],
    mirrored: ['misc_filters', 'mirrored'],
    // PoE 2's own (filters/poe2/rows.ts)
    gem_sockets: ['misc_filters', 'gem_sockets'],
    sanctified: ['misc_filters', 'sanctified']
  },
  req_filters: { lvl: ['req_filters', 'lvl'] },
  equipment_filters: { spirit: ['equipment_filters', 'spirit'], rune_sockets: ['equipment_filters', 'rune_sockets'] },
  map_filters: {
    map_tier: ['map_filters', 'map_tier'],
    map_packsize: ['map_filters', 'map_packsize'],
    map_iir: ['map_filters', 'map_iir'],
    map_bonus: ['map_filters', 'map_bonus'],
    map_magic_monsters: ['map_filters', 'map_magic_monsters'],
    map_rare_monsters: ['map_filters', 'map_rare_monsters'],
    map_revives: ['map_filters', 'map_revives'],
    area_level: ['misc_filters', 'area_level']
  },
  type_filters: { category: ['type_filters', 'category'], rarity: ['type_filters', 'rarity'] },
  trade_filters: { price: ['trade_filters', 'price'], collapse: ['trade_filters', 'collapse'], indexed: ['trade_filters', 'indexed'] }
}

type Groups = Record<string, { filters: Record<string, unknown>, disabled?: boolean } | undefined>

// Option stats ("+# to Level of all # Skills", "Upgrades Radius to #") whose
// filter must name one option by its own id: PoE 2's site lists each option as
// "<id>|<option>" and quietly matches nothing for "<id>" with the option as a
// value. The others still take the option as a value, and do so for an option
// the site's list lacks (a fractured "Allocates #" no one has listed yet),
// where an "<id>|<option>" it doesn't know fails the whole search. Checked live
// by `node scripts/poe2-trade-sync.mjs probe`, which reads this list.
export const POE2_OPTION_BY_ID = ['stat_448592698', 'stat_3891355829', 'stat_264262054', 'stat_3831171903']

type StatGroups = TradeRequest['query']['stats']
function optionIds (stats: StatGroups): StatGroups {
  return stats.map(group => ({
    ...group,
    filters: group.filters.map(f => {
      const option = f.value?.option
      if (option == null || f.id.includes('|') || !POE2_OPTION_BY_ID.includes(f.id.slice(f.id.indexOf('.') + 1))) return f
      const value = { ...f.value }
      delete value.option
      return { ...f, id: `${f.id}|${option}`, value }
    })
  }))
}

// The PoE 1 request, laid out for PoE 2's site. Filters PoE 2 has no place for
// (sockets and links, heist, sentinel, blight, foulborn...) are left out, so a
// search never fails on them. Stats keep their ids (PoE 2's data gives them
// PoE 2's trade ids already), but for the option stats above.
export function toPoe2Request (req: TradeRequest): TradeRequest {
  const groups = (req.query.filters ?? {}) as Groups
  const out: Groups = {}
  for (const [group, value] of Object.entries(groups)) {
    const moves = MOVES[group]
    if (!value || !moves) continue
    for (const [key, filter] of Object.entries(value.filters ?? {})) {
      const to = moves[key]
      if (!to) continue
      const [toGroup, toKey] = to
      const target = out[toGroup] ??= { filters: {} }
      target.filters[toKey] = filter
    }
  }
  const category = out.type_filters?.filters.category as { option?: string } | undefined
  if (category?.option && CATEGORY_RENAMES[category.option]) {
    out.type_filters!.filters.category = { ...category, option: CATEGORY_RENAMES[category.option] }
  }
  // PoE 1's "Chaos or Divine" price has no PoE 2 match: any currency instead.
  // A floor (Pricier's min) stays: only the option goes.
  const price = out.trade_filters?.filters.price as { option?: string, min?: number, max?: number } | undefined
  if (price?.option === 'chaos_divine') {
    const range = { ...price }
    delete range.option
    if (range.min != null || range.max != null) out.trade_filters!.filters.price = range
    else delete out.trade_filters!.filters.price
  }
  return { ...req, query: { ...req.query, stats: optionIds(req.query.stats ?? []), filters: out as TradeRequest['query']['filters'] } }
}

export function forActiveGame (req: TradeRequest, poe2 = isPoe2Data()): TradeRequest {
  return poe2 ? toPoe2Request(req) : req
}

// PoE 2's league for a fresh profile (Guy's pick P11 A, 2026-12-01): the current
// challenge league (1.0's, GGG's launch FAQ) when the list has it; else none, and the usual rule (the second
// listed) picks.
export const POE2_FIRST_LEAGUE = 'Conquerors of Wraeclast'
// When it opened: 11 December 2026, 11 am Pacific (GGG's launch FAQ, pathofexile2.com/news/93).
export const POE2_FIRST_LEAGUE_AT = Date.UTC(2026, 11, 11, 19)
export function poe2FirstLeague (ids: readonly string[]): string | undefined {
  return ids.includes(POE2_FIRST_LEAGUE) ? POE2_FIRST_LEAGUE : undefined
}

// /api/trade2/data/leagues: { result: [{ id, realm, text }] }. PoE 2's trade
// leagues, Standard first, then the challenge league, the way PoE 1's list
// reads: a saved league that's gone falls back to the second. A challenge
// league's hardcore twin ("HC Conquerors of Wraeclast") is listed after the
// softcore ones, as PoE 1 lists its challenge hardcore league; permanent
// Hardcore and SSF leagues are left out, as in PoE 1.
const isChallengeHc = (id: string) => id.startsWith('HC ')
const rank = (id: string) => isChallengeHc(id) ? 3 : id === 'Standard' ? 0 : id === POE2_FIRST_LEAGUE ? 1 : 2
export function poe2Leagues (json: unknown): string[] {
  const result = (json as { result?: Array<{ id?: unknown, realm?: unknown }> } | null)?.result ?? []
  return result
    .filter(l => typeof l.id === 'string' && l.realm === 'poe2')
    .map(l => l.id as string)
    .filter(id => !/SSF|solo self/i.test(id) && (isChallengeHc(id) || !/hardcore|\bHC\b/i.test(id)))
    .sort((a, b) => rank(a) - rank(b))
}
