// Stand-in for main/native/addon.ts: the hook addon becomes the fake game's
// input. The app's own hook code (main/native/uiohook) runs on top, so hotkeys
// behave as in the app.
import { game } from '../game'
import type { HookAddon } from '../../../main/native/uiohook'

type OnEvent = Parameters<HookAddon['start']>[0]

let listener: OnEvent | null = null

const HOW = ['tap', 'down', 'up'] as const

const hook: HookAddon = {
  start (onEvent) { listener = onEvent },
  stop () { listener = null },
  keyTap (key, how) { game.onKey(key, HOW[how]) }
}

// The player's input.
export const fakeHook = {
  emit (e: unknown) { listener?.(e as Parameters<OnEvent>[0]) }
}

export function loadAddon (_name: string) { return hook }
