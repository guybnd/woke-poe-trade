import type { NewsItem } from '../news'

export default [
  { id: 'price-check-poe2-edps', since: '1.330.32', games: ['poe2'], wmType: 'price-check', name: 'Price check', topic: 'Prices & search', note: 'Fixed: in PoE 2, weapons with fire, cold or lightning damage search by elemental and total DPS, and physical maces, flails and talismans by physical DPS' },
  { id: 'price-check-poe2-open-affix', since: '1.330.32', games: ['poe2'], wmType: 'price-check', name: 'Price check', topic: 'Prices & search', note: 'New: in PoE 2, the open prefix or suffix row searches rares with a free slot' },
  { id: 'search-poe2-prices', since: '1.330.32', games: ['poe2'], wmType: 'woke-search', name: 'Search', note: 'Fixed: in PoE 2, omens, essences, runes, uncut gems and "1 div in ex" show prices, and an item shows its 24h and 7d change' },
  { id: 'search-poe2-league-day', since: '1.330.32', games: ['poe2'], wmType: 'woke-search', name: 'Search', note: 'New: in PoE 2, "league" shows which day of the league it is, and Acts 5 and 6 zones can be searched' }
] satisfies NewsItem[]
