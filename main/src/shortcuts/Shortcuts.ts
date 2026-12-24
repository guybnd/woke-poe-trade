import { screen, globalShortcut } from 'electron'
import { uIOhook, UiohookKey, UiohookWheelEvent } from '../../native/uiohook'
import { noteHotkeyFailures } from '../woke/hotkey-failures'
import { pickActions } from './pick-actions'
import { makeRepeatGuard } from './repeat-guard'
import { isModKey, KeyToElectron, mergeTwoHotkeys, RESERVED_SHORTCUTS, RESCUE_HOTKEY } from '../../../ipc/KeyToCode'
import { typeInChat, stashSearch } from './text-box'
import { WidgetAreaTracker } from '../windowing/WidgetAreaTracker'
import { HostClipboard } from './HostClipboard'
import type { ShortcutAction } from '../../../ipc/types'
import type { Logger } from '../RemoteLogger'
import type { OverlayWindow } from '../windowing/OverlayWindow'
import type { GameWindow } from '../windowing/GameWindow'
import type { GameConfig } from '../host-files/GameConfig'
import type { ServerEvents } from '../server'
import { perfRecord } from '../woke/perf'
import { noteOverlayUse } from '../woke/overlay-use'
import { liftAltForCopy, restoreAltAfterCopy } from './synthetic-keys'
import { cursorInScreenPixels, forgetUnidArt, keepUnidArt } from '../woke/unid-art'

type UiohookKeyT = keyof typeof UiohookKey
const FOCUS_SETTLE_MS = 120
const FOCUS_WAIT_MS = 600
// The longest a line can take to go out after it was asked for: the wait for
// the game, its moment to settle, and the ticks between. Later, it's dropped.
const LINE_WAIT_MS = FOCUS_WAIT_MS + FOCUS_SETTLE_MS + 40
// The same line asked for again this soon is a double click, not a second one.
const DOUBLE_CLICK_MS = 500

type LineKind = 'stash search' | 'chat command'
interface GameLine { key: string, at: number, ids: string[] }
const UiohookToName = Object.fromEntries(Object.entries(UiohookKey).map(([k, v]) => ([v, k])))

export class Shortcuts {
  // woke: last key press anywhere, for whenKeysIdle.
  private lastKeyAt = 0
  private rescueWarned = false
  // woke: the stay-open price check's key leaves Ctrl held at the press, so a second
  // D isn't a plain D in the game. It's let go as the overlay opens, for plain
  // clicks and keys there.
  private ctrlKept = false

  private whenKeysIdle (run: () => void, idleMs = 1500, maxWaitMs = 30000) {
    const started = Date.now()
    const tick = () => {
      const idle = Date.now() - this.lastKeyAt
      if (idle >= idleMs || Date.now() - started >= maxWaitMs) run()
      else setTimeout(tick, Math.max(100, idleMs - idle))
    }
    tick()
  }

  // woke: injected keys go to whichever window has focus, so a command asked for
  // from the overlay must never type into Discord or a browser. Dropped if
  // neither the game nor the overlay has focus, or the game never takes it.
  // `isFree`: held back until it says so, within the same short wait.
  private typeIntoGame (what: string, type: () => void, onDropped?: () => void, isFree = () => true) {
    const dropped = () => {
      this.logger.write(`warn [Shortcuts] Dropped a ${what}: ${this.poeWindow.hasFocus ? 'the lines before it took too long' : "the game doesn't have focus"}.`)
      onDropped?.()
    }
    const ready = this.poeWindow.hasFocus && !this.overlay.isInteractable
    if (ready && isFree()) {
      type()
      return
    }
    if (this.overlay.isInteractable) {
      // The overlay can be open with the game still in front: Windows refused it.
      if (!this.overlay.isFocused && !this.poeWindow.hasFocus) {
        dropped()
        return
      }
      this.overlay.assertGameActive()
    } else if (!ready && !this.poeWindow.isActive) {
      dropped()
      return
    }
    // Focus is on its way. Give the game a moment after it arrives.
    const started = Date.now()
    let focusedAt: number | undefined
    const tick = () => {
      const now = Date.now()
      if (now - started > LINE_WAIT_MS) {
        dropped()
        return
      }
      if (this.poeWindow.hasFocus) {
        focusedAt ??= now
        if (now - focusedAt >= FOCUS_SETTLE_MS && isFree()) {
          type()
          return
        }
      } else {
        focusedAt = undefined
      }
      if (focusedAt === undefined && now - started >= FOCUS_WAIT_MS) dropped()
      else setTimeout(tick, 20)
    }
    setTimeout(tick, 20)
  }

