// The global keyboard and mouse hook, and the keys the app presses for the
// player. The addon (source/) runs the Windows hook on its own thread and hands
// every event to one callback here, on the main thread, a moment later: nothing
// here can swallow or delay a key.
import { EventEmitter } from 'events'
import { loadAddon } from '../addon'

export { UiohookKey } from './keys'

// What the addon calls each kind of event (event_type in uiohook.h).
export enum EventType {
  EVENT_KEY_PRESSED = 4,
  EVENT_KEY_RELEASED = 5,
  EVENT_MOUSE_PRESSED = 7,
  EVENT_MOUSE_RELEASED = 8,
  EVENT_MOUSE_MOVED = 9,
  EVENT_MOUSE_WHEEL = 11
}

interface InputEvent {
  time: number // Windows' event clock, ms
  altKey: boolean
  ctrlKey: boolean
  metaKey: boolean
  shiftKey: boolean
}

export interface UiohookKeyboardEvent extends InputEvent {
  type: EventType.EVENT_KEY_PRESSED | EventType.EVENT_KEY_RELEASED
  keycode: number // see keys.ts
}

// Positions are physical screen pixels on Windows, not DIP.
export interface UiohookMouseEvent extends InputEvent {
  type: EventType.EVENT_MOUSE_PRESSED | EventType.EVENT_MOUSE_RELEASED | EventType.EVENT_MOUSE_MOVED
  x: number
  y: number
  button: unknown // 0 none, 1 left, 2 right, 3 middle, 4 and 5 the side buttons
  clicks: number
}

export interface UiohookWheelEvent extends InputEvent {
  type: EventType.EVENT_MOUSE_WHEEL
  x: number
  y: number
  clicks: number
  amount: number // lines a notch scrolls, from Windows' settings
  direction: number // 3 vertical, 4 horizontal
  rotation: number // below 0 is up (away from the player)
}

type HookEvent = UiohookKeyboardEvent | UiohookMouseEvent | UiohookWheelEvent

interface HookEvents {
  keydown: [UiohookKeyboardEvent]
  keyup: [UiohookKeyboardEvent]
  mousedown: [UiohookMouseEvent]
  mouseup: [UiohookMouseEvent]
  mousemove: [UiohookMouseEvent]
  wheel: [UiohookWheelEvent]
}

// How a key is sent (key_tap_type in the addon).
const TAP = 0
const DOWN = 1
const UP = 2

export interface HookAddon {
  // Returns once the hook runs; throws when Windows refuses it.
  start: (onEvent: (e: HookEvent) => void) => void
  stop: () => void
  keyTap: (key: number, how: typeof TAP | typeof DOWN | typeof UP) => void
}

const addon = loadAddon<HookAddon>('uiohook')

class InputHook extends EventEmitter<HookEvents> {
  start () {
    addon.start(e => { this.pass(e) })
  }

  stop () {
    addon.stop()
  }

  // Presses and releases `key` with `modifiers` held around it.
  keyTap (key: number, modifiers: readonly number[] = []) {
    for (const mod of modifiers) addon.keyTap(mod, DOWN)
    addon.keyTap(key, TAP)
    for (const mod of [...modifiers].reverse()) addon.keyTap(mod, UP)
  }

  keyToggle (key: number, to: 'down' | 'up') {
    addon.keyTap(key, to === 'down' ? DOWN : UP)
  }

  private pass (e: HookEvent) {
    switch (e.type) {
      case EventType.EVENT_KEY_PRESSED: this.emit('keydown', e); break
      case EventType.EVENT_KEY_RELEASED: this.emit('keyup', e); break
      case EventType.EVENT_MOUSE_PRESSED: this.emit('mousedown', e); break
      case EventType.EVENT_MOUSE_RELEASED: this.emit('mouseup', e); break
      case EventType.EVENT_MOUSE_MOVED: this.emit('mousemove', e); break
      case EventType.EVENT_MOUSE_WHEEL: this.emit('wheel', e); break
      // The addon also reports a finished click (6), which nothing here uses.
    }
  }
}

export const uIOhook = new InputHook()
