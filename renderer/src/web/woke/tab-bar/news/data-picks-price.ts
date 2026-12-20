import type { NewsItem } from '../news'

// PoE 1 price picks (Guy, 20 Dec): poe.ninja prices for imbued gems and
// Scrying Orbs. The price check lines' Show me runs a sample check
// (news-demos.ts); the Scrying window has no spot to flash, so no Show me.
export default [
  { id: 'price-check-imbued-price', since: '1.330.45', wmType: 'price-check', name: 'Price check', topic: 'Prices & search', note: 'New: imbued gems show poe.ninja\'s price on the quick price card' },
  { id: 'price-check-scrying-orb', since: '1.330.45', wmType: 'price-check', name: 'Price check', topic: 'Prices & search', note: 'New: Scrying Orbs show poe.ninja\'s price for their map on the quick price card' },
  { id: 'scrying-ninja-orbs', since: '1.330.45', wmType: 'woke-scrying', name: 'Scrying', note: 'New: every Scrying Orb poe.ninja prices shows at once; trade only for the maps it doesn\'t' }
] satisfies NewsItem[]
