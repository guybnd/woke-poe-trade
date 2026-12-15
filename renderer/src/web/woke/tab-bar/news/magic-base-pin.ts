import type { NewsItem } from '../news'

export default [
  { id: 'price-check-magic-base', since: '1.330.40', wmType: 'price-check', name: 'Price check', topic: 'Prices & search', note: 'New: a magic item remembers if you searched its base or its category; right-click its name for all groups' },
  { id: 'price-check-magic-base-poe2', since: '1.330.40', games: ['poe2'], wmType: 'price-check', name: 'Price check', topic: 'Prices & search', note: 'New: a magic item remembers if you searched its base or its category; right-click its name for all groups' }
] satisfies NewsItem[]
