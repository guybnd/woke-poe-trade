// The native app draws the dock over the game itself (spike/native,
// crates/dock/src/play). Its page says what each icon shows, and hears back
// what was clicked.

import { shallowRef } from 'vue'

/** This page runs in the native app. */
export const nativeDock = typeof window !== 'undefined' && (window as unknown as { chrome?: { webview?: unknown } }).chrome?.webview != null

/** The page draws the icons itself: today's app. The tests of the native app ask
 *  for it as well, beside what the app is told, and compare the two. */
export const pageDock = !nativeDock || (window as unknown as { __wokePageDock?: boolean }).__wokePageDock === true

// A page that isn't on screen has slow timers. The app's clock runs these
// instead, while one of them is on.
const clocks = new Map<() => void, { ms: number, at: number }>()
let changed: () => void = () => {}
export function nativeClock (fn: () => void, ms: number): () => void {
  clocks.set(fn, { ms, at: Date.now() })
  changed()
  return () => { clocks.delete(fn); changed() }
}
export function onClocks (fn: () => void) { changed = fn }
/** How often the app has to call; 0 when nothing runs. */
export const clockEvery = () => clocks.size ? Math.min(...[...clocks.values()].map(c => c.ms)) : 0
export function runClocks (now = Date.now()) {
  // A little early counts, or a call just short of its time would wait for the next.
  for (const [fn, c] of [...clocks]) if (now - c.at >= c.ms - 50) { c.at = now; fn() }
}

/** What the app says to the dock before its code is there, as with a key pressed
 *  while this page wasn't up yet. Null once NativeDock.vue listens itself. */
export const earlyDock: { waits: unknown[] | null } = { waits: [] }

/** A line of What's new the app's own card asks to show. WokeOverlay.vue loads
 *  WhatsNew.vue for it: the page may have started only now, with no line left. */
export const newsAsked = shallowRef<string | null>(null)

/** Things of an icon that only its widget can do, by icon and name. */
export const nativeActs = new Map<string, (arg: string) => void>()
