import type { NewsItem } from '../news'

// The Risky line has no Show me: a sample map would be rated by your own ratings, so it may have none.
export default [
  { id: 'tablet-search-poe2', since: '2.0.3', games: ['poe2'], wmType: 'price-check', topic: 'Maps', name: 'Price check', note: 'New: search tablets by type and mods. High value mods start in the search, and you can save your searches' },
  { id: 'map-risky-list', since: '2.0.3', games: ['poe1', 'poe2'], wmType: 'price-check', topic: 'Maps', name: 'Price check', note: 'New: press the Safe or Risky line of a map to see the mods behind it, and press a rating to change it' }
] satisfies NewsItem[]
