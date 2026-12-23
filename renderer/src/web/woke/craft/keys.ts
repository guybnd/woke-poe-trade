// Craft's keys and mouse buttons, and which presses are meant for it: Ctrl+Z /
// Ctrl+Y and the mouse's Back and Forward step through the craft from anywhere
// while the window shows; 1 to 9 and Space only for a press in Craft's window,
// or on the plain page with the last click in Craft.
import { onBeforeUnmount, onMounted } from 'vue'
import { MOUSE_BACK, MOUSE_FORWARD, takeMouseNav } from '../ui/mouse-nav'

export interface CraftKeys {
  shown: () => boolean
  /** One step back (-1) or forward (1) in the craft. */
  step: (by: number) => void
  /** Pick up the rail's n-th orb, from 0. */
  pick: (n: number) => void
  /** Space: use the held currency. */
  use: () => void
  escape: () => void
}

const windowOf = (t: EventTarget | null) => (t as Element | null)?.closest?.('[id^="widget-"]') ?? null
const isCraft = (win: Element) => !!win.querySelector('[data-craft]')
const typing = (t: EventTarget | null) => t instanceof HTMLInputElement || t instanceof HTMLTextAreaElement
const sideButton = (e: MouseEvent) => e.button === MOUSE_BACK || e.button === MOUSE_FORWARD

export function useCraftKeys (on: CraftKeys) {
  // A click on another window's plain part leaves focus on the page, so focus
  // alone can't tell whose the next key is.
  let lastDownInCraft = false
  function noteDown (e: PointerEvent) {
    const win = windowOf(e.target)
    lastDownInCraft = !!win && isCraft(win)
  }
  function keyDown (e: KeyboardEvent) {
    if (e.key === 'Escape') { on.escape(); return }
    // Another window's undo (or a note's) took this press first.
    if (e.defaultPrevented || !on.shown()) return
    if (e.ctrlKey) undoKeys(e)
    else if (!e.altKey && !e.metaKey) railKeys(e)
  }
  function undoKeys (e: KeyboardEvent) {
    // Typing in a search box: its own undo.
    // (Not the item level's slider or number box: Ctrl+Z there undoes the step.)
    if (typing(e.target) && !['range', 'number'].includes((e.target as HTMLInputElement).type)) return
    const k = e.key.toLowerCase()
    const by = k === 'z' ? (e.shiftKey ? 1 : -1) : k === 'y' ? 1 : 0
    if (!by) return
    on.step(by)
    e.preventDefault()
  }
  // Keys 1 to 9 pick up the rail's orbs in order (again: let it go), Space uses
  // the held one (Guy, 19 Dec, pick B). Never while typing, nor for another window.
  function railKeys (e: KeyboardEvent) {
    const t = e.target
    if (typing(t) || t instanceof HTMLSelectElement || (t instanceof HTMLElement && t.isContentEditable)) return
    const win = windowOf(t)
    const page = t === document.body || t === document.documentElement || t === document || t === window
    if (win ? !isCraft(win) : !(page && lastDownInCraft)) return
    const digit = /^[1-9]$/.test(e.key)
    if (!digit && e.key !== ' ' && e.code !== 'Space') return
    // Craft's key even past the last orb or held down: never a search, and
    // Space never clicks the focused button (the orb last clicked).
    e.preventDefault()
    if (e.repeat) return
    if (digit) on.pick(Number(e.key) - 1)
    else on.use()
  }
  function mouseUp (e: MouseEvent) {
    if (!sideButton(e) || e.defaultPrevented || !on.shown()) return
    // A press on another window is that window's Back (mouse-nav.ts), not Craft's.
    const win = windowOf(e.target)
    if (win && !isCraft(win)) return
    e.preventDefault()
    takeMouseNav(e)
    on.step(e.button === MOUSE_BACK ? -1 : 1)
  }
  // Back/Forward also navigate the page in Chromium: stop that on mousedown.
  const noNav = (e: MouseEvent) => { if (sideButton(e) && on.shown()) e.preventDefault() }
  onMounted(() => {
    window.addEventListener('keydown', keyDown)
    window.addEventListener('pointerdown', noteDown, true)
    window.addEventListener('mouseup', mouseUp)
    window.addEventListener('mousedown', noNav)
  })
  onBeforeUnmount(() => {
    window.removeEventListener('keydown', keyDown)
    window.removeEventListener('pointerdown', noteDown, true)
    window.removeEventListener('mouseup', mouseUp)
    window.removeEventListener('mousedown', noNav)
  })
  return {
    /** Opened from the game by its key: the keys are Craft's until a click elsewhere
     *  (Guy, 20 Dec: 1 or 2 right after Alt + C started a search instead). */
    own () { lastDownInCraft = true }
  }
}
