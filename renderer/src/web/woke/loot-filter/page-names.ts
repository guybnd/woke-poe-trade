// What the Loot pages are called. Always on and the card's rule path
// use these words; the screens below say some pages their own way.
import type { LootKind } from './currency-weights'

export const PAGE_LABEL: Record<LootKind, string> = { currency: 'Currency', gold: 'Gold', fragments: 'Fragments', cards: 'Divination cards', league: 'League items', uniques: 'Uniques', gems: 'Gems', maps: 'Maps', jewels: 'Jewels', flasks: 'Flasks', special: 'Special gear' }

// A page's own title and texts, and the card's "steps off by": in full.
export const PAGE_LABEL_FULL: Record<LootKind, string> = { ...PAGE_LABEL, maps: 'Special maps', flasks: 'Life and mana flasks' }
// The same inside a sentence.
export const pageInText = (kind: LootKind): string => PAGE_LABEL_FULL[kind].toLowerCase()

// The Changes tab's History; Special gear and Flasks go by their ids there.
export const PAGE_LABEL_HISTORY: Record<string, string> = { ...PAGE_LABEL, all: 'Every page', cards: 'Cards', special: 'special', flasks: 'flasks' }
