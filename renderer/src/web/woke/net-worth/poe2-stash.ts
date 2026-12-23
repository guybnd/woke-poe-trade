// PoE 2 stash sync (main/src/woke/personal/poe2-stash-sync.ts) for Net worth:
// your public tabs' items, grouped by tab and valued at poe.ninja's PoE 2
// prices. Pure: no Vue, no requests.
import type { Sale } from './sales'

// What main sends for one item: a sale's item fields, where it sits, its note.
export interface Poe2StashItem extends Omit<Sale, 'at' | 'price' | 'tab'> {
  tab: string
  x: number
  y: number
  ask: { amount: number, currency: string } | null
  indexed: number
  readAt: number
  category?: string
}

export interface Poe2StashReply {
  league: string
  items: Poe2StashItem[]
  listedAt: number | null
  listed: number | null
  readAt: number | null
  running: boolean
  phase: 'listing' | 'reading' | null
  progress: { done: number, total: number } | null
  waiting: number
  unseen: number
  error: { kind: 'signed-out' | 'rate-limited' | 'failed' | 'busy', message: string, retryAt?: number } | null
  // A running sync paused for its share of the allowance: when it carries on.
  resumeAt?: number | null
  // When Sync now is allowed again (main's 15-minute cooldown); null: now.
  nextSyncAt?: number | null
  // Trade categories left out (Settings); their items aren't in items.
  excluded?: string[]
  // The last sync's calls by top category ('all': the first search).
  requests?: Record<string, { searches: number, fetches: number }>
  // The categories left out when a sync last read everything it listed; null:
  // none has yet. Stash files from before this lack it.
  readOnce?: string[] | null
}

// What a sync's total covers: the left-out categories, null while part of the
// stash was never read (the next sync may only be getting to it), undefined
// when the file can't say (saved before this was kept).
export function scopeOf (r: Pick<Poe2StashReply, 'readOnce' | 'excluded' | 'waiting' | 'error'>): string | null | undefined {
  const excluded = r.excluded ?? []
  if (r.readOnce === undefined) return r.waiting > 0 || r.error ? null : undefined
  if (!r.readOnce || !r.readOnce.every(k => excluded.includes(k))) return null
  return [...excluded].sort().join(',')
}

// The note under the tabs for left-out categories: "Gems and Currency not counted".
export function excludedLine (excluded: string[] | undefined, labels: Record<string, string>): string {
  const names = (excluded ?? []).map(k => labels[k] ?? k)
  if (!names.length) return ''
  const list = names.length === 1 ? names[0] : `${names.slice(0, -1).join(', ')} and ${names.at(-1)}`
  return `${list} not counted (left out in Settings)`
}

// Sync now's label: "Sync now", or "Sync now in 12 min" while cooling down.
export function syncNowLabel (nextSyncAt: number | null | undefined, now: number): string {
  if (nextSyncAt == null || nextSyncAt <= now) return 'Sync now'
  return `Sync now in ${Math.max(1, Math.ceil((nextSyncAt - now) / 60_000))} min`
}

// Each one's value in chaos, or null when poe.ninja has no price for it.
export type EachOf = (item: Poe2StashItem) => number | null

export interface StashLine {
  item: Poe2StashItem
  // chaos for the whole stack; null: no price.
  value: number | null
}

export interface StashTab {
  name: string
  lines: StashLine[]
  value: number
  count: number
  unpriced: number
}

// The site gives a tab only its name: two tabs of one name read as one.
export function groupTabs (items: Poe2StashItem[], each: EachOf): { tabs: StashTab[], total: number, unpriced: number } {
  const byTab = new Map<string, StashTab>()
  for (const item of items) {
    const name = item.tab || 'Unnamed tab'
    let tab = byTab.get(name)
    if (!tab) { tab = { name, lines: [], value: 0, count: 0, unpriced: 0 }; byTab.set(name, tab) }
    const e = each(item)
    const value = e != null && e > 0 ? e * Math.max(1, item.stack) : null
    tab.lines.push({ item, value })
    tab.count++
    if (value == null) tab.unpriced++
    else tab.value += value
  }
  const tabs = [...byTab.values()]
  for (const t of tabs) t.lines.sort((a, b) => (b.value ?? -1) - (a.value ?? -1) || a.item.y - b.item.y || a.item.x - b.item.x)
  tabs.sort((a, b) => b.value - a.value || a.name.localeCompare(b.name))
  return { tabs, total: tabs.reduce((s, t) => s + t.value, 0), unpriced: tabs.reduce((s, t) => s + t.unpriced, 0) }
}

// The Sale shape the item tooltip and poe.ninja lookups take (they read only
// the item fields).
export function asSale (item: Poe2StashItem): Sale {
  return { ...item, at: item.indexed, price: item.ask ?? { amount: 0, currency: '' }, tab: { name: item.tab, x: item.x, y: item.y } }
}

// The progress line while a sync runs.
export function syncLine (r: Pick<Poe2StashReply, 'running' | 'phase' | 'progress'>): string {
  if (!r.running) return ''
  if (r.phase === 'reading' && r.progress) return `Reading items ${r.progress.done} of ${r.progress.total}…`
  if (r.progress) return `Listing your tabs (${r.progress.done} searches)…`
  return 'Starting…'
}

// While a sync is paused: "Carries on in 3:30".
export function resumeLine (r: Pick<Poe2StashReply, 'running' | 'resumeAt'>, now: number): string {
  if (!r.running || r.resumeAt == null) return ''
  const s = Math.max(0, Math.ceil((r.resumeAt - now) / 1000))
  return `Carries on in ${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`
}

// After a sync that couldn't read everything.
export function restLine (r: Pick<Poe2StashReply, 'items' | 'waiting' | 'unseen'>): string {
  const parts: string[] = []
  if (r.waiting > 0) parts.push(`${r.items.length.toLocaleString('en')} of ${(r.items.length + r.waiting).toLocaleString('en')} read, the rest on the next sync`)
  if (r.unseen > 0) parts.push(`${r.unseen.toLocaleString('en')} items not seen (too many alike to list)`)
  return parts.join(' · ')
}

// Your public-tab listings for the Listed view (pending.ts), as a read of
// them: every item with a price note, listed since the trade site indexed it.
// Null while a sync runs or before the first one ends. Sync runs at most
// hourly, so a listing's age is rough (pending.ts keeps its first time).
export function listedRead (r: Pick<Poe2StashReply, 'items' | 'readAt' | 'running'> | null): { at: number, listings: Sale[] } | null {
  if (!r || r.running || r.readAt == null) return null
  const listings = r.items.filter(i => i.ask != null).map((i) => {
    const s = asSale(i)
    return i.indexed > 0 ? s : { ...s, at: i.readAt || r.readAt! }
  })
  return { at: r.readAt, listings }
}
