import type { NewsItem } from '../news'

export default [
  { id: 'loot-filter-poe2-new-bases', since: '1.330.32', games: ['poe2'], wmType: 'woke-loot-filter', goto: 'editor', name: 'Loot filter', note: 'New: in PoE 2, 1.0\'s new rare bases get estimated ranks; swords, daggers, axes and flails follow Strictness' },
  { id: 'loot-filter-poe2-safety', since: '1.330.32', games: ['poe2'], wmType: 'woke-loot-filter', goto: 'editor', name: 'Loot filter', note: 'New: in PoE 2, anything poe.ninja prices over your line shows even when the filter would hide it' }
] satisfies NewsItem[]
