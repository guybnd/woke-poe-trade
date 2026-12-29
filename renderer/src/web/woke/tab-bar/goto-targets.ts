// Places inside a tool that What's new's "Show me" (news.ts) can open: a tab,
// by the label it shows. The tools' own tabs read their labels from here, so a
// line's target and the tab it opens can't drift apart. No imports: the
// fake-game specs read it too.
export const GOTO_TARGETS = {
  'woke-net-worth': { holdings: 'Holdings', sales: 'Sales', listed: 'Listed', runs: 'Runs' },
  // Juice, Trials and Expedition are PoE 2's (map-mods/poe2); the others are PoE 1's.
  'woke-map-mods': { maps: 'Maps', tablets: 'Tablets', heist: 'Heist', charts: 'Charts', planner: 'Planner', juice: 'Juice', trials: 'Trials', expedition: 'Expedition' },
  // Only the tabs a What's new line opens.
  'woke-scarab-flip': { tattoos: 'Tattoos' },
  'woke-mechanics': { settlers: 'Settlers', breach: 'Breach', conquerors: 'Conquerors', citadels: 'Citadels' },
  // No tabs (NO_TABS): its one place is the list, with the picked strategy.
  'woke-atlas-strategies': { strategies: 'Strategies' },
  'woke-pob-builds': { builds: 'Builds' },
  // Its one place is the editor (the sample card isn't a tab).
  'woke-loot-filter': { editor: 'Editor' },
  // With no run going, Show me opens Past runs (their timelines).
  'woke-run-timer': { splits: 'Splits', timeline: 'Timeline', history: 'Past runs' },
  // Only the tabs a What's new line opens.
  'woke-market-tracker': { prices: 'Prices', map: 'Map' },
  // No tabs (NO_TABS): its one place is the list.
  'woke-regex-library': { list: 'List' },
  // No tabs (NO_TABS): its one place is the list.
  'woke-trade-searches': { list: 'List' },
  // No tabs (NO_TABS): its one place is the panel.
  'woke-runeshape-scan': { panel: 'Panel' },
  // The Jewel searcher: Forbidden and Timeless are PoE 1's tabs, Pale Sovereign PoE 2's (megalo/widget.ts jewelTabs).
  'woke-megalo': { megalo: 'Megalomaniac', forbidden: 'Forbidden Flame and Flesh', pale: 'Pale Sovereign', rare: 'Rare jewels', timeless: 'Timeless' }
} as const satisfies Record<string, Record<string, string>>

// Tools listed above that have no tabs: their one entry is the window itself,
// so a line on one also needs a spot, or Show me shows nothing new.
export const NO_TABS: readonly string[] = ['woke-atlas-strategies', 'woke-pob-builds', 'woke-loot-filter', 'woke-regex-library', 'woke-trade-searches', 'woke-runeshape-scan']

// A spot: one thing on a tab that Show me scrolls to and flashes, for a
// feature that isn't a whole tab. Each names the tab it's on. The tool's
// element carries data-goto-spot="<id>", and its useGoto opens whatever
// hides it (a folded section, Details).
export const GOTO_SPOTS = {
  'woke-run-timer': { 'leave-out': 'splits' },
  'woke-map-mods': { 'poe2-presets': 'maps' },
  'woke-net-worth': { 'per-hour': 'holdings', 'inflation': 'holdings', 'faustus-box': 'holdings', 'worth-selling': 'holdings', 'still-cheapest': 'listed', 'stale': 'listed', 'past-runs': 'runs', 'table-keys': 'holdings', 'trade-allowance': 'holdings' },
  'woke-atlas-strategies': { results: 'strategies', import: 'strategies' },
  'woke-pob-builds': { 'import': 'builds', 'uncut-gems': 'builds', 'weapon-sets': 'builds', 'gem-view': 'builds' },
  'woke-regex-library': { generate: 'list' },
  'woke-trade-searches': { levelling: 'list' },
  'woke-megalo': { 'group-tick': 'megalo', 'meta-tag': 'rare' },
  'woke-runeshape-scan': { 'scan-area': 'panel' },
  'woke-loot-filter': { 'filter-help': 'editor', 'editor-tabs': 'editor', 'editor-footer': 'editor', 'profiles': 'editor', 'gear-ranks': 'editor', 'base-extra': 'editor', 'league-always': 'editor', 'loot-gold': 'editor', 'loot-levelling': 'editor', 'loot-always': 'editor', 'loot-special': 'editor', 'loot-flasks': 'editor', 'equip-tinctures': 'editor', 'section-steps': 'editor', 'section-ruler': 'editor', 'map-looks': 'editor', 'jewels-no-price': 'editor', 'own-lists': 'editor', 'history': 'editor', 'recipes-by-price': 'editor', 'loot-strictness': 'editor', 'id-mods': 'editor', 'loot-on': 'editor', 'own-filter': 'editor', 'palette': 'editor', 'rare-legend': 'editor', 'loot-legend': 'editor', 'preview-steps': 'editor', 'gear-strictness': 'editor', 'boss-world': 'editor', 'high-variance': 'editor', 'map-normal-mode': 'editor', 'loot-kit': 'editor', 'section-look': 'editor', 'noapp-copy': 'editor', 'price-review': 'editor', 'price-log': 'editor', 'gear-special': 'editor', 'loot-pin': 'editor', 'exceptional-uniques': 'editor', 'loot-chancing': 'editor' }
} as const satisfies { [T in keyof typeof GOTO_TARGETS]?: Record<string, keyof typeof GOTO_TARGETS[T]> }

// What's new lines whose feature is a spot, by line id (news.ts). Kept here,
// not on the line: NEWS loads at startup, this only with the dock's card.
export const NEWS_SPOTS: Record<string, string> = {
  'run-timer-leave-out': 'leave-out',
  'loot-chancing-bases': 'loot-chancing',
  'loot-chancing-chase': 'loot-chancing',
  'loot-high-rolls': 'high-variance',
  'loot-always-show-pin': 'loot-pin',
  'loot-base-extra-score': 'base-extra',
  'loot-exceptional-rows': 'exceptional-uniques',
  'loot-filter-price-review': 'price-review',
  'loot-filter-price-log': 'price-log',
  'loot-filter-price-apply-now': 'price-review',
  'listed-still-cheapest': 'still-cheapest',
  'net-worth-listed': 'stale',
  'table-keys': 'table-keys',
  'trade-searches-levelling': 'levelling',
  'atlas-results-from-runs': 'results',
  'pob-import-all-sites': 'import',
  'pob-poe2-uncut-gems': 'uncut-gems',
  'pob-leveling-gem-view': 'gem-view',
  'pob-poe2-weapon-sets': 'weapon-sets'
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
