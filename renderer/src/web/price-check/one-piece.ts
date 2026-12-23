// The price check shows in one piece (Guy's pick B, 22 Dec): the title bar,
// the side cards and the body used to appear one after another over about a
// third of a second, and a late chip row pushed the mods down. The window
// waits, unseen, until its parts have loaded and drawn, then shows whole.
// Guy, 23 Dec: finished within 150 ms of the key press, so it shows on the
// first frame it's ready: no set wait and no fade-in (it had both, 180 ms).
// A check that takes longer than MAX_MS shows as it is by then.
import { nextTick, shallowRef } from 'vue'
import type { ShallowRef } from 'vue'
import { motionOff } from '@/web/woke/ui/motion'
import { partsLoading } from './lazy-part'

const MAX_MS = 420
// Once the window is laid out, pictures not read yet hold it this long at
// most: art that comes from a website must not.
const PICTURES_MS = 40
// Pictures asked for ahead of the layout, at most: a window's worth.
const EARLY_PICTURES = 60
// Taller than a bare title bar: the body has drawn.
const BODY_PX = 80
// Longer than the window's fade shut (--w-dur-out).
const LEAVE_MS = 220

function boxesOf (root: HTMLElement): { key: string, tall: boolean } {
  let key = ''
  const add = (el: Element) => {
    const r = el.getBoundingClientRect()
    if (!r.width || !r.height) return
    key += `${Math.round(r.x)},${Math.round(r.y)},${Math.round(r.width)},${Math.round(r.height)};`
  }
  for (const kid of root.children) {
    add(kid)
    for (const inner of kid.children) add(inner)
  }
  // The window's body (or the small card) has drawn, not just a title bar.
  const main = root.querySelector('#price-window, [data-testid="instant-ninja-card"]')
  const tall = !!main && main.getBoundingClientRect().height > BODY_PX
  return { key, tall }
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
function readPicturesEarly (root: HTMLElement) {
  let left = EARLY_PICTURES
  for (const img of root.getElementsByTagName('img')) {
    if (img.loading !== 'lazy' || img.complete || !img.src.startsWith(location.origin)) continue
    img.loading = 'eager'
    if (--left === 0) return
  }
}

export function useOnePiece (root: ShallowRef<HTMLElement | null>) {
  // While true the window is drawn but unseen (opacity 0).
  const settling = shallowRef(false)
  let run = 0

  function reveal (id: number) {
    if (id === run) settling.value = false
  }

  function start () {
    const id = ++run
    if (motionOff() || typeof requestAnimationFrame === 'undefined') { settling.value = false; return }
    settling.value = true
    const t0 = performance.now()
    let last = ''
    let laidOut = 0
    nextTick(() => { if (id === run && root.value) readPicturesEarly(root.value) })
    const step = () => {
      if (id !== run) return
      const el = root.value
      if (!el) { reveal(id); return }
      readPicturesEarly(el)
      const { key, tall } = boxesOf(el)
      if (tall) laidOut ||= performance.now()
      const still = key === last
      last = key
      const waited = performance.now() - t0
      const ready = tall && still && !partsLoading() && (performance.now() - laidOut >= PICTURES_MS || picturesRead(el))
      if (ready || waited >= MAX_MS) { reveal(id); return }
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
