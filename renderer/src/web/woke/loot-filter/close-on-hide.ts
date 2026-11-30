// A popup drawn on <body> (Teleport) lives outside its window, so it closes on
// its own when the overlay goes inactive or hides (alt-tab to the game), or
// when what it hangs from stops being shown (its window hidden). Guy
// 2026-11-30: the step popover stayed over the game after an alt-tab.
import { Host } from '@/web/background/IPC'

export function closeOnHide (close: () => void, anchor?: () => Element | null | undefined): () => void {
  const subs = [
    Host.onEvent('MAIN->OVERLAY::focus-change', (s) => { if (!s.overlay) close() }),
    Host.onEvent('MAIN->OVERLAY::visibility', (e) => { if (!e.isVisible) close() })
  ]
  const onVis = () => { if (document.hidden) close() }
  document.addEventListener('visibilitychange', onVis)
  // A hidden window (display: none) leaves its anchor with no size.
  let io: IntersectionObserver | null = null
  const el = anchor?.()
  if (el && typeof IntersectionObserver !== 'undefined') {
    io = new IntersectionObserver((list) => {
      if (list.some(x => !x.isIntersecting && x.boundingClientRect.width === 0 && x.boundingClientRect.height === 0)) close()
    })
    io.observe(el)
  }
  return () => {
    for (const s of subs) s.abort()
    document.removeEventListener('visibilitychange', onVis)
    io?.disconnect()
  }
}
