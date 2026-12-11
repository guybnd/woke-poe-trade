import type { NewsItem } from '../news'

export default [
  { id: 'price-check-poe2-open-affix', since: '1.330.32', games: ['poe2'], wmType: 'price-check', name: 'Price check', topic: 'Prices & search', note: 'New: in PoE 2, the open prefix or suffix row searches rares with a free slot' },
  { id: 'search-poe2-league-day', since: '1.330.32', games: ['poe2'], wmType: 'woke-search', name: 'Search', note: 'New: in PoE 2, "league" shows which day of the league it is, and Acts 5 and 6 zones can be searched' }
] satisfies NewsItem[]
