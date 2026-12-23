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
import { MAP_MODS_TYPE, MAP_MODS_TARGET } from './map-mods/widget'
import { isModuleOn, isWidgetTypeOn } from './modules'
import { isPoe2Data } from '@/assets/data'
import { treeHotkeyTarget, treeKeyOf } from './pob-builds/widget'
import { toolHotkeysFor } from './hotkey-defs'
import { hotkeyShortcuts } from './shared/hotkey-def'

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
  const extra = extraShortcuts.get(widget.wmType)
  if (extra) return extra(widget)
  const tool = toolHotkeysFor(widget.wmType)
  return tool ? hotkeyShortcuts(tool.keys, widget, config.widgets, isPoe2Data() ? 'poe2' : 'poe1') : []
}
