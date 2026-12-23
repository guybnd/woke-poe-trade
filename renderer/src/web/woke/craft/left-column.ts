// The window's left column: as wide as you drag the bar beside it.
import { ref } from 'vue'

export const LEFT_MIN = 240
export const MAIN_MIN = 380

export function useLeftColumn (setWidth: (px: number) => void) {
  const leftEl = ref<HTMLElement | null>(null)
  // The bar between the left side and the lists. The window may be zoomed (UI
  // size), so screen px are turned into the column's own px first.
  const dragging = ref(false)
  function splitDown (e: PointerEvent) {
    const el = leftEl.value
    const layout = el?.parentElement
    if (!el || !layout || e.button !== 0) return
    e.preventDefault()
    const bar = e.currentTarget as HTMLElement
    bar.setPointerCapture(e.pointerId)
    dragging.value = true
    const rect = el.getBoundingClientRect()
    const scale = rect.width ? el.offsetWidth / rect.width : 1
    const from = el.offsetWidth
    const max = Math.max(LEFT_MIN, layout.clientWidth - (el.offsetLeft - layout.offsetLeft) - MAIN_MIN)
    // By how far the pointer moved, so the bar doesn't jump on the first move.
    const move = (m: PointerEvent) => {
      if (!(m.buttons & 1)) return up()
      setWidth(Math.round(Math.min(max, Math.max(LEFT_MIN, from + (m.clientX - e.clientX) * scale))))
    }
    // Lost capture covers the game taking focus mid-drag: pointerup never comes then.
    const ends = ['pointerup', 'pointercancel', 'lostpointercapture'] as const
    function up () {
      dragging.value = false
      bar.removeEventListener('pointermove', move)
      for (const t of ends) bar.removeEventListener(t, up)
    }
    bar.addEventListener('pointermove', move)
    for (const t of ends) bar.addEventListener(t, up)
  }
  return { leftEl, dragging, splitDown }
}
