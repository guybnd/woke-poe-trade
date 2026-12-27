// The native app draws a dock card this page laid out, and says what the mouse
// is on there (dock/NativeDock.vue): that counts as the pointer being on it.
let on: Element | null = null
export function setAppHover (el: Element | null) { on = el }

/** The pointer is on it, here or on its picture in the app. */
export const isHovered = (el: Element) => el.matches(':hover') || (on != null && el.contains(on))

/** After `ms`. At once for the app: it waited already, and timers are slow in a page off screen. */
export function afterRest (fn: () => void, ms: number): ReturnType<typeof setTimeout> | undefined {
  if (on == null) return setTimeout(fn, ms)
  fn()
  return undefined
}
