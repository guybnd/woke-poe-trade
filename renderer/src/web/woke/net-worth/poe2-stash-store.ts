// PoE 2 stash sync for Net worth: the switch and the file main keeps
// (poe2-stash-sync.ts), read when the window opens and kept current by main's
// events while a sync runs.
import { computed, shallowRef } from 'vue'
import { MainProcess } from '@/web/background/IPC'
import { hostRequest } from '../shared/host'
import type { Poe2StashReply } from './poe2-stash'

const reply = shallowRef<Poe2StashReply | null>(null)
// null: not asked yet (or the stash reader is off).
const on = shallowRef<boolean | null>(null)
let loadedFor: string | null = null

export const poe2Stash = computed(() => reply.value)
export const poe2StashOn = computed(() => on.value)

const ok = (r: unknown): r is Poe2StashReply => !!r && typeof r === 'object' && Array.isArray((r as Poe2StashReply).items)

// 'none' reads the file; 'manual' starts a sync (main paces it, the reply
// comes at once and the progress as events).
export async function loadPoe2Stash (league: string | null, read: 'none' | 'manual' = 'none') {
  if (!league) { reply.value = null; loadedFor = null; return }
  if (loadedFor !== league) reply.value = null
  loadedFor = league
  const r = await hostRequest('poe2-stash', { league, read }, 15_000).catch(() => null)
  if (loadedFor !== league) return
  if (r && typeof r === 'object' && (r as { off?: boolean }).off) { on.value = false; reply.value = null; return }
  if (ok(r) && r.league === league) { on.value = true; reply.value = r }
}

export async function setPoe2StashOn (value: boolean): Promise<void> {
  const r = await hostRequest('poe2-stash-sync-set', { on: value }, 15_000)
  on.value = r?.on === true
  if (!on.value) reply.value = null
}

// The switch's state, asked once (Settings).
export async function askPoe2StashOn (): Promise<boolean | null> {
  const r = await hostRequest('poe2-stash', {}, 15_000).catch(() => undefined)
  if (r === undefined) return on.value
  on.value = !(r && typeof r === 'object' && (r as { off?: boolean }).off)
  return on.value
}

MainProcess.onEvent('MAIN->CLIENT::woke-event', ({ topic, data }) => {
  if (topic !== 'poe2-stash' || !ok(data)) return
  if (data.league === loadedFor) reply.value = data
})
