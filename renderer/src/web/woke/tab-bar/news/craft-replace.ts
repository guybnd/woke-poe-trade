import type { NewsItem } from '../news'

export default [
  { id: 'craft-replace', since: '2.0.7', games: ['poe1', 'poe2'], wmType: 'woke-craft', name: 'Craft', note: 'New: click a tier, then the modifier it should replace, or right-click a modifier for “Replace with…”. The new totals show before you do it' },
  { id: 'craft-ways', since: '2.0.7', games: ['poe1', 'poe2'], wmType: 'woke-craft', name: 'Craft', note: 'New: right-click a modifier in the lists to see what can bring it with one use, the best chance first' }
] satisfies NewsItem[]