  // Lines not typed yet, oldest first: they go out one at a time, in that order.
  private lines: GameLine[] = []
  private lastLine?: GameLine

  // Everything the app types into the game's chat or stash search goes through
  // here, from a click or a hotkey. A second line waits for the one before it;
  // one that can't go out in time is dropped, and the overlay says so.
  private sendLine (what: LineKind, text: string, type: () => void, { id, key = text }: { id?: string, key?: string } = {}) {
    const now = Date.now()
    const line: GameLine = { key: `${what} ${key}`, at: now, ids: id == null ? [] : [id] }
    const last = this.lastLine
    if (last?.key === line.key && (now - last.at < DOUBLE_CLICK_MS || this.lines.includes(last) || this.clipboard.isTyping)) {
      // Shares the first one's fate.
      last.ids.push(...line.ids)
      return
    }
    this.lastLine = line
    this.lines.push(line)
    const settled = () => { this.lines = this.lines.filter(x => x !== line) }
    this.typeIntoGame(what, () => {
      settled()
      type()
    }, () => {
      settled()
      if (this.lastLine === line) this.lastLine = undefined
      // The game was there, but the lines before this one took too long.
      const busy = this.poeWindow.hasFocus
      for (const id of line.ids.length ? line.ids : [undefined]) {
        this.server.sendEventTo('broadcast', { name: 'MAIN->CLIENT::woke-event', payload: { topic: 'chat-dropped', data: { what, text, id, busy } } })
      }
    }, () => this.lines[0] === line && !this.clipboard.isBusy)
  }

  private stashSearch (text: string) {
    this.sendLine('stash search', text, () => { stashSearch(text, this.clipboard, this.overlay) })
  }

  private isKeyRepeat = makeRepeatGuard()
  private actions: ShortcutAction[] = []
  private hotkeysOn = false
  private stashScroll = false
  private logKeys = false
  private areaTracker: WidgetAreaTracker
  private clipboard: HostClipboard

  static async create (
    logger: Logger,
    overlay: OverlayWindow,
    poeWindow: GameWindow,
    gameConfig: GameConfig,
    server: ServerEvents
  ) {
    // woke: the OCR worker loads only once an OCR hotkey is registered
    const shortcuts = new Shortcuts(logger, overlay, poeWindow, gameConfig, server)
    return shortcuts
  }

