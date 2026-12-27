// In the native app the page is off screen while you play and while no tool is
// open. The notes up then, or still up when the page goes, are shown by the app;
// an Undo comes back as 'note-undo' (NativeDock.vue). The app hears of those on
// screen too, so its Ctrl + Z is for the newest of all.
import { onMounted, onUnmounted, watch } from 'vue'
import { Host } from '@/web/background/IPC'
import { toasts } from '../ui/layer'
import type { Toast } from '../ui/layer'

/** Where one stands, as shares of the screen; none for the foot of the screen, or by an icon. */
function placeOf (t: Toast): [number, number] | undefined {
  const [w, h] = [window.innerWidth, window.innerHeight]
  if (t.icon || !(w > 0 && h > 0) || (Math.abs(t.x - w / 2) < 1 && Math.abs(t.y - (h - 80)) < 1)) return undefined
  return [t.x / w, t.y / h]
}

export function useNotesOut () {
  let said = ''
  function tell () {
    const there = !document.hidden
    const now = Date.now()
    const up = toasts.value.filter(t => t.until > now)
    const what = `${there} ${up.map(t => t.id).join()}`
    if (what === said) return
    said = what
    const list = up.map(t => ({
      n: t.id, text: t.text, undo: t.undo != null, clickOnly: t.clickOnly, clicks: t.clickable, icon: t.icon, at: placeOf(t), ms: t.until - now, age: now - t.since
    }))
    Host.sendEvent({ name: 'OVERLAY->MAIN::woke-dock', payload: { kind: 'notes', there, list } })
  }
  watch(toasts, tell, { flush: 'sync' })
  // None yet: a page that started again counts them from the start.
  onMounted(tell)
  document.addEventListener('visibilitychange', tell)
  onUnmounted(() => { document.removeEventListener('visibilitychange', tell) })
}
