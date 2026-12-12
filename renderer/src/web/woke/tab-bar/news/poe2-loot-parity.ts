import type { NewsItem } from '../news'

export default [
  { id: 'loot-poe2-gear-tab', since: '1.330.34', games: ['poe2'], wmType: 'woke-loot-filter', goto: 'editor', name: 'Loot filter', note: 'New: in PoE 2, the Gear tab scores rares, ranks bases and sets charms and life and mana flasks' },
  { id: 'loot-offhand-chips', since: '1.330.34', games: ['poe1', 'poe2'], wmType: 'woke-loot-filter', goto: 'editor', name: 'Loot filter', note: 'New: pick the off-hands you see while levelling (shields, foci, quivers), or let them follow your weapons' }
] satisfies NewsItem[]
