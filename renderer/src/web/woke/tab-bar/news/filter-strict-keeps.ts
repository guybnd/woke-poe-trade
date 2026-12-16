import type { NewsItem } from '../news'

export default [
  { id: 'loot-strict-keeps', since: '1.330.42', games: ['poe1', 'poe2'], wmType: 'woke-loot-filter', goto: 'editor', name: 'Loot filter', note: 'New: splinters, lifeforce, Expedition loot and drop tier 3+ rares show up to Very strict' },
  { id: 'loot-exceptional-uniques', since: '1.330.42', games: ['poe2'], wmType: 'woke-loot-filter', goto: 'editor', name: 'Loot filter', note: 'New: exceptional uniques count ×5 to ×50 their price and show up to Uber strict' }
] satisfies NewsItem[]
