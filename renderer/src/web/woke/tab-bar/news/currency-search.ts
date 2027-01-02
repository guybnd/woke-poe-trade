import type { NewsItem } from '../news'

export default [
  { id: 'currency-search', since: '2.0.12', games: ['poe1', 'poe2'], wmType: 'price-check', topic: 'Prices & search', name: 'Price check', note: 'New: the Currency button searches for listings in that currency' },
  { id: 'type-to-search-mods', since: '2.0.12', games: ['poe1', 'poe2'], wmType: 'price-check', topic: 'Prices & search', name: 'Price check', note: 'New: Type to Search Mods can be turned off in the gear' }
] satisfies NewsItem[]
