// PoE 2 stash sync for Net worth: the switch and the file main keeps
// (poe2-stash-sync.ts), read when the window opens and kept current by main's
// events while a sync runs.
import { computed, shallowRef, watch } from 'vue'
import { MainProcess } from '@/web/background/IPC'
import { hostRequest } from '../shared/host'
import { listedRead } from './poe2-stash'
import type { Poe2StashReply } from './poe2-stash'
import { notePendingRead } from './pending-store'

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

// The categories the sync leaves out, and what each is called.
export const poe2Exclusions = shallowRef<{ excluded: string[], options: Array<{ key: string, label: string }> } | null>(null)
export const poe2ExclusionLabels = computed(() => Object.fromEntries((poe2Exclusions.value?.options ?? []).map(o => [o.key, o.label])))

export async function loadPoe2Exclusions () {
  poe2Exclusions.value = await hostRequest('poe2-sync-exclusions', {}, 15_000).catch(() => poe2Exclusions.value)
}

// Takes effect at once on what's shown (main drops those items from its
// answer); the next sync no longer asks for them.
export async function setPoe2Exclusions (exclude: string[]) {
  poe2Exclusions.value = await hostRequest('poe2-sync-exclusions', { exclude }, 15_000)
  if (loadedFor) await loadPoe2Stash(loadedFor)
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

// The whole reply when a sync ends; while it runs, its status only (kept
// with the items already shown).
MainProcess.onEvent('MAIN->CLIENT::woke-event', ({ topic, data }) => {
  if (topic !== 'poe2-stash' || !data || typeof data !== 'object') return
  const d = data as Partial<Poe2StashReply> & { statusOnly?: boolean }
  if (d.league !== loadedFor) return
  if (d.statusOnly) {
    const status: Partial<Poe2StashReply> & { statusOnly?: boolean } = { ...d }
    delete status.statusOnly
    if (reply.value) reply.value = { ...reply.value, ...status, nextSyncAt: status.nextSyncAt ?? reply.value.nextSyncAt }
    return
  }
  if (ok(d)) reply.value = d
})

// Each finished sync feeds Listed (pending-store.ts): the items with a price
// note are your listings, each keeping the first time a sync saw it. Once per
// sync and set of listings: a category left out in Settings (main drops its
// items from the answer at once) drops its listings too.
let listedFor = ''
watch(reply, (r) => {
  const read = listedRead(r)
  if (!r || !read) return
  const key = `${r.league}|${read.at}|${read.listings.map(l => l.id).join(',')}`
  if (key === listedFor) return
  listedFor = key
  notePendingRead(r.league, read).catch(() => { listedFor = '' })
})
