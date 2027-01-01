import type { NewsItem } from '../news'

export default [
  { id: 'corrupted-quality', since: '2.0.10', games: ['poe2'], wmType: 'price-check', topic: 'Prices & search', name: 'Price check', note: 'Fixed: a corrupted item under 20% quality is searched with the DPS and defences it has, as the trade site counts it' }
] satisfies NewsItem[]
