import type { NewsItem } from '../news'

// Ctrl+Space's quick answers, round 2 (Guy's B picks, 17 Dec). Each "Show me" runs its sample search (news-demos.ts).
export default [
  { id: 'search-weapon-dps', since: '1.330.42', games: ['poe1', 'poe2'], wmType: 'woke-search', name: 'Search', note: 'New: "dps 45-87 1.5" works out a weapon\'s DPS; "+ 10-20" adds elemental damage' },
  { id: 'search-xp-penalty', since: '1.330.42', games: ['poe1', 'poe2'], wmType: 'woke-search', name: 'Search', note: 'New: "xp 92 t16" shows the experience you keep at your level in that tier' },
  { id: 'search-price-history', since: '1.330.42', games: ['poe1', 'poe2'], wmType: 'woke-search', name: 'Search', note: 'New: "mageblood history" shows today\'s price, yesterday\'s and a week ago' },
  { id: 'search-compare', since: '1.330.42', games: ['poe1', 'poe2'], wmType: 'woke-search', name: 'Search', note: 'New: "mageblood vs headhunter" puts two items side by side: price, base and mods' }
] satisfies NewsItem[]
