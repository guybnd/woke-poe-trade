import type { NewsItem } from '../news'

export default [
  { id: 'search-map-cards-poe2', since: '1.330.26', games: ['poe2'], wmType: 'woke-search', name: 'Search', note: 'New: in PoE 2, a map\'s name or its boss\'s gives the map\'s boss, rules and your runs this league' },
  { id: 'search-essences-poe2', since: '1.330.26', games: ['poe2'], wmType: 'woke-search', name: 'Search', note: 'New: in PoE 2, "life boots" or "fire res ring" lists the essences that add it, each tier priced' },
  { id: 'search-vaal-outcomes-poe2', since: '1.330.26', games: ['poe2'], wmType: 'woke-search', name: 'Search', note: 'New: in PoE 2, "vaal boots" lists every enchantment a Vaal Orb can add to boots' },
  { id: 'search-waystone-dangers-poe2', since: '1.330.26', games: ['poe2'], wmType: 'woke-search', name: 'Search', note: 'New: in PoE 2, "dangerous waystone mods" lists the build weaknesses Map mods rates, with your ratings' },
  { id: 'search-things-to-try-poe2', since: '1.330.26', games: ['poe2'], wmType: 'woke-search', name: 'Search', note: 'New: in PoE 2, "?" and the empty search box show things to try' },
  { id: 'map-mods-poe2-presets', since: '1.330.26', games: ['poe2'], wmType: 'woke-map-mods', goto: 'maps', name: 'Map mods', note: 'New: build weakness presets on the Waystones tab rate a group of waystone mods at once' }
] satisfies NewsItem[]
