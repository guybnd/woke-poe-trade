// Your Faustus listings for the Listed view (pending.ts), one small doc per
// league. Read again on a click (Refresh), when a run's Start reads them
// anyway, and (Guy, 2026-11-23) by themselves on entering your hideout at
// most every 30 min, once you've read them yourself (autoRefreshListed).
import { shallowRef } from 'vue'
import { hostRequest } from '../shared/host'
import { docStore } from '../shared/doc-store'
import { glanceOfPending, isPendingDoc, mergeRead, pendingKey } from './pending'
import { AUTO_REFRESH_MS, listedGlance, pendingGlanceKey } from './pending-glance'
import type { PendingDoc } from './pending'
import type { FaustusRead } from './faustus'
import { netWorthDocs } from '../shared/net-worth-docs'
import { isPoe2Data } from '@/assets/data'

const sameDoc = (a: PendingDoc, b: PendingDoc | null) => b != null && JSON.stringify(a) === JSON.stringify(b)

const store = docStore<PendingDoc | null>({
  collection: netWorthDocs,
  parse: (d, key) => isPendingDoc(d) && pendingKey(d.league) === key ? d : null,
  empty: () => null
})
export const pendingDoc = store.value
// The leagues whose listings are being read now (a second one waits its turn).
export const pendingReading = shallowRef<ReadonlySet<string>>(new Set())
let loadedFor: string | null = null

export function loadPending (league: string): Promise<boolean> {
  loadedFor = league
  return store.load(pendingKey(league))
}

// A Faustus read of every listing (since 0), from here or a run's Start.
// The league switched while it read: that league's doc is merged and saved
// on its own, and what's shown stays the new league's.
export async function notePendingRead (league: string, read: FaustusRead): Promise<void> {
  loadedFor ??= league
  let next = null as PendingDoc | null
  const saved = await store.update((was) => {
    const merged = mergeRead(was, league, read)
    // The same listings read again (PoE 2's stash file, reopened): no write.
    next = merged === was || sameDoc(merged, was) ? null : merged
    return next ?? was
  }, pendingKey(league))
  // The glance is the PoE 1 dock icon's (WidgetNetWorth): PoE 2 has none.
  if (!saved || !next || isPoe2Data()) return
  const glance = glanceOfPending(next)
  if (listedGlance.value == null || listedGlance.value.league === league) listedGlance.value = glance
  await hostRequest('doc-put', { collection: netWorthDocs(), key: pendingGlanceKey(league), value: glance }).catch(() => {})
}

// Refresh listings: one trade search on your account. `quiet`: the hideout
// refresh, which gives way to a price check (a search of yours) mid-read.
let lastRefresh: Promise<void> = Promise.resolve()
export async function refreshPending (league: string, quiet = false): Promise<void> {
  if (pendingReading.value.has(league)) return
  pendingReading.value = new Set([...pendingReading.value, league])
  // The league switched while another's was read: this one goes after it.
  const refresh = lastRefresh.then(async () => {
    const { readFaustus } = await import('./faustus-read')
    const read = await readFaustus(league, 0, Date.now(), quiet ? { yieldToSearches: true } : undefined)
    await notePendingRead(league, read)
  }).finally(() => {
    pendingReading.value = new Set([...pendingReading.value].filter(l => l !== league))
  })
  lastRefresh = refresh.catch(() => {})
  await refresh
}

// On entering your hideout (the shell calls this): a quiet refresh when the
// last read is 30+ min old. Never before you've read your listings once, and
// not right after a trade search of your own (a price check), so it never
// takes the price check's place in the trade site's limits.
// A failed try counts too: a rate limit or an expired sign-in doesn't retry
// on every hideout entry.
let lastAutoAt = 0
export async function autoRefreshListed (league: string, now = Date.now()): Promise<boolean> {
  if (loadedFor != null && loadedFor !== league) return false
  await loadPending(league)
  const doc = pendingDoc.value
  if (!doc || doc.league !== league || pendingReading.value.size) return false
  if (now - doc.readAt < AUTO_REFRESH_MS || now - lastAutoAt < AUTO_REFRESH_MS) return false
  const { lastTradeSearchAt } = await import('@/web/price-check/trade/pathofexile-trade')
  if (now - lastTradeSearchAt() < 60_000) return false
  lastAutoAt = now
  await refreshPending(league, true)
  return true
}
