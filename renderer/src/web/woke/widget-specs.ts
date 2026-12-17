// Every woke widget's spec (type, instances, defaults), kept apart from its
// component. The registry needs the spec at startup; the component loads
// only when a widget of that type is first mounted (index.ts), so a
// switched-off tool's code never loads.
import type { WidgetSpec } from '@/web/overlay/interfaces'
import { ANALYTICS_TYPE } from './analytics/types'
import { ATLAS_TYPE } from './atlas/widget'
import { BOSS_RUNS_TYPE } from './boss-runs/widget'
import { RUN_TIMER_TYPE } from './campaign/run-timer'
import { CAMPAIGN_TYPE } from './campaign/widget'
import { CHALLENGES_TYPE } from './challenges/widget'
import { DEATH_RECAP_TYPE, initDeathRecapWidget } from './death-recap/widget'
import { SESSION_STORY_TYPE, initSessionStoryWidget } from './session-story/widget'
import { DISENCHANT_TYPE } from './disenchant/widget'
import { SOUL_CORES_TYPE } from './soul-cores/widget'
import { WICKERMAN_TYPE } from './wickerman/widget'
import { DROP_COUNTER_TYPE } from './drop-counter/drop-counter'
import { ESSENCE_SCAN_TYPE } from './essence-scan/widget'
import { RUNESHAPE_SCAN_TYPE } from './runeshape/widget'
import { LAB_GEMS_TYPE } from './lab-gems/widget'
import { LAB_TYPE } from './lab/lab'
import { LOOT_FILTER_TYPE } from './loot-filter/widget'
import { MAP_CHECK_TYPE, initMapCheckWidget } from './map-mods/map-check'
import { MAP_MODS_TYPE } from './map-mods/widget'
import { MARKET_TRACKER_TYPE } from './market/widget'
import { MECHANICS_TYPE } from './mechanics/widget'
import { MEGALO_TYPE, initMegaloWidget } from './megalo/widget'
import { FORBIDDEN_TYPE, initForbiddenWidget } from './forbidden/widget'
import { SCRYING_TYPE, initScryingWidget } from './scrying/widget'
import { WATCHERS_EYE_TYPE, initWatchersEyeWidget } from './watchers-eye/widget'
import { POB_BUILDS_TYPE } from './pob-builds/widget'
import { POE_RE_TYPE, initPoeReWidget } from './regex-library/poe-re-widget'
import { REGEX_LIBRARY_TYPE, RegexLibraryWidget, starterEntries } from './regex-library/widget'
import { SCARAB_FLIP_TYPE } from './scarab-flip/widget'
import { SEARCH_TYPE, initSearchWidget } from './search/widget'
import { STACKED_DECKS_TYPE, initStackedDecksWidget } from './stacked-decks/deck'
import { TRADE_SEARCHES_TYPE } from './trade-searches/widget'
import { TRADE_TYPE } from './trade/widget'
import { popupAnchor } from './ui/window-anchor'
import { CRAFT_TYPE, initCraftWidget } from './craft/widget'

export const widgetRegexLibrarySpec = {
  type: REGEX_LIBRARY_TYPE,
  instances: 'multi',
  trNameKey: 'Regex library',
  defaultInstances: (): RegexLibraryWidget[] => [{
    wmId: 0,
    wmType: REGEX_LIBRARY_TYPE,
    wmTitle: 'Regex library',
    wmWants: 'hide',
    wmZorder: null,
    wmFlags: ['invisible-on-blur'],
    anchor: popupAnchor(),
    enableHotkeys: true,
    entries: starterEntries()
  }]
} satisfies WidgetSpec

export const widgetTradeSearchesSpec = {
  type: TRADE_SEARCHES_TYPE,
  instances: 'multi',
  trNameKey: 'Trade searches'
} satisfies WidgetSpec

export const widgetMarketTrackerSpec = {
  type: MARKET_TRACKER_TYPE,
  instances: 'multi',
  trNameKey: 'Market'
} satisfies WidgetSpec

export const widgetPobBuildsSpec = {
  type: POB_BUILDS_TYPE,
  instances: 'multi',
  trNameKey: 'PoB builds'
} satisfies WidgetSpec

export const widgetCampaignSpec = {
  type: CAMPAIGN_TYPE,
  instances: 'multi',
  trNameKey: 'Campaign'
} satisfies WidgetSpec

export const widgetRunTimerSpec = {
  type: RUN_TIMER_TYPE,
  instances: 'multi',
  trNameKey: 'Run timer'
} satisfies WidgetSpec

export const widgetAtlasSpec = {
  type: ATLAS_TYPE,
  instances: 'multi',
  trNameKey: 'Atlas strategies'
} satisfies WidgetSpec

export const widgetLabSpec = {
  type: LAB_TYPE,
  instances: 'multi',
  trNameKey: 'Labyrinth'
} satisfies WidgetSpec

export const widgetChallengesSpec = {
  type: CHALLENGES_TYPE,
  instances: 'multi',
  trNameKey: 'Challenges'
} satisfies WidgetSpec

