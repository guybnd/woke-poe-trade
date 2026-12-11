import type { NewsItem } from '../news'

export default [
  { id: 'loot-filter-poe2-altf-why', since: '1.330.32', games: ['poe2'], wmType: 'woke-loot-filter', goto: 'editor', name: 'Loot filter', note: 'New: in PoE 2, Alt+F shows why: the rule\'s conditions ticked, where it lands at each strictness, and its price' },
  { id: 'loot-filter-poe2-altf-rank', since: '1.330.32', games: ['poe2'], wmType: 'woke-loot-filter', goto: 'editor', name: 'Loot filter', note: 'New: in PoE 2, Alt+F on a rare sets its gear rank, and on an unidentified unique lists what it can be' },
  { id: 'loot-filter-poe2-altf-keys', since: '1.330.32', games: ['poe2'], wmType: 'woke-loot-filter', goto: 'editor', name: 'Loot filter', note: 'New: in PoE 2, Alt+F has quick keys 1-5 (hide, lower, raise, its own rule, always show) and Undo with Ctrl + Z' },
  { id: 'loot-filter-poe2-ns-auto', since: '1.330.32', games: ['poe2'], wmType: 'woke-loot-filter', goto: 'editor', name: 'Loot filter', note: 'New: in PoE 2, a newer NeverSink filter updates by itself, your changes kept, and the dock says so' }
] satisfies NewsItem[]
