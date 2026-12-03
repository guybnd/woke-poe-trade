import type { NewsItem } from '../news'

// No Show me: the chip sits on the trade listings, which need a live search.
export default [
  { id: 'price-check-beast-keep-only', since: '1.330.27', wmType: 'price-check', name: 'Price check', topic: 'Prices & search', note: 'New: Keep only on a beast\'s listings shows just the ones with a chance not to be used up at the Blood Altar' }
] satisfies NewsItem[]
