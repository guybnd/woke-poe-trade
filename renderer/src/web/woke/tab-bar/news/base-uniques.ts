import type { NewsItem } from '../news'

export default [
  { id: 'price-check-base-uniques', since: '1.330.35', wmType: 'price-check', name: 'Price check', topic: 'Related', note: 'New: a magic or rare base lists the uniques it can become, with prices, as a normal one does' },
  { id: 'price-check-base-uniques-poe2', since: '1.330.35', games: ['poe2'], wmType: 'price-check', name: 'Price check', topic: 'Related', note: 'New: a normal, magic or rare base lists the uniques it can become, priced, beside the price check' }
] satisfies NewsItem[]
