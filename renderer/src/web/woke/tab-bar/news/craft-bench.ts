import type { NewsItem } from '../news'

export default [
  { id: 'craft-drag', since: '2.0.7', games: ['poe1', 'poe2'], wmType: 'woke-craft', name: 'Craft', note: 'New: drag a modifier from the lists onto the one it should replace' },
  { id: 'craft-outcomes', since: '2.0.7', games: ['poe1', 'poe2'], wmType: 'woke-craft', name: 'Craft', note: 'New: a corrupted item lists what the Vaal Orb could have made of it, and what still works on it' }
] satisfies NewsItem[]
