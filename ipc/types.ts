// What main and the pages say to each other over the websocket (main/src/server.ts,
// renderer/src/web/background/IPC.ts): JSON of { name, payload }.
//
// A name says who talks to whom. CLIENT is any page of ours, a browser tab too;
// OVERLAY is only the one over the game.
import type { WokeOp } from './woke-ops'

interface Point { x: number, y: number }
interface Rect extends Point { width: number, height: number }

// ---------- Settings main needs ----------

export interface HostConfig {
  overlayKey: string
  shortcuts: ShortcutAction[]
  // Ctrl + wheel turns stash tabs.
  stashScroll: boolean
  restoreClipboard: boolean
  // The game's window title.
  windowTitle: string
  // Paths of the game's files. Null or empty: find them.
  clientLog: string | null
  gameConfig: string | null
  // Every key pressed goes in the log.
  logKeys: boolean
  // False when no enabled module needs Client.txt, so main stops tailing it.
  wokeGameLog?: boolean
  // The icon picked in Settings > Look.
  appIcon?: string
}

export interface ShortcutAction {
  // As hotkeyToString (KeyToCode.ts) writes it.
  shortcut: string
  // Leave Ctrl, Shift and Alt as the player holds them, so the hotkey can be
  // pressed again without letting go.
  keepModKeys?: true
  action:
    // Copies the item under the mouse, then sends item-text to `target`.
    // focusOverlay also opens the overlay.
    | { type: 'copy-item', target: string, focusOverlay?: boolean }
    // Sends widget-action to `target`. focusOverlay makes the overlay
    // interactive too (a panel you work in, not a glance).
    | { type: 'trigger-event', target: string, focusOverlay?: boolean }
    | { type: 'stash-search', text: string }
    | { type: 'paste-in-chat', text: string, send: boolean }
    | { type: 'toggle-overlay' }
    | { type: 'test-only' }
}

// ---------- What a page asks for as it loads (GET /config) ----------

export interface HostState {
  version: string
  updater: UpdateInfo
  // The settings file's text; null when there is none yet.
  contents: string | null
  configNotice?: ConfigNotice | null
}

// What happened to the settings file at startup, for a notice.
// newer and upgrade-failed come from the page; the rest from the host.
export type ConfigNotice = 'restored' | 'reset' | 'unreadable' | 'newer' | 'upgrade-failed' | 'port-busy'

export type UpdateInfo =
  // No check yet.
  | { state: 'initial' }
  | { state: 'checking-for-update' }
  | { state: 'update-not-available', checkedAt: number }
  | { state: 'error', checkedAt: number }
  | {
    state: 'update-available'
    version: string
    // Why it isn't downloading by itself; null when it is.
    noDownloadReason: 'not-supported' | 'disabled-by-flag' | null
  }
  | {
    state: 'update-downloaded'
    version: string
    // Installs by itself once Path of Exile is closed (else on quit).
    whenClosed?: boolean
    // Also installs while the game runs, once the overlay sits unused.
    whenIdle?: boolean
    // A rollback is under way, so the update doesn't install now.
    blocked?: boolean
  }

// ---------- The events ----------

interface EventPayloads {
  // ---- The overlay and the game's window ----

  // Main has found the game's window.
  'MAIN->OVERLAY::overlay-attached': undefined
  // Which of the two has the keyboard. Neither, when it's another program.
  'MAIN->OVERLAY::focus-change': {
    game: boolean
    overlay: boolean
    // Not read by the page.
    usingHotkey?: boolean
  }
  // False while Alt is held for the game's own item names.
  'MAIN->OVERLAY::visibility': { isVisible: boolean }
  // Close the overlay.
  'OVERLAY->MAIN::focus-game': undefined
  // A quick price check is up. It closes when the mouse goes further than
  // closeThreshold from `from` without holdKey, and the overlay opens when the
  // mouse goes into `area`.
  'OVERLAY->MAIN::track-area': {
    holdKey: string
    closeThreshold: number
    from: Point
    area: Rect
    dpr: number
  }
  // The window no longer follows the mouse (a reopened check, PriceCheckWindow.vue).
  'OVERLAY->MAIN::stop-track-area': undefined
  // The mouse left a tracked window.
  'MAIN->OVERLAY::hide-exclusive-widget': undefined

  // ---- Settings ----