  private constructor (
    private logger: Logger,
    private overlay: OverlayWindow,
    private poeWindow: GameWindow,
    private gameConfig: GameConfig,
    private server: ServerEvents
  ) {
    this.areaTracker = new WidgetAreaTracker(server, overlay)
    this.clipboard = new HostClipboard(logger)
    this.registerRescue()

    const followFront = () => process.nextTick(() => {
      if (this.wantsHotkeys === this.hotkeysOn) return
      if (this.wantsHotkeys) this.register()
      else this.unregister()
    })
    this.poeWindow.on('active-change', followFront)
    this.poeWindow.onBlur(followFront)

    this.server.onEventAnyClient('CLIENT->MAIN::user-action', (e) => {
      if (e.action === 'stash-search') {
        this.stashSearch(e.text)
      } else if (e.action === 'paste-in-chat') {
        // woke: wait for a pause in typing so the command never lands in the
        // middle of a chat message or a key you're holding.
        this.whenKeysIdle(() => {
          this.sendLine('chat command', e.text, () => { typeInChat(e.text, true, this.clipboard) }, { id: e.id, key: e.version == null ? e.text : `${e.text} ${e.version}` })
        }, e.immediate ? 0 : undefined)
      }
    })

    // The check just read, or the last one back after a press on empty space.
    this.overlay.beforeOpen = () => {
      if (!this.ctrlKept) return
      this.ctrlKept = false
      uIOhook.keyToggle(UiohookKey.Ctrl, 'up')
    }
    uIOhook.on('keyup', (e) => {
      if (e.keycode === UiohookKey.Ctrl || e.keycode === UiohookKey.CtrlRight) this.ctrlKept = false
    })
    uIOhook.on('keydown', () => { this.lastKeyAt = Date.now() })
    uIOhook.on('keydown', (e) => {
      if (!this.logKeys) return
      const pressed = eventToString(e)
      this.logger.write(`debug [Shortcuts] Keydown ${pressed}`)
    })
    uIOhook.on('keyup', (e) => {
      if (!this.logKeys) return
      this.logger.write(`debug [Shortcuts] Keyup ${UiohookToName[e.keycode] || 'not_supported_key'}`)
    })

    uIOhook.on('wheel', (e) => {
      if (!e.ctrlKey || !this.poeWindow.isActive || !this.stashScroll) return

      if (!isStashArea(e, this.poeWindow)) {
        if (e.rotation > 0) {
          uIOhook.keyTap(UiohookKey.ArrowRight)
        } else if (e.rotation < 0) {
          uIOhook.keyTap(UiohookKey.ArrowLeft)
        }
      }
    })
  }

  updateActions (
    actions: ShortcutAction[],
    stashScroll: boolean,
    logKeys: boolean,
    restoreClipboard: boolean
  ) {
    this.stashScroll = stashScroll
    this.logKeys = logKeys
    this.clipboard.updateOptions(restoreClipboard)

    const allShortcuts = new Set(RESERVED_SHORTCUTS)

    for (const action of actions) {
      if (allShortcuts.has(action.shortcut) && action.action.type !== 'test-only') {
        this.logger.write(`error [Shortcuts] Hotkey "${action.shortcut}" reserved by the game will not be registered.`)
      }
    }
    // woke: the rescue hotkey is taken already (registerRescue).
    for (const action of actions) {
      if (action.shortcut === RESCUE_HOTKEY && action.action.type !== 'test-only') {
        this.logger.write(`error [Shortcuts] Hotkey "${action.shortcut}" gives clicks back to the game, so it can't go on an action.`)
      }
    }
    actions = actions.filter(action => !allShortcuts.has(action.shortcut) && action.shortcut !== RESCUE_HOTKEY)

    this.actions = pickActions(actions, (shortcut) => {
      this.logger.write(`error [Shortcuts] Hotkey "${shortcut}" is on more than one action; only one will work.`)
    })
    // woke: hotkeys used to register only on the next game focus change, so
    // settings that arrived while the game had focus (e.g. the app starting
    // with the game already focused) left new hotkeys dead until an alt-tab.
    if (this.wantsHotkeys) {
      this.unregister()
      this.register()
    }
  }

  // isActive turns false as the overlay asks for the front. Windows can refuse
  // it: the player is still in the game then, and needs the hotkeys.
  private get wantsHotkeys () {
    return this.poeWindow.isActive || (this.poeWindow.hasFocus && !this.overlay.isFocused)
  }

