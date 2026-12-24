// In the native app the page is off screen while you play and while no tool is
// open. A note made then, or still up when the page goes, is shown by the app;
// its Undo comes back as 'note-undo' (NativeDock.vue).
import { onUnmounted, watch } from 'vue'
import { Host } from '@/web/background/IPC'
import { toasts } from '../ui/layer'

export function useNotesOut () {
  let out = 0
  function tell () {
    const t = document.hidden ? toasts.value.at(-1) : undefined
    const ms = t ? t.until - Date.now() : 0
    const n = t && ms > 0 ? t.id : 0
    if (n === out) return
    out = n
    // Number 0: the page shows its notes itself again, or this one is over.
    Host.sendEvent({ name: 'OVERLAY->MAIN::woke-dock', payload: n ? { kind: 'note', n, text: t!.text, undo: t!.undo != null, icon: t!.icon, ms } : { kind: 'note', n: 0 } })
  }
  watch(toasts, tell, { flush: 'sync' })
  document.addEventListener('visibilitychange', tell)
  onUnmounted(() => { document.removeEventListener('visibilitychange', tell) })
}
