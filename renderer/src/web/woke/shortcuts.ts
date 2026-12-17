// Kept free of Vue component imports: Config.ts imports this file,
// and components import Config.ts.
import type { ShortcutAction } from '@ipc/types'
import type { Widget } from '@/web/overlay/widgets'
import { REGEX_LIBRARY_TYPE, effectiveText } from './regex-library/widget'
import type { RegexLibraryWidget } from './regex-library/widget'
import { TRADE_SEARCHES_TYPE, hotkeyTarget } from './trade-searches/widget'
import type { TradeSearchesWidget } from './trade-searches/widget'
import { gameListRead } from './trade-searches/game-list'
import { gameListRead as regexListRead } from './regex-library/game-list'
import { LAB_TYPE, hotkeyTarget as labHotkeyTarget } from './lab/lab'
import type { LabWidget } from './lab/lab'
import { CHALLENGES_TYPE, challengesShortcuts } from './challenges/widget'
import type { ChallengesWidget } from './challenges/widget'
import { MAP_MODS_TYPE, MAP_MODS_TARGET, mapModsPasteText } from './map-mods/widget'
import type { MapModsWidget } from './map-mods/widget'
import { rollHotkeyTarget, scanHotkeyTarget } from './map-mods/scan'
import { isModuleOn, isWidgetTypeOn } from './modules'
import { isPoe2Data } from '@/assets/data'
import { ESSENCE_SCAN_TYPE, essenceHotkeyTarget, essenceOnceTarget } from './essence-scan/widget'
import { RUNESHAPE_SCAN_TYPE, runeshapeHotkeyTarget } from './runeshape/widget'
import type { RuneshapeScanWidget } from './runeshape/widget'
import type { EssenceScanWidget } from './essence-scan/widget'
import { LOOT_FILTER_TYPE, LOOT_FILTER_SAMPLE_TARGET, editorHotkeyTarget, levelsOn, reloadHotkeyTarget, strictnessHotkeyTarget } from './loot-filter/widget'
import type { LootFilterWidget } from './loot-filter/widget'
import { CAMPAIGN_TYPE, hotkeyTarget as campaignHotkeyTarget } from './campaign/widget'
import type { CampaignWidget } from './campaign/widget'
import { RUN_TIMER_TYPE, hotkeyTarget as timerHotkeyTarget } from './campaign/run-timer'
import type { RunTimerWidget } from './campaign/run-timer'
import { DROP_COUNTER_TYPE, DROP_COUNTER_TARGET } from './drop-counter/drop-counter'
import type { DropCounterWidget } from './drop-counter/drop-counter'
import { SCARAB_FLIP_TYPE, stashHotkeyTarget } from './scarab-flip/widget'
import { treeHotkeyTarget, treeKeyOf } from './pob-builds/widget'
import type { ScarabFlipWidget } from './scarab-flip/widget'
import { TRADE_TYPE, hotkeyTarget as tradeHotkeyTarget } from './trade/widget'
import type { TradeWidget } from './trade/widget'
import { CRAFT_TYPE, CRAFT_TARGET } from './craft/widget'
import type { CraftWidget } from './craft/widget'

import { SEARCH_TYPE, SEARCH_TARGET } from './search/widget'
import { SESSION_STORY_TYPE, CHIP_CLOSE_TARGET } from './session-story/widget'
import type { SessionStoryWidget } from './session-story/widget'
import type { SearchWidget } from './search/widget'

export const HIDE_ALL_TARGET = 'woke-hide-all'

// Default map check key, used until the Map mods widget exists.
export const MAP_CHECK_DEFAULT_KEY = 'Alt + M'