  private register () {
    this.hotkeysOn = true
    // woke: keys another program holds, for the toolkit's clash warning.
    const failed: string[] = []
    for (const entry of this.actions) {
      const isOk = globalShortcut.register(shortcutToElectron(entry.shortcut), () => {
        if (this.isKeyRepeat(entry.shortcut)) return
        // woke: an update waiting to install won't restart the app now.
        noteOverlayUse()

        if (this.logKeys) {
          this.logger.write(`debug [Shortcuts] Action type: ${entry.action.type}`)
        }

        if (entry.keepModKeys) {
          const nonModKey = entry.shortcut.split(' + ').filter(key => !isModKey(key))[0]
          uIOhook.keyToggle(UiohookKey[nonModKey as UiohookKeyT], 'up')
        } else {
          entry.shortcut.split(' + ').reverse().forEach(key => { uIOhook.keyToggle(UiohookKey[key as UiohookKeyT], 'up') })
        }

        if (entry.action.type === 'toggle-overlay') {
          this.areaTracker.removeListeners()
          this.overlay.toggleActiveState()
        } else if (entry.action.type === 'paste-in-chat') {
          const { text, send } = entry.action
          // Put in the chat box to finish by hand, it isn't the line that gets sent.
          this.sendLine('chat command', text, () => { typeInChat(text, send, this.clipboard) }, { key: send ? text : `${text} (not sent)` })
        } else if (entry.action.type === 'trigger-event') {
          this.server.sendEventTo('broadcast', {
            name: 'MAIN->CLIENT::widget-action',
            payload: { target: entry.action.target }
          })
          if (entry.action.focusOverlay) {
            // woke: a price check's tracker would pull focus back to the game
            // on the next mouse move.
            this.areaTracker.removeListeners()
            this.overlay.assertOverlayActive()
          }
        } else if (entry.action.type === 'stash-search') {
          this.stashSearch(entry.action.text)
        } else if (entry.action.type === 'copy-item') {
          const { action } = entry
          this.ctrlKept = Boolean(entry.keepModKeys && action.focusOverlay && action.target === 'price-check' && entry.shortcut.startsWith('Ctrl + '))

          const pressPosition = screen.getCursorScreenPoint()
          // woke: in screen pixels, for the art square (unid-art.ts).
          const pressPixels = cursorInScreenPixels()
          const pressTime = performance.now()

          this.clipboard.readItemText()
            .then(clipboard => {
              perfRecord('Item hotkey → item text copied', performance.now() - pressTime)
              // woke: an unidentified unique's art, before the overlay covers it.
              keepUnidArt(this.poeWindow, clipboard, pressPixels)
              this.areaTracker.removeListeners()
              this.server.sendEventTo('last-active', {
                name: 'MAIN->CLIENT::item-text',
                payload: { target: action.target, clipboard, position: pressPosition, focusOverlay: Boolean(action.focusOverlay), pressedMs: performance.now() - pressTime }
              })
              if (action.focusOverlay && this.overlay.wasUsedRecently) {
                this.overlay.assertOverlayActive()
              }
            }).catch(() => {
              // woke: nothing was under the mouse. Say so, not silence.
              forgetUnidArt()
              this.server.sendEventTo('last-active', { name: 'MAIN->CLIENT::item-text-failed', payload: { target: action.target, position: pressPosition } })
            })

          pressKeysToCopyItemText(
            (entry.keepModKeys) ? entry.shortcut.split(' + ').filter(key => isModKey(key)) : undefined,
            this.gameConfig.showModsKey
          )
        }
      })

      if (!isOk) {
        this.logger.write(`error [Shortcuts] Failed to register a shortcut "${entry.shortcut}". It is already registered by another application.`)
        failed.push(entry.shortcut)
      }

      if (entry.action.type === 'test-only') {
        globalShortcut.unregister(shortcutToElectron(entry.shortcut))
      }
    }
    noteHotkeyFailures(this.server, failed)
  }

  private unregister () {
    this.hotkeysOn = false
    globalShortcut.unregisterAll()
    this.registerRescue()
  }

