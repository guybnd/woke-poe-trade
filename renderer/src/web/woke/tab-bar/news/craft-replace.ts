import type { NewsItem } from '../news'

export default [
  { id: 'craft-replace', since: '2.0.7', games: ['poe1', 'poe2'], wmType: 'woke-craft', name: 'Craft', note: 'New: click a tier, then the modifier it replaces, or right-click one to replace it. The new totals show first' },
  { id: 'craft-ways', since: '2.0.7', games: ['poe1', 'poe2'], wmType: 'woke-craft', name: 'Craft', note: 'New: right-click a modifier in the lists to see what can bring it with one use, the best chance first' }
] satisfies NewsItem[]
