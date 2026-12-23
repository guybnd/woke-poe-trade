// The price check shows in one piece (Guy's pick B, 22 Dec): the title bar,
// the side cards and the body used to appear one after another over about a
// third of a second, and a late chip row pushed the mods down. The window
// waits, unseen, until its parts have loaded and drawn, then fades in whole.
// Guy, 23 Dec: everything drawn within 150 ms of the key press, fade included.
// So there's no set wait (it had one of 60 ms), and the fade takes the time
// that's left. A check that takes longer than MAX_MS shows as it is by then.
import { nextTick, shallowRef } from 'vue'
import type { ShallowRef } from 'vue'
import { motionOff } from '@/web/woke/ui/motion'
import { partsLoading } from './lazy-part'

const MAX_MS = 420
// The fade is over this long after the key press, unless the drawing took too long for that.
// Under 150 by what the screen adds: a frame or two before it starts and after it ends.
const DUE_MS = 115
// Shorter than this it reads as a blink; the longest is the fade it had.
const FADE_MIN_MS = 50
const FADE_MAX_MS = 120
// Once the window is laid out, pictures not read yet hold it a frame at most:
// one never shown before takes 40 ms, and lands early in the fade. No hold at
// all once the shortest fade would end late.
const PICTURES_MS = 16
// Pictures asked for ahead of the layout, at most: a window's worth.
const EARLY_PICTURES = 60
// Taller than a bare title bar: the body has drawn.
const BODY_PX = 80
// Longer than the window's fade shut (--w-dur-out).
const LEAVE_MS = 220

// The window's body (or the small card) has drawn, not just a title bar.
function bodyDrawn (root: HTMLElement): boolean {
  const main = root.querySelector('#price-window, [data-testid="instant-ninja-card"]')
  return !!main && main.getBoundingClientRect().height > BODY_PX
}

/** Every picture in view is in. The ones further down a list load as you scroll. */
export function picturesRead (root: HTMLElement): boolean {
  for (const img of root.getElementsByTagName('img')) {
    if (img.complete) continue
    const r = img.getBoundingClientRect()
    if (r.bottom > 0 && r.top < window.innerHeight && r.right > 0 && r.left < window.innerWidth) return false
  }
  return true
}

/** The app's own art is asked for as soon as the rows exist: a lazy picture waits until it's laid out, and pops in after the window. */
function readPicturesEarly (root: HTMLElement, left: number): number {
  for (const img of root.getElementsByTagName('img')) {
    if (left <= 0) break
    if (img.loading !== 'lazy' || img.complete || !img.src.startsWith(location.origin)) continue
    img.loading = 'eager'
    left--
  }
  return left
}

export function useOnePiece (root: ShallowRef<HTMLElement | null>) {
  // While true the window is drawn but unseen (opacity 0).
  const settling = shallowRef(false)
  let run = 0
  let fade: Animation | null = null

  function reveal (id: number, due: number) {
    if (id !== run) return
    settling.value = false
    const el = root.value
    if (!el) return
    const left = due - performance.now()
    // To whatever it shows at (a pinned window is see-through). After Vue
    // drops the opacity 0 and before this frame paints, so it never blinks
    // in at full strength first.
    nextTick(() => {
      if (id !== run) return
      const to = getComputedStyle(el).opacity
      fade = el.animate([{ opacity: 0 }, { opacity: to }], { duration: Math.min(FADE_MAX_MS, Math.max(FADE_MIN_MS, left)), easing: 'ease-out' })
    })
  }

  /** `pressedMs`: how long ago the key was pressed. */
  function start (pressedMs = 0) {
    const id = ++run
    // A fade still running would show the new check half drawn, and set how far the next one goes.
    fade?.cancel()
    if (motionOff() || typeof requestAnimationFrame === 'undefined') { settling.value = false; return }
    settling.value = true
    const t0 = performance.now()
    const due = t0 - pressedMs + DUE_MS
    let laidOut = 0
    let early = EARLY_PICTURES
    nextTick(() => { if (id === run && root.value) early = readPicturesEarly(root.value, early) })
    const step = () => {
      if (id !== run) return
      const el = root.value
      if (!el) { reveal(id, due); return }
      early = readPicturesEarly(el, early)
      const now = performance.now()
      if (bodyDrawn(el)) laidOut ||= now
      const ready = laidOut && !partsLoading() && (now >= due - FADE_MIN_MS || now - laidOut >= PICTURES_MS || picturesRead(el))
      if (ready || now - t0 >= MAX_MS) { reveal(id, due); return }
      requestAnimationFrame(step)
    }
    requestAnimationFrame(step)
  }

  // The window closed: it stays unseen while it fades shut (a window the
  // player never saw doesn't flash up to fade out), then is never left unseen.
  function cancel () {
    const id = ++run
    if (!settling.value) return
    setTimeout(() => { if (id === run) settling.value = false }, LEAVE_MS)
  }

  return { settling, start, cancel }
}
