// PoE mode's code, loaded only once a price check opens in PoE mode
// (window-style.ts loadPoeKit), so Standard and app startup never carry it.
export { poeLook, poeSection, poeTier, poeModCount, isTopTier, fracturedIds, eldritchMark } from './poe-kind'
export { default as EldritchMark } from './EldritchMark.vue'
export { useDragNumber } from './drag-number'
export { uniqueLineRanges } from './unique-roll'
export { rollPair } from './roll-pair'
export { default as PoeModText } from './PoeModText.vue'
export { default as FilterLinePoe } from '@/web/price-check/filters/FilterLinePoe.vue'
export { default as StatHeader } from './StatHeader.vue'
export { buildStatHeader, headerFilters, headerCellFilters, pickOrder } from './stat-header'
