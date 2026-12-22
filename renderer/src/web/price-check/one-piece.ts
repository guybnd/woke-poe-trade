// The price check shows in one piece (Guy's pick B, 22 Dec): the title bar,
// the side cards and the body used to appear one after another over about a
// third of a second, and a late chip row pushed the mods down. Now the
// window waits, unseen, until its parts stop changing size, then fades in
// whole. A check that takes longer than MAX_MS shows as it is by then.
import { nextTick, shallowRef } from 'vue'
import type { ShallowRef } from 'vue'
import { motionOff } from '@/web/woke/ui/motion'

const MAX_MS = 420
// Unchanged for this long: settled.
const STILL_MS = 60
// Taller than a bare title bar: the body has drawn.
const BODY_PX = 80
// Longer than the window's fade shut (--w-dur-out).
const LEAVE_MS = 150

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

export function useOnePiece (root: ShallowRef<HTMLElement | null>) {
  // While true the window is drawn but unseen (opacity 0).
  const settling = shallowRef(false)
  let run = 0

  function reveal (id: number) {
    if (id !== run) return
    settling.value = false
    const el = root.value
    if (!el || typeof el.animate !== 'function') return
    // To whatever it shows at (a pinned window is see-through). After Vue
    // drops the opacity 0 and before this frame paints, so it never blinks
    // in at full strength first.
    nextTick(() => {
      if (id !== run) return
      const to = getComputedStyle(el).opacity
      el.animate([{ opacity: 0 }, { opacity: to }], { duration: 120, easing: 'linear' })
    })
  }

  function start () {
    const id = ++run
    if (motionOff() || typeof requestAnimationFrame === 'undefined') { settling.value = false; return }
    settling.value = true
    const t0 = performance.now()
    let last = ''
    let since = t0
    const step = (now: number) => {
      if (id !== run) return
      const el = root.value
      if (!el) { reveal(id); return }
      const { key, tall } = boxesOf(el)
      if (key !== last) { last = key; since = now }
      if ((tall && now - since >= STILL_MS) || now - t0 >= MAX_MS) { reveal(id); return }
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
