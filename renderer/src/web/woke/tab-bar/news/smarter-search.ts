import type { NewsItem } from '../news'

export default [
  { id: 'price-check-add-mod-build', since: '1.330.47', wmType: 'price-check', name: 'Price check', topic: 'Prices & search', note: 'New: Add a mod lists your build\'s stats first, or popular ones when no build is in use' },
  { id: 'price-check-add-mod-build-poe2', since: '1.330.47', games: ['poe2'], wmType: 'price-check', name: 'Price check', topic: 'Prices & search', note: 'New: Add a mod lists your build\'s stats first, or popular ones when no build is in use' },
  { id: 'price-check-tablet-uses-poe2', since: '1.330.47', games: ['poe2'], wmType: 'price-check', name: 'Price check', topic: 'Prices & search', note: 'New: a Uses box on tablets, so a 10-use tablet is not priced against 1-use ones' },
  { id: 'search-affix-names', since: '1.330.47', games: ['poe1', 'poe2'], wmType: 'woke-search', name: 'Search', note: 'New: type an affix name with a base or gear type, like dictator bow, to search trade for that tier' },
  { id: 'search-trade-max-level', since: '1.330.47', games: ['poe1', 'poe2'], wmType: 'woke-search', name: 'Search', note: 'New: max level 30 in a trade search finds only gear a level 30 can wear; dps works too' },
  { id: 'trade-searches-levelling', since: '1.330.47', games: ['poe1', 'poe2'], wmType: 'woke-trade-searches', goto: 'list', name: 'Trade searches', note: 'New: a Levelling folder with ready-made searches for level 30, level 60 and cheap uniques' }
] satisfies NewsItem[]