export const widgetDropCounterSpec = {
  type: DROP_COUNTER_TYPE,
  instances: 'multi',
  trNameKey: 'Drop counter'
} satisfies WidgetSpec

export const widgetStackedDecksSpec = {
  type: STACKED_DECKS_TYPE,
  instances: 'single',
  trNameKey: 'Stacked decks',
  initInstance: () => initStackedDecksWidget(0)
} satisfies WidgetSpec

export const widgetMechanicsSpec = {
  type: MECHANICS_TYPE,
  instances: 'multi',
  trNameKey: 'League mechanics'
} satisfies WidgetSpec

export const widgetMapModsSpec = {
  type: MAP_MODS_TYPE,
  instances: 'multi',
  trNameKey: 'Map mods'
} satisfies WidgetSpec

export const widgetMapCheckSpec = {
  type: MAP_CHECK_TYPE,
  instances: 'single',
  initInstance: () => initMapCheckWidget(0)
} satisfies WidgetSpec

export const widgetEssenceScanSpec = {
  type: ESSENCE_SCAN_TYPE,
  instances: 'multi',
  trNameKey: 'Essence scan'
} satisfies WidgetSpec

export const widgetRuneshapeScanSpec = {
  type: RUNESHAPE_SCAN_TYPE,
  instances: 'multi',
  trNameKey: 'Expedition Solver'
} satisfies WidgetSpec

export const widgetLabGemsSpec = {
  type: LAB_GEMS_TYPE,
  instances: 'multi',
  trNameKey: 'Lab gems'
} satisfies WidgetSpec

export const widgetBossRunsSpec = {
  type: BOSS_RUNS_TYPE,
  instances: 'multi',
  trNameKey: 'Boss runs'
} satisfies WidgetSpec

export const widgetScarabFlipSpec = {
  type: SCARAB_FLIP_TYPE,
  instances: 'multi',
  trNameKey: 'Flips'
} satisfies WidgetSpec

export const widgetLootFilterSpec = {
  type: LOOT_FILTER_TYPE,
  instances: 'multi',
  trNameKey: 'Loot filter'
} satisfies WidgetSpec

export const widgetSessionAnalyticsSpec = {
  type: ANALYTICS_TYPE,
  instances: 'multi',
  trNameKey: 'Session analytics'
} satisfies WidgetSpec

export const widgetDeathRecapSpec = {
  type: DEATH_RECAP_TYPE,
  instances: 'single',
  trNameKey: 'Death recap',
  initInstance: () => initDeathRecapWidget(0)
} satisfies WidgetSpec

export const widgetSessionStorySpec = {
  type: SESSION_STORY_TYPE,
  instances: 'single',
  trNameKey: 'Session story',
  initInstance: () => initSessionStoryWidget(0)
} satisfies WidgetSpec

export const widgetTradeSpec = {
  type: TRADE_TYPE,
  instances: 'multi',
  trNameKey: 'Trades'
} satisfies WidgetSpec

export const widgetDisenchantSpec = {
  type: DISENCHANT_TYPE,
  instances: 'multi',
  trNameKey: 'Disenchant'
} satisfies WidgetSpec

export const widgetSoulCoresSpec = {
  type: SOUL_CORES_TYPE,
  instances: 'multi',
  trNameKey: 'Soul cores'
} satisfies WidgetSpec

// 3.30 league module: remove with the league.
export const widgetWickermanSpec = {
  type: WICKERMAN_TYPE,
  instances: 'multi',
  trNameKey: 'Wickerman'
} satisfies WidgetSpec

export const widgetSearchSpec = {
  type: SEARCH_TYPE,
  instances: 'single',
  trNameKey: 'Search',
  initInstance: () => initSearchWidget(0)
} satisfies WidgetSpec

export const widgetPoeReSpec = {
  type: POE_RE_TYPE,
  instances: 'single',
  initInstance: () => initPoeReWidget(0)
} satisfies WidgetSpec

export const widgetMegaloSpec = {
  type: MEGALO_TYPE,
  instances: 'multi',
  trNameKey: 'Jewel searcher',
  defaultInstances: () => [initMegaloWidget(0)]
} satisfies WidgetSpec

export const widgetForbiddenSpec = {
  type: FORBIDDEN_TYPE,
  instances: 'multi',
  trNameKey: 'Jewel searcher: Forbidden Flame and Flesh',
  defaultInstances: () => [initForbiddenWidget(0)]
} satisfies WidgetSpec

export const widgetScryingSpec = {
  type: SCRYING_TYPE,
  instances: 'multi',
  trNameKey: 'Scrying',
  defaultInstances: () => [initScryingWidget(0)]
} satisfies WidgetSpec

export const widgetWatchersEyeSpec = {
  type: WATCHERS_EYE_TYPE,
  instances: 'multi',
  trNameKey: "Watcher's Eye finder",
  defaultInstances: () => [initWatchersEyeWidget(0)]
} satisfies WidgetSpec

export const widgetCraftSpec = {
  type: CRAFT_TYPE,
  instances: 'single',
  trNameKey: 'Craft',
  initInstance: () => initCraftWidget(0)
} satisfies WidgetSpec
