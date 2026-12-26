import type { NewsItem } from '../news'

// One line per game: each has its own sample for Show me.
export default [
  { id: 'map-search-box', since: '2.0.2', games: ['poe1'], wmType: 'price-check', topic: 'Maps', name: 'Price check', note: 'New: search maps by what you farm, with Must have and Never lists. Pick Map in Ctrl search to start blank' },
  { id: 'map-search-box-poe2', since: '2.0.2', games: ['poe2'], wmType: 'price-check', topic: 'Maps', name: 'Price check', note: 'New: search waystones by what you farm, with Must have and Never lists. Pick one in Ctrl search to start blank' }
] satisfies NewsItem[]
