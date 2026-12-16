import type { NewsItem } from '../news'

export default [
  { id: 'craft-slam', since: '1.330.41', games: ['poe1', 'poe2'], wmType: 'woke-craft', name: 'Craft', note: 'New: pick up a currency and click the item to use it, as in game' },
  { id: 'craft-divine', since: '1.330.41', games: ['poe1', 'poe2'], wmType: 'woke-craft', name: 'Craft', note: 'New: the Divine Orb shows each roll in its range and what a reroll does to DPS, defences and resistances' },
  { id: 'craft-edit-mods', since: '1.330.41', games: ['poe1', 'poe2'], wmType: 'woke-craft', name: 'Craft', note: 'New: click a mod on the item for its tiers; right-click to remove, fracture, reroll or change its tier' }
] satisfies NewsItem[]
