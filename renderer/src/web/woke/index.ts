// Woke modules: personal tools layered on top of Awakened PoE Trade.
//
// Upstream files only call into this file (widget registry, settings window,
// host shortcuts), so merging upstream changes stays a small, predictable diff.
// To add a module: create `woke/<module>/`, then register its widget below, its
// settings editor in `editors.ts` and its page in `settings/pages.ts`, its
// hotkeys in `hotkey-defs.ts`, and its switch
// in `modules.ts`.

import './shared/perf'
import './ui'
import WokeOverlayRoot from './WokeOverlay.vue'
import * as specs from './widget-specs'
import { lazyWidget as lazy } from './lazy-widget'
import type { WidgetComponent } from './lazy-widget'
import { Host } from '@/web/background/IPC'
import { SEARCH_TARGET, earlySearchPress } from './search/widget'
import { MAP_MODS_TARGET } from './map-mods/widget'
import { earlyMapCheck } from './map-mods/map-check'
import { earlyCraft } from './craft/early'
import { CRAFT_TARGET } from './craft/widget'
import { drawnNatively } from './shared/native'
import { earlyDock, nativeDock } from './dock/native'
import { listenEarly } from './early-keys'

// Ctrl+Space pressed before the palette's code has loaded: see earlySearchPress.
Host.onEvent('MAIN->CLIENT::widget-action', (e) => {
  if (e.target === SEARCH_TARGET && !earlySearchPress.mounted) earlySearchPress.pressedAt = Date.now()
})
// Alt+M pressed before the map check card's code has loaded: see earlyMapCheck.
Host.onEvent('MAIN->CLIENT::item-text', (e) => {
  if (e.target !== MAP_MODS_TARGET || earlyMapCheck.mounted) return
  earlyMapCheck.press = { clipboard: e.clipboard, position: e.position }
  earlyMapCheck.at = Date.now()
})
// The Craft key pressed before the Craft window's code has loaded: see earlyCraft.
Host.onEvent('MAIN->CLIENT::item-text', (e) => {
  if (e.target !== CRAFT_TARGET || earlyCraft.mounted) return
  earlyCraft.press = { clipboard: e.clipboard, position: e.position }
  earlyCraft.at = Date.now()
  earlyCraft.left = false
})
// Back in the game before that code has loaded: all three stay closed (as in
// WidgetMapCheck.vue), instead of opening over the game once it's ready. A
// pinned Craft still opens: pinned means it stays when you go back.
Host.onEvent('MAIN->OVERLAY::focus-change', (s) => {
  if (s.overlay) return
  earlySearchPress.pressedAt = 0
  earlyMapCheck.press = null
  earlyCraft.left = true
})

if (nativeDock) Host.onEvent('MAIN->OVERLAY::woke-dock', (e) => { earlyDock.waits?.push(e) })

export const wokeWidgets: WidgetComponent[] = [
  lazy(specs.widgetRegexLibrarySpec, () => import('./regex-library/WidgetRegexLibrary.vue')),
  lazy(specs.widgetTradeSearchesSpec, () => import('./trade-searches/WidgetTradeSearches.vue')),
  lazy(specs.widgetMarketTrackerSpec, () => import('./market/WidgetMarketTracker.vue')),
  lazy(specs.widgetPobBuildsSpec, () => import('./pob-builds/WidgetPobBuilds.vue')),
  lazy(specs.widgetCampaignSpec, () => import('./campaign/WidgetCampaign.vue')),
  lazy(specs.widgetRunTimerSpec, () => import('./campaign/WidgetRunTimer.vue')),
  lazy(specs.widgetAtlasSpec, () => import('./atlas/WidgetAtlas.vue')),
  lazy(specs.widgetLabSpec, () => import('./lab/WidgetLab.vue')),
  lazy(specs.widgetChallengesSpec, () => import('./challenges/WidgetChallenges.vue')),
  lazy(specs.widgetStackedDecksSpec, () => import('./stacked-decks/WidgetStackedDecks.vue')),
  lazy(specs.widgetMechanicsSpec, () => import('./mechanics/WidgetMechanics.vue')),
  lazy(specs.widgetMapModsSpec, () => import('./map-mods/WidgetMapMods.vue')),
  lazy(specs.widgetMapCheckSpec, () => import('./map-mods/WidgetMapCheck.vue')),
  lazy(specs.widgetEssenceScanSpec, () => import('./essence-scan/WidgetEssenceScan.vue')),
  lazy(specs.widgetRuneshapeScanSpec, () => import('./runeshape/WidgetRuneshapeScan.vue')),
  lazy(specs.widgetLabGemsSpec, () => import('./lab-gems/WidgetLabGems.vue')),
  lazy(specs.widgetBossRunsSpec, () => import('./boss-runs/WidgetBossRuns.vue')),
  lazy(specs.widgetScarabFlipSpec, () => import('./scarab-flip/WidgetScarabFlip.vue')),
  // One loot filter for both games: PoE 2's runs on its own lists and settings (game-fields.ts).
  lazy(specs.widgetLootFilterSpec, () => drawnNatively('woke-loot-filter') ? import('./loot-filter/SettingsOnly.vue') : import('./loot-filter/WidgetLootFilter.vue')),
  lazy(specs.widgetSessionAnalyticsSpec, () => import('./analytics/WidgetSessionAnalytics.vue')),
  lazy(specs.widgetTradeSpec, () => import('./trade/WidgetTrade.vue')),
  lazy(specs.widgetDisenchantSpec, () => import('./disenchant/WidgetDisenchant.vue')),
  lazy(specs.widgetSoulCoresSpec, () => import('./soul-cores/WidgetSoulCores.vue')),
  lazy(specs.widgetWickermanSpec, () => import('./wickerman/WidgetWickerman.vue')),
  lazy(specs.widgetSearchSpec, () => import('./search/WidgetSearch.vue')),
  lazy(specs.widgetPoeReSpec, () => import('./regex-library/WidgetPoeRe.vue')),
  lazy(specs.widgetMegaloSpec, () => import('./megalo/WidgetMegalo.vue')),
  lazy(specs.widgetForbiddenSpec, () => import('./forbidden/WidgetForbidden.vue')),
  lazy(specs.widgetScryingSpec, () => import('./scrying/WidgetScrying.vue')),
  lazy(specs.widgetWatchersEyeSpec, () => import('./watchers-eye/WidgetWatchersEye.vue')),
  lazy(specs.widgetCraftSpec, () => import('./craft/WidgetCraft.vue'))
]
listenEarly(new Set(wokeWidgets.map(w => w.widget.type)))

export { wokeSettingsFor } from './editors'

export { wokeShortcutsFor } from './shortcuts'

// The settings window (sidebar, search, every page). APT's SettingsWindow renders it.
export { WokeSettings } from './settings/lazy'

// Mounted once inside APT's overlay window: first-run module setup, the icon
// dock, the toolkit health icon, the shared menu / undo notes layer, and
// update / crash notices.
export const WokeOverlay = WokeOverlayRoot
