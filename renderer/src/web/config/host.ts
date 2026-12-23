// What the main process needs of the settings: the hotkeys, and the few
// options it acts on by itself.
import type { HostConfig, ShortcutAction } from '@ipc/types'
import type { DelveGridWidget, PriceCheckWidget, StopwatchWidget, Widget } from '../overlay/widgets'
import type { ItemCheckWidget } from '../item-check/widget'
import type { Config } from '../Config'
import { isPoe2Data } from '@/assets/data'
import { gamePath } from '../woke/game-paths'
import { filterAptShortcuts, needsGameLog } from '../woke/modules'
import { wokeGlobalShortcuts, wokeShortcutsFor } from '../woke/shortcuts'
import { BOOKMARKS_TARGET } from '../woke/item-lookup/lookup'
import { PRICE_PIN_TARGET } from '../price-check/pin'

type Key = string | null | undefined
type Action = ShortcutAction['action']

const copyItem = (target: string, focusOverlay?: boolean) =>
  ({ type: 'copy-item', target, ...(focusOverlay === undefined ? {} : { focusOverlay }) }) as Action
const event = (target: string, focusOverlay?: boolean) =>
  ({ type: 'trigger-event', target, ...(focusOverlay === undefined ? {} : { focusOverlay }) }) as Action

/** Every hotkey that is set, in the order main takes them. */
function shortcutsOf (config: Config): ShortcutAction[] {
  const list: ShortcutAction[] = []
  // `keepModKeys`: Shift, Ctrl or Alt stay held for the game after the press.
  const add = (shortcut: Key, action: Action, keepModKeys = false) => {
    if (shortcut) list.push({ shortcut, action, ...(keepModKeys ? { keepModKeys } : {}) })
  }
  const widget = <T extends Widget>(type: string) => config.widgets.find(w => w.wmType === type) as T

  const price = widget<PriceCheckWidget>('price-check')
  add(price.hotkey && `${price.hotkeyHold} + ${price.hotkey}`, copyItem('price-check', false), true)
  // With a plain Ctrl key, main lets go of Ctrl itself once the overlay takes
  // over: let go here, a second D would reach the game as a plain D. Other keys
  // are let go now, as the copy must not see a held Shift.
  add(price.hotkeyLocked, copyItem('price-check', true), /^Ctrl \+ [^+]+$/.test(price.hotkeyLocked ?? ''))
  add(price.wokePinKey, event(PRICE_PIN_TARGET))

  // Sent even when it isn't set.
  list.push({ shortcut: config.overlayKey, action: { type: 'toggle-overlay' }, keepModKeys: true })

  const item = widget<ItemCheckWidget>('item-check')
  add(item.wikiKey, copyItem('open-wiki', true))
  add(item.craftOfExileKey, copyItem('open-craft-of-exile', true))
  add(item.poedbKey, copyItem('open-poedb', true))
  add(item.bookmarksKey, event(BOOKMARKS_TARGET, true))
  add(item.stashSearchKey, copyItem('search-similar'))
  add(item.hotkey, copyItem('item-check', true))

  add(widget<DelveGridWidget>('delve-grid').toggleKey, event('delve-grid'), true)

  for (const { hotkey, text, send } of config.commands) add(hotkey, { type: 'paste-in-chat', text, send })

  list.push(...wokeGlobalShortcuts(config))
  for (const w of config.widgets) {
    list.push(...wokeShortcutsFor(w, config))
    if (w.wmType !== 'timer') continue
    const timer = w as StopwatchWidget
    add(timer.toggleKey, event(`stopwatch-start-stop:${w.wmId}`), true)
    add(timer.resetKey, event(`stopwatch-reset:${w.wmId}`), true)
  }
  return list
}

export function hostConfigOf (config: Config): HostConfig {
  const game = isPoe2Data() ? 'poe2' : 'poe1'
  return {
    shortcuts: filterAptShortcuts(config, shortcutsOf(config)),
    clientLog: gamePath(config, 'clientLog', game),
    gameConfig: gamePath(config, 'gameConfig', game),
    windowTitle: config.windowTitle,
    language: config.language,
    overlayKey: config.overlayKey,
    restoreClipboard: config.restoreClipboard,
    stashScroll: config.stashScroll,
    logKeys: config.logKeys,
    wokeGameLog: needsGameLog(config),
    appIcon: config.appIcon
  }
}