  'CLIENT->MAIN::update-host-config': HostConfig
  'CLIENT->MAIN::save-config': {
    contents: string
    // Kept in a file of its own, so the real one stays as it is.
    isTemporary: boolean
    // Write it without telling the page, which would swap its config.
    quiet?: boolean
  }
  // A page saved, so the others take it over.
  'MAIN->CLIENT::config-changed': { contents: string }
  // The app is quitting: write anything not saved yet, then answer.
  'MAIN->CLIENT::config-flush': undefined
  'CLIENT->MAIN::config-flushed': undefined

  // ---- The app ----

  // This page is the one being used: item checks go to it.
  'CLIENT->MAIN::used-recently': { isOverlay: boolean }
  'CLIENT->MAIN::user-action':
    | { action: 'check-for-update' | 'update-and-restart' | 'quit' }
    | { action: 'stash-search', text: string }
    // For example the loot filter editor, reloading the saved filter with /itemfilter.
    | {
      action: 'paste-in-chat'
      text: string
      // Trade replies go out right away instead of waiting for a pause
      // in typing (the key that sent them was just released).
      immediate?: boolean
    }
  // Lines of the app's log, or on connecting all of it.
  'MAIN->CLIENT::log-entry': { message: string }
  'MAIN->CLIENT::updater-state': UpdateInfo

  // ---- From the game ----

  // A trigger-event hotkey was pressed.
  'MAIN->CLIENT::widget-action': { target: string }
  // A copy-item hotkey was pressed, or a page of ours checks an item it has.
  'MAIN->CLIENT::item-text': {
    target: string
    clipboard: string
    // Where the mouse was.
    position: Point
    focusOverlay: boolean
    // Already parsed (ParsedItem), when the page sends it to itself.
    item?: unknown
    // Asked for from inside the overlay, so it wants live listings.
    live?: boolean
    // How long after the key press this was sent; the window's fade-in ends in time for it.
    pressedMs?: number
  }
  // The hotkey found no item under the mouse.
  'MAIN->CLIENT::item-text-failed': { target: string, position?: Point }
  // The log watcher has a Client.txt open: a good time to read one that was
  // missing when asked for.
  'MAIN->CLIENT::game-log-opened': { path: string }
  // New lines in Client.txt.
  'MAIN->CLIENT::game-log': { lines: string[] }

  // ---- Modules (main/src/woke, renderer/src/web/woke) ----

  // One request and response for them all, so new modules don't need new event
  // types. `op` names the handler in main/src/woke; each op's args and result
  // are in woke-ops.ts.
  'CLIENT->MAIN::woke-request': { id: number, op: WokeOp, args: unknown }
  'MAIN->CLIENT::woke-response': { id: number, ok: boolean, data?: unknown, error?: string }
  // Pushed from main to the overlay, e.g. map scan readings.
  'MAIN->CLIENT::woke-event': { topic: string, data: unknown }

  // Keys an open panel wants while the overlay has focus: the game's hotkeys are
  // off then, and the page gets the keyboard.
  'OVERLAY->MAIN::woke-panel-keys': { keys: string[] }
  'MAIN->OVERLAY::woke-panel-key': { key: string }

  // Hover zones: lets a woke widget react to the mouse while the game has
  // focus (the overlay is click-through then, so the DOM sees no hover).
  'OVERLAY->MAIN::woke-open-overlay': undefined
  'OVERLAY->MAIN::woke-hover-zones': {
    // Replaces all zones owned by `owner`. Rects in CSS pixels, screen space.
    owner: string
    // altOnly: takes the mouse only while Alt is held (a tooltip kept over the game).
    zones: Array<Rect & { id: string, activate?: boolean, altOnly?: boolean }>
    dpr: number
  }
  'MAIN->OVERLAY::woke-hover': { id: string, inside: boolean }
  // Main dropped every zone (the rescue hotkey): send the live ones again.
  'MAIN->OVERLAY::woke-hover-resend': undefined
  // Alt went down or up while an Alt-only zone is registered (the game has the keyboard).
  'MAIN->OVERLAY::woke-alt': { down: boolean }
  // The left mouse button went down on a zone, seen by the global mouse hook.
  'MAIN->OVERLAY::woke-hover-click': {
    id: string
    // False: the mouse was not taken, so the game got this click too.
    taken: boolean
  }
  // The right mouse button went down on a zone that had already taken the mouse.
  'MAIN->OVERLAY::woke-hover-context': { id: string }
}

export type IpcEventPayload<Name extends keyof EventPayloads> = EventPayloads[Name]

export type IpcEvent = {
  [Name in keyof EventPayloads]: { name: Name, payload: EventPayloads[Name] }
}[keyof EventPayloads]
