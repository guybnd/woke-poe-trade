import type { NewsItem } from '../news'

export default [
  { id: 'price-unit-pick', since: '1.330.44', wmType: 'price-check', name: 'Price check', topic: 'Prices & search', note: 'New: right-click any price to read every price in chaos or divines' },
  { id: 'price-unit-pick-poe2', since: '1.330.44', games: ['poe2'], wmType: 'price-check', name: 'Price check', topic: 'Prices & search', note: 'New: right-click any price to read every price in exalts, chaos or divines' }
] satisfies NewsItem[]
