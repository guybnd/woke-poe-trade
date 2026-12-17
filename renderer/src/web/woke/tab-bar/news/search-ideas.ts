import type { NewsItem } from '../news'

// Ctrl+Space's new lists (Guy's picks, 17 Dec). Each "Show me" runs its sample search (news-demos.ts).
export default [
  { id: 'search-unique-lists', since: '1.330.42', games: ['poe1', 'poe2'], wmType: 'woke-search', name: 'Search', note: 'New: "unique crossbow" lists every crossbow unique, priced; "uniques lvl 30" those you can wear by then' },
  { id: 'search-chase-budget', since: '1.330.42', games: ['poe1', 'poe2'], wmType: 'woke-search', name: 'Search', note: 'New: "chase weapons" shows the priciest uniques; "bow under 5 div" what fits your budget' },
  { id: 'search-bases-mods', since: '1.330.42', games: ['poe1', 'poe2'], wmType: 'woke-search', name: 'Search', note: 'New: "crossbow bases" and "ring mods" list bases and mods with tiers, essence and desecrated mods on chips' },
  { id: 'search-skill-lists', since: '1.330.42', games: ['poe1', 'poe2'], wmType: 'woke-search', name: 'Search', note: 'New: "crossbow skills" and "fire spells" list the gems for a weapon or tag' },
  { id: 'search-stat-sources', since: '1.330.42', games: ['poe1', 'poe2'], wmType: 'woke-search', name: 'Search', note: 'New: "spirit" or "crit chance" shows which gear and bases can roll it, best tier first' },
  { id: 'search-trade-words', since: '1.330.42', games: ['poe1', 'poe2'], wmType: 'woke-search', name: 'Search', note: 'New: "trade ring 70 life 30 fire res" opens that trade search' },
  { id: 'search-passive-lists', since: '1.330.42', games: ['poe1', 'poe2'], wmType: 'woke-search', name: 'Search', note: 'New: "keystones" lists them all; an ascendancy\'s name lists its notables' },
  { id: 'search-charms-poe2', since: '1.330.42', games: ['poe2'], wmType: 'woke-search', name: 'Search', note: 'New: "charms" lists every charm with what sets it off and what it does' },
  { id: 'search-quality', since: '1.330.42', games: ['poe1', 'poe2'], wmType: 'woke-search', name: 'Search', note: 'New: "quality ring" lists the catalysts for it, priced; "catalyst life" the one for life' },
  { id: 'search-regex-words', since: '1.330.42', games: ['poe1', 'poe2'], wmType: 'woke-search', name: 'Search', note: 'New: "regex movement speed 25" gives a stash search string to copy' }
] satisfies NewsItem[]
