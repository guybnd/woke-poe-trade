import type { NewsItem } from '../news'

export default [
  { id: 'unique-as-unidentified', since: '2.0.6', games: ['poe1', 'poe2'], wmType: 'price-check', topic: 'Prices & search', name: 'Price check', note: 'New: on an identified unique, Unidentified searches for it as it drops' }
] satisfies NewsItem[]
