import type { NewsItem } from '../news'

export default [
  { id: 'weapon-one-dps', since: '2.0.3', games: ['poe1', 'poe2'], wmType: 'price-check', topic: 'Prices & search', name: 'Price check', note: 'New: weapons start on total DPS, or physical when that is most of it, with no filler mods ticked' },
  { id: 'stat-tile-icons', since: '2.0.3', games: ['poe1', 'poe2'], wmType: 'price-check', topic: 'Prices & search', name: 'Price check', note: 'New: DPS, crit, armour, evasion and more have the game\'s own icons' }
] satisfies NewsItem[]