// Shortcuts that don't belong to one widget.
export function wokeGlobalShortcuts (config: { woke?: { setupDone: boolean, off: string[], hideAllHotkey?: string | null }, widgets: Widget[] }): ShortcutAction[] {
  const out: ShortcutAction[] = []
  const key = config.woke?.hideAllHotkey
  if (key) out.push({ shortcut: key, keepModKeys: true, action: { type: 'trigger-event', target: HIDE_ALL_TARGET } })
  // The map check works with the default profile before the Map mods widget
  // has been added; once it exists, its own hotkey setting takes over.
  if (isModuleOn(config, 'map-mods') && !config.widgets.some(w => w.wmType === MAP_MODS_TYPE)) {
    out.push({ shortcut: MAP_CHECK_DEFAULT_KEY, action: { type: 'copy-item', target: MAP_MODS_TARGET, focusOverlay: true } })
  }
  // Alt + T: PoB builds or Atlas strategies keeps it (treeKeyOf).
  const treeKey = treeKeyOf(config.widgets, isModuleOn(config, 'pob-builds'), isModuleOn(config, 'atlas'))
  if (treeKey) out.push({ shortcut: treeKey, keepModKeys: true, action: { type: 'trigger-event', target: treeHotkeyTarget() } })
  return out
}

// Opt-in widgets (the stash reader, personal.ts) add their hotkeys when turned on.
const extraShortcuts = new Map<string, (widget: Widget) => ShortcutAction[]>()
export function addWidgetShortcuts (wmType: string, fn: (widget: Widget) => ShortcutAction[]) {
  extraShortcuts.set(wmType, fn)
}
export function removeWidgetShortcuts (wmType: string) {
  extraShortcuts.delete(wmType)
}

