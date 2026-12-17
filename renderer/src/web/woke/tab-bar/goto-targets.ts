// Places inside a tool that What's new's "Show me" (news.ts) can open: a tab,
// by the label it shows. The tools' own tabs read their labels from here, so a
// line's target and the tab it opens can't drift apart. No imports: the
// fake-game specs read it too.
export const GOTO_TARGETS = {
  'woke-net-worth': { holdings: 'Holdings', sales: 'Sales', listed: 'Listed', runs: 'Runs' },
  // Juice, Trials and Expedition are PoE 2's (map-mods/poe2); the others are PoE 1's.
  'woke-map-mods': { maps: 'Maps', heist: 'Heist', charts: 'Charts', planner: 'Planner', scan: 'Scan', juice: 'Juice', trials: 'Trials', expedition: 'Expedition' },
  // Only the tabs a What's new line opens.
  'woke-scarab-flip': { 'tattoos': 'Tattoos', 'sell-for': 'Sell for' },
  'woke-mechanics': { settlers: 'Settlers', breach: 'Breach', conquerors: 'Conquerors', citadels: 'Citadels' },
  // No tabs (NO_TABS): its one place is the list, with the picked strategy.
  'woke-atlas-strategies': { strategies: 'Strategies' },
  'woke-pob-builds': { builds: 'Builds' },
  // Its one place is the editor (the sample card isn't a tab).
  'woke-loot-filter': { editor: 'Editor' },
  // With no run going, Show me opens Past runs (their timelines).
  'woke-run-timer': { timeline: 'Timeline' },
  // Only the tabs a What's new line opens.
  'woke-market-tracker': { prices: 'Prices', map: 'Map' },
  // No tabs (NO_TABS): its one place is the list.
  'woke-regex-library': { list: 'List' },
  // The Jewel searcher: Forbidden is PoE 1's tab, Pale Sovereign PoE 2's (megalo/widget.ts jewelTabs).
  'woke-megalo': { megalo: 'Megalomaniac', forbidden: 'Forbidden Flame and Flesh', pale: 'Pale Sovereign' }
} as const satisfies Record<string, Record<string, string>>

// Tools listed above that have no tabs: their one entry is the window itself,
// so a line on one also needs a spot, or Show me shows nothing new.
export const NO_TABS: readonly string[] = ['woke-atlas-strategies', 'woke-pob-builds', 'woke-loot-filter', 'woke-regex-library']

// A spot: one thing on a tab that Show me scrolls to and flashes, for a
// feature that isn't a whole tab. Each names the tab it's on. The tool's
// element carries data-goto-spot="<id>", and its useGoto opens whatever
// hides it (a folded section, Details).
export const GOTO_SPOTS = {
  'woke-map-mods': { 'poe2-presets': 'maps' },
  'woke-net-worth': { 'per-hour': 'holdings', 'inflation': 'holdings', 'faustus-box': 'holdings', 'worth-selling': 'holdings', 'still-cheapest': 'listed', 'stale': 'listed', 'past-runs': 'runs', 'table-keys': 'holdings', 'trade-allowance': 'holdings' },
  'woke-atlas-strategies': { results: 'strategies', import: 'strategies' },
  'woke-pob-builds': { 'import': 'builds', 'uncut-gems': 'builds', 'weapon-sets': 'builds', 'gem-view': 'builds' },
  'woke-regex-library': { generate: 'list' },
  'woke-loot-filter': { 'filter-help': 'editor', 'editor-tabs': 'editor', 'editor-footer': 'editor', 'profiles': 'editor', 'gear-ranks': 'editor', 'league-always': 'editor', 'loot-gold': 'editor', 'loot-levelling': 'editor', 'loot-always': 'editor', 'loot-special': 'editor', 'loot-flasks': 'editor', 'equip-tinctures': 'editor', 'section-steps': 'editor', 'section-ruler': 'editor', 'map-looks': 'editor', 'jewels-no-price': 'editor', 'own-lists': 'editor', 'history': 'editor', 'recipes-by-price': 'editor', 'loot-strictness': 'editor', 'id-mods': 'editor', 'loot-on': 'editor', 'own-filter': 'editor', 'palette': 'editor', 'rare-legend': 'editor', 'loot-legend': 'editor', 'preview-steps': 'editor', 'gear-strictness': 'editor', 'boss-world': 'editor', 'map-normal-mode': 'editor', 'loot-kit': 'editor', 'section-look': 'editor', 'poe2-pages': 'editor', 'poe2-tiers': 'editor', 'poe2-preview': 'editor', 'poe2-charms': 'editor', 'poe2-gear': 'editor', 'poe2-safety': 'editor', 'noapp-copy': 'editor', 'price-review': 'editor', 'gear-special': 'editor', 'loot-pin': 'editor', 'exceptional-uniques': 'editor', 'loot-chancing': 'editor' }
} as const satisfies { [T in keyof typeof GOTO_TARGETS]?: Record<string, keyof typeof GOTO_TARGETS[T]> }

