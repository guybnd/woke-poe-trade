// Ctrl+Space's PoE 2 answers that aren't items (WOKEPOET-803), a provider
// (registry.ts): the next launch's countdown, the league's day, and PoE 2's
// recipe (the Reforging Bench, Forgemaster's Bench from 1.0). The web search
// is item-lookup/poe2/search.ts; PoE 1's own answers stay PoE 1's.
import { GAME_PROFILES } from '../../game-profile'
import { poe2LeagueStart } from '@/web/background/poe2/league-dates'
import type { Lookup, LookupCard } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

// A phrase's start with at least its first word in full, as PoE 1's countdowns.
function wanted (query: string, phrases: readonly string[]): boolean {
  const q = query.trim().toLowerCase().replace(/\s+/g, ' ')
  return phrases.some(p => p.startsWith(q) && q.length >= p.split(' ')[0].length)
}

const LEAGUE_WORDS = ['league start', 'league end', 'league day', 'league timer', 'next league', 'countdown', '1.0 launch', 'launch']

// PoE 2's 1.0 and its new league: 11 December 2026, 11 am Pacific (GGG's launch
// FAQ). Move it when the next launch is announced.
export const NEXT_POE2 = { name: 'Path of Exile 2 1.0', at: Date.UTC(2026, 11, 11, 19), source: 'https://pathofexile2.com/news/93' }
const RECIPE_WORDS = ['vendor recipe', 'recipe', 'reforge', 'reforging bench', 'forgemaster\'s bench', '3 to 1', 'three to one']

export const poe2Answers: Lookup = (query, ctx) => {
  const out: LookupCard[] = []
  if (wanted(query, LEAGUE_WORDS)) {
    // Whole days, then hours, then minutes left.
    const left = NEXT_POE2.at - ctx.now
    if (left > 0) {
      const [n, unit] = left >= 2 * 86400e3 ? [Math.floor(left / 86400e3), 'day'] : left >= 3600e3 ? [Math.floor(left / 3600e3), 'hour'] : [Math.ceil(left / 60e3), 'minute']
      out.push({
        id: 'poe2:next-league',
        group: 'Countdowns',
        name: `${NEXT_POE2.name} launches in ${n} ${unit}${n === 1 ? '' : 's'}`,
        sub: 'Launch countdown',
        icon: 'fas fa-flag-checkered',
        sections: [{ rows: [{ label: 'Launches', value: `${new Date(NEXT_POE2.at).toLocaleString('en-GB', { weekday: 'short', day: 'numeric', month: 'long', hour: '2-digit', minute: '2-digit' })}, your time` }] }],
        actions: [{ label: 'Launch FAQ', url: NEXT_POE2.source }]
      })
    }
    // The league's age, as PoE 1's card. PoE 2's league list gives no start:
    // it comes from our own table (background/poe2/league-dates.ts), which
    // also knows an HC league's.
    const league = ctx.league
    const start = league ? league.startedAt ?? poe2LeagueStart(league.name) : null
    if (league && start != null && start <= ctx.now && ctx.now - start < 200 * 86400e3) {
      const day = Math.floor((ctx.now - start) / 86400e3) + 1
      out.push({
        id: 'poe2:league-day',
        group: 'Countdowns',
        name: `Day ${day} of ${league.name}`,
        sub: 'League age',
        icon: 'fas fa-calendar-day',
        sections: [{
          rows: [
            { label: 'Started', value: new Date(start).toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric' }) },
            { label: 'Ends', value: 'Not announced yet. GGG usually says a few weeks ahead.', dim: true }
          ]
        }],
        actions: [{ label: 'Announcements', url: 'https://pathofexile2.com/news' }]
      })
    }
  }
  if (wanted(query, RECIPE_WORDS)) out.push(REFORGE)
  return out
}

// PoE 2 has no vendor recipes: three items make one at the Reforging Bench
// (poe2wiki, 2026-11-30).
const REFORGE: LookupCard = {
  id: 'poe2:reforge',
  group: 'Vendor recipes',
  name: 'Forgemaster\'s Bench: three items into one',
  sub: "PoE 2's recipe (the Reforging Bench before 1.0)",
  icon: 'fas fa-hammer',
  sections: [
    { label: 'Put in', text: ['Three identified items of the same base type and rarity (a unique: the same unique). Not normal gear, corrupted or mirrored items; waystones can be normal.'] },
    { label: 'Get', text: ['One item of that base and rarity, at the lowest item level of the three, with new mods, sockets and quality. Socketed runes are lost.'] },
    { label: 'Where', text: ['In town and your hideout, once you hand The Hammer of Kamasa to Oswald in Act 3 (Treasures of Utzaal).'] }
  ],
  actions: [{ label: 'poe2wiki', url: `${GAME_PROFILES.poe2.wiki}Reforging_Bench` }]
}

export const provider: Poe2SearchProvider = { id: 'answers', order: 40, lookup: () => poe2Answers }
