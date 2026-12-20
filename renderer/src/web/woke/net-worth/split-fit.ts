// The Per hour time bar's labels sit inside its segments (Guy's pick A,
// 2026-12-19): "Maps 2h 10m" when it fits, else "2h 10m", else nothing (the
// segment's hover still says it). Widths are estimated from the text length
// at the bar's 11px figures, so the bar never wraps or grows.

import { shallowRef, watch, type Ref } from 'vue'

export interface SplitPart { id: string, short: string, ms: number }

const CHAR_PX = 7 // an 11px (--w-fs-xs) figure or letter, with a little room
const PAD_PX = 8 // 4px each side inside the segment

export function fitsIn (text: string, px: number): boolean {
  return text.length * CHAR_PX + PAD_PX <= px
}

/** Each part's label for a bar `widthPx` wide; '' when nothing fits. */
export function splitLabels (parts: SplitPart[], widthPx: number, span: (ms: number) => string): Record<string, string> {
  const total = parts.reduce((s, x) => s + x.ms, 0)
  const out: Record<string, string> = {}
  for (const x of parts) {
    const px = total > 0 ? widthPx * x.ms / total : 0
    const long = `${x.short} ${span(x.ms)}`
    const short = span(x.ms)
    out[x.id] = fitsIn(long, px) ? long : fitsIn(short, px) ? short : ''
  }
  return out
}

/** An element's width, kept current (measured on the next frame, as the tab strip does). */
export function useWidth (el: Ref<HTMLElement | null | undefined>): Ref<number> {
  const width = shallowRef(0)
  watch(el, (node, _, onCleanup) => {
    if (!node) return
    width.value = node.clientWidth
    if (typeof ResizeObserver === 'undefined') return
    let frame = 0
    const ro = new ResizeObserver(() => {
      cancelAnimationFrame(frame)
      frame = requestAnimationFrame(() => { width.value = node.clientWidth })
    })
    ro.observe(node)
    onCleanup(() => { cancelAnimationFrame(frame); ro.disconnect() })
  }, { immediate: true, flush: 'post' })
  return width
}