export function wokeShortcutsFor (widget: Widget, config: { woke?: { setupDone: boolean, off: string[], hideAllHotkey?: string | null }, widgets: Widget[] }): ShortcutAction[] {
  // Modules that are switched off register no hotkeys.
  if (!isWidgetTypeOn(config, widget.wmType)) return []
  if (widget.wmType === SEARCH_TYPE) {
    // Every key is released first: with Ctrl still down, the first letter typed
    // would be Ctrl + R (reload) or Ctrl + W (close).
    const key = (widget as SearchWidget).hotkey
    return key ? [{ shortcut: key, action: { type: 'trigger-event', target: SEARCH_TARGET, focusOverlay: true } }] : []
  }
  if (widget.wmType === REGEX_LIBRARY_TYPE) {
    const lib = widget as RegexLibraryWidget
    if (!lib.enableHotkeys) return []
    // This game's strings only: PoE 2 has a list of its own.
    return regexListRead(lib).entries
      .filter(entry => entry.hotkey && entry.text)
      .map(entry => ({
        shortcut: entry.hotkey!,
        action: { type: 'stash-search', text: effectiveText(entry) }
      }))
  }
  if (widget.wmType === TRADE_SEARCHES_TYPE) {
    const searches = widget as TradeSearchesWidget
    if (!searches.enableHotkeys) return []
    const actions: ShortcutAction[] = []
    for (const entry of gameListRead(searches).entries) {
      if (!entry.url) continue
      if (entry.hotkeyOverlay) {
        actions.push({
          shortcut: entry.hotkeyOverlay,
          keepModKeys: true,
          action: { type: 'trigger-event', target: hotkeyTarget(widget.wmId, entry.id, 'overlay') }
        })
      }
      if (entry.hotkeyExternal) {
        actions.push({
          shortcut: entry.hotkeyExternal,
          keepModKeys: true,
          action: { type: 'trigger-event', target: hotkeyTarget(widget.wmId, entry.id, 'external') }
        })
      }
    }
    return actions
  }
  if (widget.wmType === LAB_TYPE) {
    const lab = widget as LabWidget
    const actions: ShortcutAction[] = []
    if (lab.hotkeyOverlay) {
      actions.push({ shortcut: lab.hotkeyOverlay, keepModKeys: true, action: { type: 'trigger-event', target: labHotkeyTarget(widget.wmId, 'overlay') } })
    }
    if (lab.hotkeyExternal) {
      actions.push({ shortcut: lab.hotkeyExternal, keepModKeys: true, action: { type: 'trigger-event', target: labHotkeyTarget(widget.wmId, 'external') } })
    }
    return actions
  }
  const extra = extraShortcuts.get(widget.wmType)
  if (extra) return extra(widget)
  if (widget.wmType === CHALLENGES_TYPE) return challengesShortcuts(widget as ChallengesWidget)
  if (widget.wmType === MAP_MODS_TYPE) {
    const mapMods = widget as MapModsWidget
    const actions: ShortcutAction[] = []
    if (mapMods.hotkey) {
      actions.push({ shortcut: mapMods.hotkey, action: { type: 'copy-item', target: MAP_MODS_TARGET, focusOverlay: true } })
    }
    const pasteText = mapModsPasteText(mapMods, isPoe2Data())
    if (mapMods.regexHotkey && pasteText) {
      actions.push({ shortcut: mapMods.regexHotkey, action: { type: 'stash-search', text: pasteText } })
    }
    // Map scan runs in the first Map mods window only (scan-session.ts). PoE 2
    // has no map scan (no screen reading there), so its keys stay free.
    if (!isPoe2Data() && config.widgets.find(w => w.wmType === MAP_MODS_TYPE)?.wmId === widget.wmId) {
      if (mapMods.scanHotkey) {
        actions.push({ shortcut: mapMods.scanHotkey, keepModKeys: true, action: { type: 'trigger-event', target: scanHotkeyTarget(widget.wmId) } })
      }
      if (mapMods.scanRollHotkey) {
        actions.push({ shortcut: mapMods.scanRollHotkey, keepModKeys: true, action: { type: 'trigger-event', target: rollHotkeyTarget(widget.wmId) } })
      }
    }
    return actions
  }
  if (widget.wmType === SESSION_STORY_TYPE) {
    const story = widget as SessionStoryWidget
    if (!story.chipKey || story.chipPlace === 'off') return []
    return [{ shortcut: story.chipKey, keepModKeys: true, action: { type: 'trigger-event', target: CHIP_CLOSE_TARGET } }]
  }
  if (widget.wmType === DROP_COUNTER_TYPE) {
    const counter = widget as DropCounterWidget
    if (!counter.hotkey) return []
    return [{ shortcut: counter.hotkey, action: { type: 'copy-item', target: DROP_COUNTER_TARGET } }]
  }
  if (widget.wmType === CRAFT_TYPE) {
    const key = (widget as CraftWidget).hotkey
    return key ? [{ shortcut: key, action: { type: 'copy-item', target: CRAFT_TARGET, focusOverlay: true } }] : []
  }
  if (widget.wmType === SCARAB_FLIP_TYPE) {
    // Stash outlines read PoE 1's stash tabs: in PoE 2 the key stays free.
    if (isPoe2Data()) return []
    const key = (widget as ScarabFlipWidget).stashHotkey
    return key ? [{ shortcut: key, keepModKeys: true, action: { type: 'trigger-event', target: stashHotkeyTarget(widget.wmId) } }] : []
  }
  if (widget.wmType === RUNESHAPE_SCAN_TYPE) {
    // Its panels are PoE 2's: in PoE 1 the keys stay free.
    if (!isPoe2Data()) return []
    const scan = widget as RuneshapeScanWidget
    const out: ShortcutAction[] = []
    if (scan.hotkey) out.push({ shortcut: scan.hotkey, keepModKeys: true, action: { type: 'trigger-event', target: runeshapeHotkeyTarget(widget.wmId, 'scan') } })
    if (scan.scanHotkey) out.push({ shortcut: scan.scanHotkey, keepModKeys: true, action: { type: 'trigger-event', target: runeshapeHotkeyTarget(widget.wmId, 'read') } })
    if (scan.carryHotkey) out.push({ shortcut: scan.carryHotkey, keepModKeys: true, action: { type: 'trigger-event', target: runeshapeHotkeyTarget(widget.wmId, 'carry') } })
    if (scan.resetHotkey) out.push({ shortcut: scan.resetHotkey, keepModKeys: true, action: { type: 'trigger-event', target: runeshapeHotkeyTarget(widget.wmId, 'reset') } })
    return out
  }
  if (widget.wmType === ESSENCE_SCAN_TYPE) {
    const scan = widget as EssenceScanWidget
    const out: ShortcutAction[] = []
    if (scan.hotkey) out.push({ shortcut: scan.hotkey, keepModKeys: true, action: { type: 'trigger-event', target: essenceHotkeyTarget(widget.wmId) } })
    if (scan.onceHotkey) out.push({ shortcut: scan.onceHotkey, keepModKeys: true, action: { type: 'trigger-event', target: essenceOnceTarget(widget.wmId) } })
    return out
  }
  if (widget.wmType === LOOT_FILTER_TYPE) {
    const lf = widget as LootFilterWidget
    const actions: ShortcutAction[] = []
    if (lf.sampleHotkey) {
      // keepModKeys: an item your filter hides only has a ground label while
      // Alt is down; letting go of it before the copy would lose the item.
      actions.push({ shortcut: lf.sampleHotkey, keepModKeys: true, action: { type: 'copy-item', target: LOOT_FILTER_SAMPLE_TARGET, focusOverlay: true } })
    }
    if (lf.editorHotkey) {
      actions.push({ shortcut: lf.editorHotkey, keepModKeys: true, action: { type: 'trigger-event', target: editorHotkeyTarget(widget.wmId), focusOverlay: true } })
    }
    if (lf.reloadHotkey && lf.reloadViaChat) {
      // Every key is released first, so a held Alt can't change what gets typed.
      actions.push({ shortcut: lf.reloadHotkey, action: { type: 'trigger-event', target: reloadHotkeyTarget(widget.wmId) } })
    }
    // Strictness steps: our own filter, or NeverSink from GitHub (always, in PoE 2).
    if (levelsOn(lf) || isPoe2Data()) {
      if (lf.stricterHotkey) actions.push({ shortcut: lf.stricterHotkey, keepModKeys: true, action: { type: 'trigger-event', target: strictnessHotkeyTarget(widget.wmId, 'stricter') } })
      if (lf.looserHotkey) actions.push({ shortcut: lf.looserHotkey, keepModKeys: true, action: { type: 'trigger-event', target: strictnessHotkeyTarget(widget.wmId, 'looser') } })
    }
    return actions
  }
  if (widget.wmType === CAMPAIGN_TYPE) {
    const c = widget as CampaignWidget
    const actions: ShortcutAction[] = []
    for (const [key, action] of [[c.hotkeyCard, 'card'], [c.hotkeyNext, 'next'], [c.hotkeyPrev, 'prev']] as const) {
      if (key) actions.push({ shortcut: key, keepModKeys: true, action: { type: 'trigger-event', target: campaignHotkeyTarget(widget.wmId, action) } })
    }
    return actions
  }
  if (widget.wmType === RUN_TIMER_TYPE) {
    const t = widget as RunTimerWidget
    const actions: ShortcutAction[] = []
    for (const [key, action] of [[t.hotkeyPause, 'pause'], [t.hotkeySplits, 'splits']] as const) {
      if (key) actions.push({ shortcut: key, keepModKeys: true, action: { type: 'trigger-event', target: timerHotkeyTarget(widget.wmId, action) } })
    }
    return actions
  }
  if (widget.wmType === TRADE_TYPE) {
    // Every key is released before the reply is typed, so a held Ctrl or
    // Alt can't turn the chat line into something else.
    const t = widget as TradeWidget
    const actions: ShortcutAction[] = []
    for (const [key, what] of [[t.stepHotkey, 'step'], [t.busyHotkey, 'busy'], [t.skipHotkey, 'skip']] as const) {
      if (key) actions.push({ shortcut: key, action: { type: 'trigger-event', target: tradeHotkeyTarget(widget.wmId, what) } })
    }
    return actions
  }
  return []
}
