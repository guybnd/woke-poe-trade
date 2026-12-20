import type { NewsItem } from '../news'

export default [
  { id: 'tooltip-compare', since: '1.330.44', wmType: 'woke-search', name: 'Search', note: 'New: drop one kept tooltip onto another to compare them; lines the other lacks light up' },
  { id: 'tooltip-over-game', since: '1.330.44', wmType: 'woke-search', name: 'Search', note: 'New: the pin on a kept tooltip leaves it over the game while you play; hold Alt to move or close it' },
  { id: 'tooltip-number-breakdown', since: '1.330.44', wmType: 'price-check', name: 'Price check', topic: 'Tooltips', note: 'New: hold Alt over a listing\'s Armour, Energy Shield or Physical Damage to see its base, mods and quality' }
] satisfies NewsItem[]
