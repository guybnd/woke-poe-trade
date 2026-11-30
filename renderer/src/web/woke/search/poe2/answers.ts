// Ctrl+Space's PoE 2 answers that aren't items (WOKEPOET-803), a provider
// (registry.ts): the 1.0 launch countdown, PoE 2's recipe (the Reforging Bench)
// and a poe2wiki search. PoE 1's own (lookups/answers.ts) stay PoE 1's. No
// league-day count: PoE 2's league list has no start dates.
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
export const NEXT_POE2 = { name: 'Path of Exile 2 1.0', year: 2026, month: 11, day: 11 }
const RECIPE_WORDS = ['vendor recipe', 'recipe', 'reforge', 'reforging bench', '3 to 1', 'three to one']

export const poe2Answers: Lookup = (query, ctx) => {
  const out: LookupCard[] = []
  if (wanted(query, LEAGUE_WORDS)) {
    // Calendar days on your clock to the announced day; no hour was given.
    const today = new Date(ctx.now)
    const n = Math.round((Date.UTC(NEXT_POE2.year, NEXT_POE2.month, NEXT_POE2.day) - Date.UTC(today.getFullYear(), today.getMonth(), today.getDate())) / 86400e3)
    if (n >= 0) {
      out.push({
        id: 'poe2:next-league',
        group: 'Countdowns',
        name: n > 0 ? `${NEXT_POE2.name} launches in ${n} day${n === 1 ? '' : 's'}` : `${NEXT_POE2.name} launches today`,
        sub: 'Launch countdown',
        icon: 'fas fa-flag-checkered',
        sections: [{ rows: [{ label: 'Launches', value: `${NEXT_POE2.day} December, GGG's date (no hour given)` }] }],
        actions: [{ label: 'Announcements', url: 'https://www.pathofexile.com/forum/view-forum/news' }]
      })
    }
  }
  if (wanted(query, RECIPE_WORDS)) out.push(REFORGE)
  const q = query.trim()
  if (q.length >= 2) {
    const enc = encodeURIComponent(q)
    const p = GAME_PROFILES.poe2
    for (const s of [
      // poe2db has no search page a link can open; item cards link its pages.
      { site: 'poe2wiki', url: `${p.wiki.replace(/wiki\/$/, '')}index.php?search=${enc}`, icon: 'fas fa-book' }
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
