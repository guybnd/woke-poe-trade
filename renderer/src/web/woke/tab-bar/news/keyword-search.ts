import type { NewsItem } from '../news'

// Ctrl+Space's keyword search (Guy, 19 Dec). "Show me" searches Onslaught (news-demos.ts).
export default [
  { id: 'search-keywords', since: '1.330.44', games: ['poe1', 'poe2'], wmType: 'woke-search', name: 'Search', note: 'New: a tooltip keyword ("onslaught") shows what it means and every unique, mod and passive that names it' }
] satisfies NewsItem[]