// What's new lines whose feature is a spot, by line id (news.ts). Kept here,
// not on the line: NEWS loads at startup, this only with the dock's card.
export const NEWS_SPOTS: Record<string, string> = {
  'loot-chancing-bases': 'loot-chancing',
  'regex-library-poe2-list': 'generate',
  'loot-always-show-pin': 'loot-pin',
  'loot-strict-keeps': 'loot-strictness',
  'loot-exceptional-uniques': 'exceptional-uniques',
  'loot-exceptional-rows': 'exceptional-uniques',
  'loot-poe2-port': 'poe2-pages',
  'loot-filter-price-review': 'price-review',
  'loot-poe2-levelling': 'loot-levelling',
  'loot-poe2-gear-tab': 'editor-tabs',
  'loot-offhand-chips': 'loot-levelling',
  'loot-poe2-sections': 'poe2-pages',
  'map-mods-poe2-presets': 'poe2-presets',
  'loot-filter-noapp-copy': 'noapp-copy',
  'net-worth-inflation': 'inflation',
  'net-worth-inflation-basket': 'per-hour',
  'loot-filter-section-looks': 'section-look',
  'loot-filter-league-start': 'loot-strictness',
  'loot-filter-tuning': 'loot-strictness',
  'loot-filter-poe2-pages': 'poe2-pages',
  'loot-filter-poe2-tiers': 'poe2-tiers',
  'loot-filter-poe2-preview-style': 'poe2-preview',
  'loot-filter-poe2-charms-always': 'poe2-charms',
  'loot-filter-poe2-league-start': 'poe2-tiers',
  'loot-filter-poe2-gear-weights': 'poe2-gear',
  'loot-filter-poe2-new-bases': 'poe2-gear',
  'loot-filter-poe2-safety': 'poe2-safety',
  'loot-filter-one-card': 'loot-kit',
  'loot-filter-normal-maps': 'map-normal-mode',
  'loot-filter-boss-tick-in': 'boss-world',
  'loot-filter-gold-glass': 'loot-gold',
  'loot-filter-tutorial': 'filter-help',
  'loot-filter-window-tabs': 'editor-tabs',
  'loot-filter-discard': 'editor-footer',
  'loot-filter-own-filter': 'own-filter',
  'loot-filter-classic-palette': 'palette',
  'loot-filter-ilvl86-lime': 'rare-legend',
  'loot-filter-rare-legend': 'rare-legend',
  'loot-filter-preview-steps': 'preview-steps',
  'loot-filter-gear-strictness': 'gear-strictness',
  'loot-filter-rare-weights-on': 'gear-strictness',
  'loot-filter-poe2-rare-weights-on': 'poe2-gear',
  'loot-filter-legend-hub': 'loot-legend',
  'loot-filter-equip-tinctures': 'equip-tinctures',
  'loot-filter-loot-on': 'loot-on',
  'loot-filter-step-lines': 'own-lists',
  'loot-filter-section-ruler': 'section-ruler',
  'loot-filter-section-steps': 'section-steps',
  'loot-filter-league-always': 'league-always',
  'loot-filter-jewels-no-price': 'jewels-no-price',
  'loot-filter-map-looks': 'map-looks',
  'loot-filter-own-lists': 'own-lists',
  'listed-still-cheapest': 'still-cheapest',
  'net-worth-listed': 'stale',
  'net-worth-worth-selling': 'worth-selling',
  'net-worth-trade-allowance': 'trade-allowance',
  'table-keys': 'table-keys',
  'atlas-results-from-runs': 'results',
  'atlas-planner-links': 'import',
  'pob-import-all-sites': 'import',
  'pob-poe2-uncut-gems': 'uncut-gems',
  'pob-leveling-gem-view': 'gem-view',
  'pob-poe2-weapon-sets': 'weapon-sets',
  'loot-filter-share-profile': 'profiles',
  'loot-filter-base-ranks-doll': 'gear-ranks',
  'loot-filter-valuable-exotics': 'gear-ranks',
  'loot-filter-always-on': 'loot-always',
  'loot-levelling': 'loot-levelling',
  'loot-filter-gap-sections': 'loot-flasks',
  'loot-filter-special-gear': 'loot-special',
  'loot-filter-recipes-by-price': 'recipes-by-price',
  'loot-filter-strictness-menu': 'loot-strictness',
  'loot-filter-per-slot': 'loot-strictness',
  'loot-filter-identified-mods': 'id-mods',
  'loot-filter-poe2-extra-socket': 'gear-special',
  'loot-filter-poe2-fractured': 'gear-special'
}

export function gotoSpots (wmType: string): Record<string, string> | null {
  return (GOTO_SPOTS as Record<string, Record<string, string>>)[wmType] ?? null
}

export type GotoTool = keyof typeof GOTO_TARGETS
export type GotoTarget<T extends GotoTool> = keyof typeof GOTO_TARGETS[T]

export function gotoTargets (wmType: string): Record<string, string> | null {
  return (GOTO_TARGETS as Record<string, Record<string, string>>)[wmType] ?? null
}
export type GotoSpot<T extends GotoTool> = T extends keyof typeof GOTO_SPOTS ? keyof typeof GOTO_SPOTS[T] : never
