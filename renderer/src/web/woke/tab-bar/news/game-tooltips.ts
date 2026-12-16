import type { NewsItem } from '../news'

export default [
  { id: 'tooltip-inspect', since: '1.330.42', wmType: 'woke-search', name: 'Search', note: 'New: tooltips underline the game\'s keywords; Alt pins one, then hover a keyword to read it' },
  { id: 'tooltip-inspect-poe2', since: '1.330.42', games: ['poe2'], wmType: 'woke-search', name: 'Search', note: 'New: Alt pins a tooltip: hover its keywords, and click a skill\'s tabs (Slam, Explosion)' }
] satisfies NewsItem[]
