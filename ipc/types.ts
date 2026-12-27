import type { WokeOp } from './woke-ops'

export interface HostConfig {
  shortcuts: ShortcutAction[]
  restoreClipboard: boolean
  clientLog: string | null
  gameConfig: string | null
  stashScroll: boolean
  overlayKey: string
  logKeys: boolean
  windowTitle: string
  // woke: false when no enabled module needs Client.txt, so main stops tailing it
  wokeGameLog?: boolean
  // woke: the icon picked in Settings > Look
  appIcon?: string
}

export interface ShortcutAction {
  shortcut: string
  keepModKeys?: true
  action: {
    type: 'copy-item'
    focusOverlay?: boolean
    target: string
  } | {
    type: 'trigger-event'
    target: string
    // Make the overlay interactive too (a panel you work in, not a glance).
    focusOverlay?: boolean
  } | {
    type: 'stash-search'
    text: string
  } | {
    type: 'toggle-overlay'
  } | {
    type: 'paste-in-chat'
    text: string
    send: boolean
  } | {
    type: 'test-only'
  }
}

export type UpdateInfo =
  {
    state: 'initial' | 'checking-for-update'
  } | {
    state: 'update-available'
    version: string
    noDownloadReason: 'not-supported' | 'disabled-by-flag' | null
  } | {
    state: 'update-downloaded'
    version: string
    // woke: installs by itself once Path of Exile is closed (else on quit).
    whenClosed?: boolean
    // woke: also installs while the game runs, once the overlay sits unused.
    whenIdle?: boolean
    // woke: a rollback is under way, so the update doesn't install now.
    blocked?: boolean
  } | {
    state: 'update-not-available' | 'error'
    checkedAt: number
  }

// woke: what happened to the settings file at startup, for a notice.
// newer and upgrade-failed come from the page; the rest from the host.
export type ConfigNotice = 'restored' | 'reset' | 'unreadable' | 'newer' | 'upgrade-failed' | 'port-busy'

export interface HostState {
  contents: string | null
  version: string
  updater: UpdateInfo
  configNotice?: ConfigNotice | null
}

export type IpcEvent =
  IpcConfigFlush |
  IpcConfigFlushed |
  // events that have meaning only in Overlay mode:
  IpcOverlayAttached |
  IpcFocusChange |
  IpcVisibility |
  IpcFocusGame |
  IpcHideExclusiveWidget |
  IpcTrackArea |
  IpcStopTrackArea |
  // events used by any type of Client:
  IpcSaveConfig |
  IpcUpdaterState |
  IpcGameLog |
  IpcGameLogOpened |
  IpcClientIsActive |
  IpcLogEntry |
  IpcHostConfig |
  IpcWidgetAction |
  IpcItemText |
  IpcConfigChanged |
  IpcUserAction |
  // woke modules (see main/src/woke, renderer/src/web/woke)
  IpcWokeRequest |
  IpcWokeResponse |
  IpcWokeEvent |
  IpcWokePanelKeys |
  IpcWokeHoverZones |
  IpcWokeDock |
  IpcWokeHover |
  IpcWokeHoverClick |
  IpcWokeHoverContext

export type IpcEventPayload<Name extends IpcEvent['name'], T extends IpcEvent = IpcEvent> =
  T extends { name: Name, payload: infer P } ? P : never

type IpcOverlayAttached =
  Event<'MAIN->OVERLAY::overlay-attached'>

type IpcFocusChange =
  Event<'MAIN->OVERLAY::focus-change', {
    game: boolean
    overlay: boolean
    usingHotkey: boolean
  }>

type IpcVisibility =
  Event<'MAIN->OVERLAY::visibility', {
    isVisible: boolean
  }>

type IpcFocusGame =
  Event<'OVERLAY->MAIN::focus-game'>

type IpcHideExclusiveWidget =
  Event<'MAIN->OVERLAY::hide-exclusive-widget'>

// woke: the window no longer follows the mouse (a reopened check, PriceCheckWindow.vue).
type IpcStopTrackArea =
  Event<'OVERLAY->MAIN::stop-track-area'>

