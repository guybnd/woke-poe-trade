import type { NewsItem } from '../news'

// One line per game: each has its own sample for Show me.
export default [
  { id: 'map-search-numbers', since: '2.0.3', games: ['poe1'], wmType: 'price-check', topic: 'Maps', name: 'Price check', note: 'New: drag or scroll a map\'s numbers past its own, and sort the mod list by your ratings' },
  { id: 'map-search-numbers-poe2', since: '2.0.3', games: ['poe2'], wmType: 'price-check', topic: 'Maps', name: 'Price check', note: 'New: drag or scroll a waystone\'s numbers past its own, sort mods by what they add, and save your searches' },
  { id: 'bulk-least', since: '2.0.3', games: ['poe1', 'poe2'], wmType: 'price-check', topic: 'Prices & search', name: 'Price check', note: 'New: Search bulk shows sellers with 5 or more. Scroll or drag its number to change how many' }
] satisfies NewsItem[]
