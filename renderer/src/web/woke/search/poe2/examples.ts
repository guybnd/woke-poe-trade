// PoE 2's things to try (the empty box, "?" and the placeholder), as PoE 1's
// (lookups/examples.ts). Read by registry.ts, so PoE 1 never loads them. Each
// one answers in PoE 2 (testing/e2e/poe2-search-parity.spec.ts runs them).
import type { Example } from '../lookups/examples'

export const POE2_EXAMPLES: Example[] = [
  { query: 'headhunter', shows: 'poe.ninja price, mods and where it drops', icon: 'fas fa-coins' },
  { query: '1 div in ex', shows: 'Value in exalts', icon: 'fas fa-calculator', live: true },
  { query: '2 div + 30 ex', shows: 'Sums with currency at poe.ninja prices', icon: 'fas fa-calculator', live: true },
  { query: 'burial bog', shows: 'Its boss and your runs this league', icon: 'fas fa-map' },
  { query: 'waystone mods more rarity', shows: 'Waystone mods that add rarity, best first', icon: 'fas fa-scroll' },
  { query: 'exalted', shows: 'Omens for an Exalted Orb, priced', icon: 'fas fa-eye' },
  { query: 'life boots', shows: 'Essences that add life to boots, each tier priced', icon: 'fas fa-flask' },
  { query: 'vaal boots', shows: 'Every enchantment a Vaal Orb can add to boots', icon: 'fas fa-skull' },
  { query: 'dangerous waystone mods', shows: 'Build weaknesses, with your ratings', icon: 'fas fa-skull-crossbones' },
  { query: 'unid gold ring', shows: 'Every unique it can be, priced', icon: 'fas fa-question' },
  { query: 'item rarity', shows: 'Every unique with that mod, priced', icon: 'fas fa-list' },
  { query: 'breach', shows: 'What its panel prices, best first', icon: 'fas fa-circle-notch' },
  { query: 'atlas', shows: 'Your maps, towers and highest tier this league', icon: 'fas fa-globe', tool: 'woke-session-analytics' },
  { query: 'death', shows: 'Your last death and the waystone\'s mods', icon: 'fas fa-skull-crossbones', tool: 'woke-session-analytics' },
  { query: 'league', shows: 'Which day of the league it is', icon: 'fas fa-calendar-day' },
  { query: 'keys', shows: 'Every hotkey you have set and every mouse trick', icon: 'fas fa-keyboard' },
  { query: 'a saved name or folder', shows: 'Your regexes, trade searches and PoB builds', icon: 'fas fa-bookmark', hint: true, title: 'Find your saved items' },
  { query: 'any words', shows: 'poe2wiki and poe2db search', icon: 'fas fa-book', hint: true }
]

export const POE2_PLACEHOLDER_TRIES = ['2 div + 30 ex', 'burial bog', 'life boots', 'vaal boots', 'exalted', 'headhunter', 'unid gold ring', 'keys']
export function poe2Placeholder (opens: number): string {
  return `Item, tool or setting. Try: ${POE2_PLACEHOLDER_TRIES[opens % POE2_PLACEHOLDER_TRIES.length]}`
}