type IpcTrackArea =
  Event<'OVERLAY->MAIN::track-area', {
    holdKey: string
    closeThreshold: number
    from: { x: number, y: number }
    area: { x: number, y: number, width: number, height: number }
    dpr: number
  }>

type IpcHostConfig =
  Event<'CLIENT->MAIN::update-host-config', HostConfig>

type IpcClientIsActive =
  Event<'CLIENT->MAIN::used-recently', {
    isOverlay: boolean
  }>

type IpcSaveConfig =
  Event<'CLIENT->MAIN::save-config', {
    contents: string
    isTemporary: boolean
    // woke: write it without telling the page, which would swap its config.
    quiet?: boolean
    // woke: the settings this copy was made from: what this page last loaded,
    // saved or was sent. Null: it had none. Main keeps what others changed since.
    had: string | null
    // woke: those settings as the page held them before anyone changed something,
    // when that's another text: brought to today's shape, with its own defaults.
    from?: string
  }>

// woke: the app is quitting: write anything not saved yet, then answer.
type IpcConfigFlush =
  Event<'MAIN->CLIENT::config-flush', undefined>

type IpcConfigFlushed =
  Event<'CLIENT->MAIN::config-flushed', undefined>

type IpcConfigChanged =
  Event<'MAIN->CLIENT::config-changed', {
    contents: string
  }>

type IpcLogEntry =
  Event<'MAIN->CLIENT::log-entry', {
    message: string
  }>

type IpcWidgetAction =
  Event<'MAIN->CLIENT::widget-action', {
    target: string
  }>

type IpcItemText =
  Event<'MAIN->CLIENT::item-text-failed', { target: string, position?: { x: number, y: number } }> |
  Event<'MAIN->CLIENT::item-text', {
    target: string
    clipboard: string
    item?: unknown
    position: { x: number, y: number }
    focusOverlay: boolean
    // woke: asked for from inside the overlay, so it wants live listings.
    live?: boolean
    // woke: the listing of yours it is for (Net worth's Reprice), for the native price check.
    listing?: string
    // woke: how long after the key press this was sent; the window's fade-in ends in time for it.
    pressedMs?: number
  }>

type IpcGameLog =
  Event<'MAIN->CLIENT::game-log', {
    lines: string[]
  }>

// The log watcher has a Client.txt open: a good time to read one that was
// missing when asked for.
type IpcGameLogOpened =
  Event<'MAIN->CLIENT::game-log-opened', {
    path: string
  }>

type IpcUpdaterState =
  Event<'MAIN->CLIENT::updater-state', UpdateInfo>

// Hotkeyable actions are defined in `ShortcutAction`.
// Actions below are triggered by user interaction with the UI.
type IpcUserAction =
  Event<'CLIENT->MAIN::user-action', {
    action: 'check-for-update' | 'update-and-restart' | 'quit'
  } | {
    action: 'stash-search'
    text: string
  } | {
    // woke: loot filter editor reloads the saved filter with /itemfilter.
    action: 'paste-in-chat'
    text: string
    // woke: trade replies go out right away instead of waiting for a pause
    // in typing (the key that sent them was just released).
    immediate?: boolean
    // woke: names this line in 'chat-dropped', for a tool that shows a lost
    // line itself. Lines without one get a note on screen (lost-lines.ts).
    id?: string
    // woke: what the command acts on (the saved filter). The same text for a
    // newer one is a line of its own, not a double click.
    version?: string
  }>

interface Event<TName extends string, TPayload = undefined> {
  name: TName
  payload: TPayload
}

// Generic request/response channel for woke modules, so new modules don't
// need new event types. `op` names the handler in main/src/woke; each op's
// args and result are in woke-ops.ts.
type IpcWokeRequest =
  Event<'CLIENT->MAIN::woke-request', {
    id: number
    op: WokeOp
    args: unknown
  }>

// Pushed from main to the overlay, e.g. essence scan readings.
type IpcWokeEvent =
  Event<'MAIN->CLIENT::woke-event', {
    topic: string
    data: unknown
  }>

