// The trade allowance as main last saw it (op and woke-event
// 'trade-allowance'), asked again every few seconds while a meter shows so a
// window that ran out drops back, plus the stash sync's pause.
import { onMounted, onUnmounted, shallowRef } from 'vue'
import type { WokeTradeAllowance } from '@ipc/woke-ops'
import { MainProcess } from '@/web/background/IPC'
import { hostRequest } from '../shared/host'
import { isPoe2Data } from '@/assets/data'
import { askPoe2StashOn } from '../net-worth/poe2-stash-store'

export const allowance = shallowRef<WokeTradeAllowance | null>(null)
export const now = shallowRef(Date.now())
// Stash sync paused until (ms), null: not paused.
export const syncPausedUntil = shallowRef<number | null>(null)

const ok = (r: unknown): r is WokeTradeAllowance => !!r && typeof r === 'object' && Array.isArray((r as WokeTradeAllowance).usage)

export async function loadAllowance () {
  const r = await hostRequest('trade-allowance', {}, 10_000).catch(() => null)
  if (ok(r)) allowance.value = r
  now.value = Date.now()
}

MainProcess.onEvent('MAIN->CLIENT::woke-event', ({ topic, data }) => {
  if (topic !== 'trade-allowance' || !ok(data)) return
  allowance.value = data
  now.value = Date.now()
})

let users = 0
let timer: ReturnType<typeof setInterval> | undefined
// Every mounted meter keeps the numbers fresh; the last one to go stops it.
export function useAllowance () {
  onMounted(() => {
    if (users++ === 0) {
      loadAllowance().catch(() => {})
      readSyncPause().catch(() => {})
      // Whether the PoE 2 stash sync is on (no Exclude or Pause without it),
      // even before Net worth or Settings asked.
      if (isPoe2Data()) askPoe2StashOn().catch(() => {})
      timer = setInterval(() => { loadAllowance().catch(() => {}) }, 5000)
    }
  })
  onUnmounted(() => {
    if (--users === 0) { clearInterval(timer); timer = undefined }
  })
  return { allowance, now }
}

// The stash sync's pause lives with the stash reader: when that's off, the op
// isn't there and there is no sync to pause.
export async function readSyncPause () {
  const r = await hostRequest('poe2-stash-sync-pause', {}, 10_000).catch(() => null)
  syncPausedUntil.value = r && typeof r.pausedUntil === 'number' ? r.pausedUntil : null
}

export async function pauseSync (minutes: number) {
  const r = await hostRequest('poe2-stash-sync-pause', { minutes }, 10_000)
  syncPausedUntil.value = typeof r?.pausedUntil === 'number' ? r.pausedUntil : null
}
