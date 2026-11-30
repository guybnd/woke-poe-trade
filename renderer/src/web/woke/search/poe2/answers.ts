// Ctrl+Space's PoE 2 answers that aren't items (WOKEPOET-803), a provider
// (registry.ts): the league's day, PoE 2's recipe (the Reforging Bench) and a
// search of poe2wiki and poe2db. PoE 1's own (lookups/answers.ts) stay PoE 1's.
import { GAME_PROFILES } from '../../game-profile'
import type { Lookup, LookupCard } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

// A phrase's start with at least its first word in full, as PoE 1's countdowns.
function wanted (query: string, phrases: readonly string[]): boolean {
  const q = query.trim().toLowerCase().replace(/\s+/g, ' ')
  return phrases.some(p => p.startsWith(q) && q.length >= p.split(' ')[0].length)
}

const LEAGUE_WORDS = ['league start', 'league end', 'league day', 'league timer', 'next league', 'countdown', '1.0 launch', 'launch']

// PoE 2's 1.0 and its new league: the day only (no hour was given). Move it
// when the next launch is announced.
export const NEXT_POE2 = { name: 'Path of Exile 2 1.0', day: Date.UTC(2026, 11, 11) }
const RECIPE_WORDS = ['vendor recipe', 'recipe', 'reforge', 'reforging bench', '3 to 1', 'three to one']

export const poe2Answers: Lookup = (query, ctx) => {
  const out: LookupCard[] = []
  if (wanted(query, LEAGUE_WORDS) && NEXT_POE2.day + 86400e3 > ctx.now) {
    const n = Math.ceil((NEXT_POE2.day - ctx.now) / 86400e3)
    out.push({
      id: 'poe2:next-league',
      group: 'Countdowns',
      name: n > 0 ? `${NEXT_POE2.name} launches in ${n} day${n === 1 ? '' : 's'}` : `${NEXT_POE2.name} launches today`,
      sub: 'Launch countdown',
      icon: 'fas fa-flag-checkered',
      sections: [{ rows: [{ label: 'Launches', value: new Date(NEXT_POE2.day).toLocaleDateString(undefined, { weekday: 'short', day: 'numeric', month: 'short', timeZone: 'UTC' }) }] }],
      actions: [{ label: 'Announcements', url: 'https://www.pathofexile.com/forum/view-forum/news' }]
    })
  }
  const league = ctx.league
  // Standard started years ago: no day count.
  if (wanted(query, LEAGUE_WORDS) && league?.startedAt && league.startedAt <= ctx.now && ctx.now - league.startedAt < 200 * 86400e3) {
    out.push({
      id: 'poe2:league-day',
      group: 'Countdowns',
      name: `Day ${Math.floor((ctx.now - league.startedAt) / 86400e3) + 1} of ${league.name}`,
      sub: 'League age',
      icon: 'fas fa-calendar-day',
      sections: [{
        rows: [
          { label: 'Started', value: new Date(league.startedAt).toLocaleDateString() },
          { label: 'Ends', value: 'Not announced yet. GGG usually says a few weeks ahead.', dim: true }
        ]
      }],
      actions: [{ label: 'Announcements', url: 'https://www.pathofexile.com/forum/view-forum/news' }]
    })
  }
  if (wanted(query, RECIPE_WORDS)) out.push(REFORGE)
  const q = query.trim()
  if (q.length >= 2) {
    const enc = encodeURIComponent(q)
    const p = GAME_PROFILES.poe2
    for (const s of [
      { site: 'poe2wiki', url: `${p.wiki.replace(/wiki\/$/, '')}index.php?search=${enc}`, icon: 'fas fa-book' },
      { site: 'poe2db', url: `${p.poedb}us/search?q=${enc}`, icon: 'fas fa-database' }
    ]) {
      out.push({
        id: `web:${s.site}`,
        group: 'Search the web',
        name: `Search ${s.site} for "${q}"`,
        sub: 'Opens in your browser',
        icon: s.icon,
        sections: [{ text: [`Opens ${s.site}'s search with what you typed.`] }],
        actions: [{ label: `Open ${s.site}`, url: s.url }]
      })
    }
  }
  return out
}

// PoE 2 has no vendor recipes: three items make one at the Reforging Bench
// (poe2wiki, 2026-11-30).
const REFORGE: LookupCard = {
  id: 'poe2:reforge',
  group: 'Vendor recipes',
  name: 'Reforging Bench: three items into one',
  sub: "PoE 2's recipe",
  icon: 'fas fa-hammer',
  sections: [
    { label: 'Put in', text: ['Three identified items of the same base type and rarity (a unique: the same unique). Not normal gear, corrupted or mirrored items; waystones can be normal.'] },
    { label: 'Get', text: ['One item of that base and rarity, at the lowest item level of the three, with new mods, sockets and quality. Socketed runes are lost.'] },
    { label: 'Where', text: ['In town and your hideout, once you hand The Hammer of Kamasa to Oswald in Act 3 (Treasures of Utzaal).'] }
  ],
  actions: [{ label: 'poe2wiki', url: `${GAME_PROFILES.poe2.wiki}Reforging_Bench` }]
}

export const provider: Poe2SearchProvider = { id: 'answers', lookup: () => poe2Answers }