type IpcWokeResponse =
  Event<'MAIN->CLIENT::woke-response', {
    id: number
    ok: boolean
    data?: unknown
    error?: string
  }>

// Hover zones: lets a woke widget react to the mouse while the game has
// focus (the overlay is click-through then, so the DOM sees no hover).
// Keys an open panel wants while the overlay has focus: the game's hotkeys are
// off then, and the page gets the keyboard.
type IpcWokePanelKeys =
  Event<'OVERLAY->MAIN::woke-panel-keys', { keys: string[] }> |
  Event<'MAIN->OVERLAY::woke-panel-key', { key: string }>

// To the native app only: what the page finds and the app draws over the game.
// null: the big-hit popup goes (the sample from "Place the big-hit popup" is over).
export interface DeckHit {
  name: string
  art: string | null
  chaos: number
  // Which card of the session it was.
  deck: number
  // The session's result in chaos, null when it can't be told.
  result: number | null
  // As the popup writes them.
  chaosText: string
  resultText: string
  // Stays until null comes or another hit; a real one goes after 6 s.
  sample: boolean
}
// A build or an atlas strategy on the game's own tree. Its places are the
// tree's, `view` says where the tree is on the game's picture. The app moves it
// along with a drag by itself (the scan's `move` and `hide`).
export interface TreeMarks {
  view: { zoom: number, ox: number, oy: number, width: number, height: number }
  // Drawn in this order.
  strokes: TreeStroke[]
  note: TreeNote
}
export interface TreeStroke {
  colour: string
  // Straight: ax, ay, bx, by. Along an orbit: cx, cy, r, from, to (radians).
  lines?: number[][]
  // Around nodes: x, y, r.
  rings?: number[][]
  // Half as thick again.
  bold?: boolean
  // With a cross in each ring.
  cross?: boolean
}
export interface TreeNote {
  // How far down the screen, as a share.
  top: number
  line: Array<{ text: string, colour?: string }>
  under: Array<{ text: string, colour: string }>
  underBold: boolean
}
type IpcWokeDock =
  Event<'OVERLAY->MAIN::woke-dock', { kind: 'deck-hit', hit: DeckHit | null } | { kind: 'tree-marks', of: 'build' | 'atlas', marks: TreeMarks | null } | { kind: 'essence-labels', labels: Array<{ lines: string[], at: { x: number, y: number } }> }>

type IpcWokeHoverZones =
  Event<'OVERLAY->MAIN::woke-open-overlay', undefined> |
  // The native app's dock (spike/native): what the icons show, and what was clicked there.
  Event<'OVERLAY->MAIN::woke-dock', unknown> |
  Event<'MAIN->OVERLAY::woke-dock', { do: string, id?: string, arg?: string, on?: boolean, key?: string, n?: number, at?: number[] }> |
  Event<'OVERLAY->MAIN::woke-hover-zones', {
    // Replaces all zones owned by `owner`. Rects in CSS pixels, screen space.
    owner: string
    // altOnly: takes the mouse only while Alt is held (a tooltip kept over the game).
    zones: Array<{ id: string, x: number, y: number, width: number, height: number, activate?: boolean, altOnly?: boolean }>
    dpr: number
  }>

type IpcWokeHover =
  Event<'MAIN->OVERLAY::woke-hover', {
    id: string
    inside: boolean
  }> |
  // Main dropped every zone (the rescue hotkey): send the live ones again.
  Event<'MAIN->OVERLAY::woke-hover-resend', undefined> |
  // Alt went down or up while an Alt-only zone is registered (the game has the keyboard).
  Event<'MAIN->OVERLAY::woke-alt', { down: boolean }>

// The left mouse button went down on a zone, seen by the global mouse hook.
type IpcWokeHoverClick =
  Event<'MAIN->OVERLAY::woke-hover-click', {
    id: string
    // False: the mouse was not taken, so the game got this click too.
    taken: boolean
  }>

// The right mouse button went down on a zone that had already taken the mouse.
type IpcWokeHoverContext =
  Event<'MAIN->OVERLAY::woke-hover-context', {
    id: string
  }>
