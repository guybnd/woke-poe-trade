import type { NewsItem } from '../news'

export default [
  { id: 'price-check-pin', since: '1.330.44', wmType: 'price-check', name: 'Price check', topic: 'Prices & search', note: 'New: pin a price check open to buy several from one search; Ctrl+D on empty space reopens your last check' },
  { id: 'price-check-pin-poe2', since: '1.330.44', games: ['poe2'], wmType: 'price-check', name: 'Price check', topic: 'Prices & search', note: 'New: pin a price check open to buy several from one search; Ctrl+D on empty space reopens your last check' }
] satisfies NewsItem[]