  // woke: the way out if the overlay ever keeps the clicks: registered all the
  // time, since a stuck overlay can have taken focus from the game, which turns
  // the other hotkeys off. The mouse hook may be dead too, so not through it.
  private registerRescue () {
    const accel = shortcutToElectron(RESCUE_HOTKEY)
    if (globalShortcut.isRegistered(accel)) return
    const isOk = globalShortcut.register(accel, () => {
      this.areaTracker.removeListeners()
      this.overlay.forceClickThrough(`rescue hotkey ${RESCUE_HOTKEY}`)
    })
    if (!isOk && !this.rescueWarned) {
      this.rescueWarned = true
      this.logger.write(`error [Shortcuts] Couldn't register the rescue hotkey "${RESCUE_HOTKEY}": another program has it.`)
    }
  }
}

function pressKeysToCopyItemText (pressedModKeys: string[] = [], showModsKey: string) {
  // 3.29: Copying an item's text now always copies the advanced description format.
  showModsKey = 'Ctrl'

  let keys = mergeTwoHotkeys('Ctrl + C', showModsKey).split(' + ')
  keys = keys.filter(key => key !== 'C')
  // woke: 3.30 copies nothing on Ctrl+Alt+C, so a held Alt (an "Alt + D"
  // price check, the loot filter's Alt+F) made every copy time out. Let go of
  // Alt for the copy and press it again after (synthetic-keys.ts).
  let liftAlt = false
  if (process.platform !== 'darwin') {
    // On non-Mac platforms, don't toggle keys that are already being pressed.
    //
    // For unknown reasons, we need to toggle pressed keys on Mac for advanced
    // mod descriptions to be copied. You can test this by setting the shortcut
    // to "Alt + any letter". They'll work with this line, but not if it's
    // commented out.
    keys = keys.filter(key => !pressedModKeys.includes(key))
    liftAlt = pressedModKeys.includes('Alt')
  }

  if (liftAlt) liftAlt = liftAltForCopy()
  for (const key of keys) {
    uIOhook.keyToggle(UiohookKey[key as UiohookKeyT], 'down')
  }

  // finally press `C` to copy text
  uIOhook.keyTap(UiohookKey.C)

  keys.reverse()
  for (const key of keys) {
    uIOhook.keyToggle(UiohookKey[key as UiohookKeyT], 'up')
  }
  if (liftAlt) restoreAltAfterCopy()
}

function isStashArea (mouse: UiohookWheelEvent, poeWindow: GameWindow): boolean {
  if (!poeWindow.bounds ||
      mouse.x > (poeWindow.bounds.x + poeWindow.uiSidebarWidth)) return false

  return (mouse.y > (poeWindow.bounds.y + poeWindow.bounds.height * 154 / 1600) &&
          mouse.y < (poeWindow.bounds.y + poeWindow.bounds.height * 1192 / 1600))
}

function eventToString (e: { keycode: number, ctrlKey: boolean, altKey: boolean, shiftKey: boolean }) {
  const { ctrlKey, shiftKey, altKey } = e

  let code = UiohookToName[e.keycode]
  if (!code) return 'not_supported_key'

  if (code === 'Shift' || code === 'Alt' || code === 'Ctrl') return code

  if (ctrlKey && shiftKey && altKey) code = `Ctrl + Shift + Alt + ${code}`
  else if (shiftKey && altKey) code = `Shift + Alt + ${code}`
  else if (ctrlKey && shiftKey) code = `Ctrl + Shift + ${code}`
  else if (ctrlKey && altKey) code = `Ctrl + Alt + ${code}`
  else if (altKey) code = `Alt + ${code}`
  else if (ctrlKey) code = `Ctrl + ${code}`
  else if (shiftKey) code = `Shift + ${code}`

  return code
}

function shortcutToElectron (shortcut: string) {
  return shortcut
    .split(' + ')
    .map(k => KeyToElectron[k as keyof typeof KeyToElectron])
    .join('+')
}
