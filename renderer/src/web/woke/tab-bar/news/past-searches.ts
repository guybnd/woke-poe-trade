import type { NewsItem } from '../news'

export default [
  { id: 'past-searches', since: '2.0.4', games: ['poe1', 'poe2'], wmType: 'price-check', topic: 'Prices & search', name: 'Price check', note: 'New: the clock button opens your past searches. Point at one to see what it found, click to keep it' }
] satisfies NewsItem[]
