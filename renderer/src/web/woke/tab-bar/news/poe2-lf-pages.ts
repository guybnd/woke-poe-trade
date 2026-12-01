import type { NewsItem } from '../news'

export default [
  { id: 'loot-filter-poe2-pages', since: '1.330.26', games: ['poe2'], wmType: 'woke-loot-filter', goto: 'editor', name: 'Loot filter', note: 'New: in PoE 2, the filter editor has Your rules, History with undo, and Share codes' },
  { id: 'loot-filter-poe2-tiers', since: '1.330.26', games: ['poe2'], wmType: 'woke-loot-filter', goto: 'editor', name: 'Loot filter', note: 'New: in PoE 2, strictness follows your waystone tier: T1-T10 Semi-strict, T11-T15 Strict, T16+ Very strict' }
] satisfies NewsItem[]
