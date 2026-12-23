// A strategy run's items outside the stash (WOKEPOET-515, part 2): what you
// listed at Faustus during the run and sales the stash hasn't seen yet.
//
// Guy's rule (2026-11-23): profit counts only what the stash sees, so a sale
// counts once its currency is collected into a read tab. "In Faustus" is a
// separate line, and the run's total is profit plus that line:
// - a listing made during the run: its asking price;
// - a sale during the run, not collected yet: its price.
// Nothing to tick (Guy: "too manual"): a read that sees the sale's currency
// come in collects it (collectedOf, a guess by amount; see there), and a sale of an item that was listed
// when the run started is from before: no profit of the run, so once its
// currency is collected it comes off profit.
// Pure: no Vue, no IO.
import { NINJA_CURRENCY, saleChaos, saleMods } from './sales'
import type { Rates, Sale } from './sales'
import { isRolledMap, mapBase } from './valuation'
import type { StashDiff } from './valuation'
import { kindlessKey } from '../shared/unique-mod-variant'

// A merchant tab listing, in the sales' shape (its tooltip, name and price
// work the same). `at` is when it was listed.
export type Listing = Sale

export interface FaustusRead {
  at: number
  listings: Listing[]
  // The search had more listings since the start than one read fetches.
  more?: boolean
}

// Your override on a sale: from before the run or not (left out: the run
// decides, from the listings read at Start).
export interface SaleMark {
  before?: boolean
  // Runs saved before collection was automatic: ticked by hand.
  collected?: boolean
}

// Currency that came into the stash at a read (net, whole units), by trade
// currency id. Each run keeps these (runs.ts addToTally): a sale's currency
// is collected when an arrival after the sale covers it.
export interface Arrival { at: number, c: string, n: number }

// An item a saved run was given with the hotkey it had then: in your inventory or headed for
// Faustus, worth its price until the stash, a listing or a sale shows it.
export interface HeldItem {
  id: string
  // Its stash key (valuation.ts itemKey): a read that sees it come in takes it.
  key: string
  // Its name as listings and sales give it (a unique's name, else its base).
  name: string
  icon: string
  count: number
  // Each, in chaos, when added (poe.ninja's, or your price).
  unitChaos: number
  at: number
  // The run's tally of its key when added: what comes in after is it.
  tallyAdded: number
  // A magic or rare map: its base (valuation.ts mapBase), held under that
  // name. Its listing or sale goes by the map's own rare name, so it's
  // matched by base instead.
  base?: string
  // Its map tier, so a held T16 map is not taken by a T14 listing of that base.
  mapTier?: number
}

// What a run needs of this (runs.ts Run has these fields).
export interface OutsideRun {
  startAt: number
  stoppedAt?: number
  tally?: Record<string, { added: number }>
  // Held outside the stash: added this run, and left over from the last (H1).
  held?: HeldItem[]
  carried?: HeldItem[]
  // The last run's sales not collected yet: their currency is no profit.
  carriedSales?: string[]
  faustus?: FaustusRead
  // Item ids listed at Faustus when the run started: their sales are from before.
  startListings?: string[]
  arrivals?: Arrival[]
  saleMarks?: Record<string, SaleMark>
  // Your edits on its rows (rowKey): left out (a long shot), or a count or
  // price of your own.
  edits?: Record<string, RowEdit>
}

export interface RowEdit { out?: boolean, count?: number, each?: number }
// A row's key in `edits`: a listing and its sale share the item id.
export const rowKey = {
  item: (id: string) => `item:${id}`,
  held: (id: string) => `held:${id}`,
  tally: (key: string) => `tally:${key}`
}
// Your edit applied to a row's count and value (value: in chaos, unsigned).
export function edited (e: RowEdit | undefined, count: number, chaos: number): { count: number, chaos: number } {
  if (!e || (e.count == null && e.each == null)) return { count, chaos }
  const n = e.count ?? count
  const each = e.each ?? (count > 0 ? chaos / count : chaos)
  return { count: n, chaos: Math.max(0, n) * Math.max(0, each) }
}
// Merges a patch into a row's edit (null: back to as read).
export function setEdit<R extends { edits?: Record<string, RowEdit> }> (run: R, key: string, patch: RowEdit | null): R {
  const edits = run.edits ?? {}
  const next: RowEdit = patch == null ? {} : { ...edits[key], ...patch }
  const kept = Object.fromEntries(Object.entries(next).filter(([, v]) => v != null && v !== false)) as RowEdit
  const rest = Object.fromEntries(Object.entries(edits).filter(([k]) => k !== key))
  return { ...run, edits: Object.keys(kept).length ? { ...rest, [key]: kept } : rest }
}

export interface OutsideRow {
  item: Sale
  chaos: number | null
  before: boolean
  // Its currency came into the stash.
  collected: boolean
  // You left it out of the run (a long shot), or changed its count or price.
  leftOut: boolean
  edited: boolean
}

// `left`: with your edit; `read`: as the stash, listings and sales say.
export interface HeldRow { item: HeldItem, left: number, read: number, chaos: number, carried: boolean, leftOut: boolean, edited: boolean }

export interface OutsideTotals {
  listed: OutsideRow[]
  sold: OutsideRow[]
  held: HeldRow[]
  // Held items not yet in the stash, listed or sold.
  heldChaos: number
  // Asking prices of listings made during the run.
  listedChaos: number
  // Sales of the run not collected yet.
  waitingChaos: number
  // Sales of items from before the run, collected: off profit.
  beforeChaos: number
  // listed + waiting + held: the "Outside the stash" line.
  faustusChaos: number
  // Left out (long shots): all of them, and the part the stash already
  // counted (collected sales), which comes off profit.
  leftOutChaos: number
  leftOutCollectedChaos: number
  // Listings or sales with no price in chaos (a currency poe.ninja lacks).
  unpriced: number
}

// Trade currency ids and the stash item each is.
const CURRENCY_ITEM: Record<string, string> = { chaos: 'Chaos Orb', divine: 'Divine Orb', ...NINJA_CURRENCY }
const CURRENCY_OF: Record<string, string> = Object.fromEntries(Object.entries(CURRENCY_ITEM).map(([id, name]) => [name, id]))

// One read's currency arrivals (net in, per currency).
export function arrivalsOf (diff: StashDiff): Arrival[] {
  const net: Record<string, number> = {}
  for (const l of diff.added) { const c = CURRENCY_OF[l.key]; if (c) net[c] = (net[c] ?? 0) + l.count }
  for (const l of diff.removed) { const c = CURRENCY_OF[l.key]; if (c) net[c] = (net[c] ?? 0) - l.count }
  return Object.entries(net).filter(([, n]) => n > 0).map(([c, n]) => ({ at: diff.at, c, n }))
}

function inRun (run: OutsideRun, at: number): boolean {
  return at > run.startAt && (run.stoppedAt == null || at <= run.stoppedAt)
}

export function isBefore (run: OutsideRun, s: Sale): boolean {
  return run.saleMarks?.[s.id]?.before ?? ((run.startListings?.includes(s.id) || run.carriedSales?.includes(s.id)) ?? false)
}

const nameOf = (s: Sale) => s.name || s.typeLine
// A listing or sale of a held item: a rolled map by its base, else by name.
const isHeld = (o: Sale, item: HeldItem) => item.base
  ? isRolledMap({ frame: o.frameType, mapTier: o.mapTier, baseType: o.baseType }) && mapBase({ ...o, mods: saleMods(o) }) === item.base &&
    (item.mapTier == null || o.mapTier == null || o.mapTier === item.mapTier)
  : nameOf(o) === item.name

// How many of a held item's key the run's reads saw come in. One held before a
// mod-priced unique's kinds had their own keys (valuation.ts modKind) is any kind.
function tallied (run: OutsideRun, key: string): number {
  if (kindlessKey(key) !== key) return run.tally?.[key]?.added ?? 0
  return Object.entries(run.tally ?? {}).reduce((n, [k, t]) => kindlessKey(k) === key ? n + t.added : n, 0)
}

// What's left of each held item: a stash read that saw its key come in after
// it was added, or a listing or sale of the same name after it, takes it.
// Carried items go first (they're older); each listing or sale takes one item.
export function heldLeft (run: OutsideRun, listings: readonly Sale[], sales: readonly Sale[]): { rows: Array<{ item: HeldItem, left: number, stashed: number, carried: boolean }>, used: Set<string> } {
  const used = new Set<string>()
  const stashUsed = new Map<string, number>()
  const others = [...listings, ...sales].sort((a, b) => a.at - b.at)
  const all = [...(run.carried ?? []).map(item => ({ item, carried: true })), ...(run.held ?? []).map(item => ({ item, carried: false }))]
  const stashedOf = new Map<HeldItem, number>()
  // Taken by holds that know their kind, by the key without it.
  const kindsTook = new Map<string, number>()
  // One held without its kind takes any kind's, so the others take theirs first.
  const anyKind = (i: HeldItem) => kindlessKey(i.key) === i.key
  for (const { item, carried } of [...all.filter(a => !anyKind(a.item)), ...all.filter(a => anyKind(a.item))]) {
    // What came in after it was added, less what earlier holds of the key took.
    const prior = stashUsed.get(item.key) ?? 0
    const from = carried ? prior : Math.max(item.tallyAdded, prior)
    const took = anyKind(item) ? kindsTook.get(item.key) ?? 0 : 0
    const stashed = Math.min(item.count, Math.max(0, tallied(run, item.key) - took - from))
    stashUsed.set(item.key, from + stashed)
    stashedOf.set(item, stashed)
    const family = kindlessKey(item.key)
    if (family != null && !anyKind(item)) kindsTook.set(family, (kindsTook.get(family) ?? 0) + stashed)
  }
  const rows = all.map(({ item, carried }) => {
    const stashed = stashedOf.get(item) ?? 0
    let left = item.count - stashed
    for (const o of others) {
      if (left <= 0) break
      if (used.has(o.id) || !isHeld(o, item) || (!carried && o.at <= item.at)) continue
      used.add(o.id)
      left -= Math.min(left, o.stack)
    }
    return { item, left, stashed, carried }
  })
  return { rows, used }
}

// Which sales' currency the stash has seen come in: each arrival covers
// whole sales before it in that currency, oldest first, while it has enough
// for the next one (a 5c drop never collects a 10c sale). A loot arrival that
// covers a sale moves it from In Faustus to profit early; the real collection
// later counts as new, so the run comes right again once you collect (and
// stays low only if you never collect during the run).
export function collectedOf (run: OutsideRun, sales: readonly Sale[]): Set<string> {
  const got = new Set<string>()
  // Marked collected by hand (runs saved before collection was automatic).
  for (const [id, m] of Object.entries(run.saleMarks ?? {})) if (m.collected) got.add(id)
  const byTime = [...sales].sort((a, b) => a.at - b.at)
  for (const a of [...(run.arrivals ?? [])].sort((x, y) => x.at - y.at)) {
    let left = a.n
    for (const s of byTime) {
      if (s.at >= a.at) break
      if (s.price.currency !== a.c || got.has(s.id)) continue
      if (s.price.amount > left) break
      got.add(s.id)
      left -= s.price.amount
    }
  }
  return got
}

export function outsideTotals (run: OutsideRun, sales: readonly Sale[], rates: Rates): OutsideTotals {
  const carriedSales = new Set(run.carriedSales ?? [])
  const sold = sales.filter(s => inRun(run, s.at) || (carriedSales.has(s.id) && s.at <= run.startAt)).sort((a, b) => b.at - a.at)
  const soldIds = new Set(sold.map(s => s.id))
  // A listing that sold since the read is a sale now: it counts there. One
  // listed at the start was repriced (its listed time moved): not the run's.
  const atStart = new Set(run.startListings ?? [])
  const runListings = (run.faustus?.listings ?? []).filter(l => inRun(run, l.at) && !soldIds.has(l.id) && !atStart.has(l.id))
  // Held items: a listing or sale of a carried one is from before.
  // Sales of items listed before the run take no held item.
  const runSold = sold.filter(s => inRun(run, s.at) && !isBefore(run, s))
  const held = heldLeft(run, runListings, runSold)
  const carriedUsed = heldLeft({ ...run, held: [] }, runListings, runSold).used
  const listed = runListings.filter(l => !carriedUsed.has(l.id)).sort((a, b) => b.at - a.at)
  const got = collectedOf(run, sold)
  let listedChaos = 0
  let waitingChaos = 0
  let beforeChaos = 0
  let heldChaos = 0
  let unpriced = 0
  const edits = run.edits ?? {}
  let leftOutChaos = 0
  let leftOutCollectedChaos = 0
  const row = (item: Sale, isSale: boolean): OutsideRow => {
    // Listings are asks at today's rates; sales at their own day's.
    const read = saleChaos(isSale ? item : { price: item.price }, rates)
    const collected = isSale && got.has(item.id)
    const before = isSale && (run.saleMarks?.[item.id]?.before ?? (isBefore(run, item) || carriedUsed.has(item.id)))
    // A collected sale is what the stash got: only leaving it out applies.
    const e = before ? undefined : edits[rowKey.item(item.id)]
    const priced = collected || (read == null && e?.each == null) ? null : edited(e, item.stack, read ?? 0)
    const chaos = priced ? priced.chaos : read
    if (chaos == null) unpriced++
    return { item, chaos, before, collected, leftOut: e?.out === true, edited: priced != null && (e?.count != null || e?.each != null) }
  }
  const listedRows = listed.map(l => row(l, false))
  for (const r of listedRows) {
    if (r.leftOut) leftOutChaos += r.chaos ?? 0
    else listedChaos += r.chaos ?? 0
  }
  const soldRows = sold.map(s => row(s, true))
  for (const r of soldRows) {
    const c = r.chaos ?? 0
    if (r.before) { if (r.collected) beforeChaos += c } else if (r.leftOut) {
      leftOutChaos += c
      // Collected: the stash counted its currency; it comes off profit.
      if (r.collected) leftOutCollectedChaos += c
    } else if (!r.collected) waitingChaos += c
  }
  const heldRows: HeldRow[] = []
  for (const h of held.rows) {
    const e = h.carried ? undefined : edits[rowKey.held(h.item.id)]
    const isOut = e?.out === true
    // Nothing left outside (stashed, listed, sold): your edit no longer applies.
    const v = h.left > 0 ? edited(e, h.left, h.left * h.item.unitChaos) : { count: 0, chaos: 0 }
    // A carried item that came into the stash: the stash counted it, the run shouldn't.
    if (h.carried) beforeChaos += h.stashed * h.item.unitChaos
    else if (isOut) leftOutChaos += v.chaos
    else heldChaos += v.chaos
    if (h.left > 0) heldRows.push({ item: h.item, left: v.count, read: h.left, chaos: v.chaos, carried: h.carried, leftOut: isOut, edited: e?.count != null || e?.each != null })
  }
  return { listed: listedRows, sold: soldRows, held: heldRows, heldChaos, listedChaos, waitingChaos, beforeChaos, faustusChaos: listedChaos + waitingChaos + heldChaos, leftOutChaos, leftOutCollectedChaos, unpriced }
}

// Collected sales of pre-run listings, by the stash row their currency came
// in as ("Divine Orb"): the In column shows that part as not counted.
export function preRunByKey (o: Pick<OutsideTotals, 'sold'>): Map<string, { n: number, chaos: number }> {
  const out = new Map<string, { n: number, chaos: number }>()
  for (const r of o.sold) {
    if (!r.before || !r.collected || r.chaos == null) continue
    const key = CURRENCY_ITEM[r.item.price.currency]
    if (!key) continue
    const was = out.get(key) ?? { n: 0, chaos: 0 }
    out.set(key, { n: was.n + r.item.price.amount, chaos: was.chaos + (r.chaos ?? 0) })
  }
  return out
}

// The sums a run's totals need (runs.ts Outside).
export function outsideSums (o: OutsideTotals) {
  return { beforeChaos: o.beforeChaos, faustusChaos: o.faustusChaos, leftOutCollectedChaos: o.leftOutCollectedChaos, leftOutChaos: o.leftOutChaos }
}

// Item ids listed at a run's start: those in Start's read listed by then,
// and (a read holds at most 100) any the Listed doc saw first by then
// (pending.ts firstSeen), so an older listing's sale isn't the run's.
export function startListingIds (listings: readonly Listing[], firstSeen: Readonly<Record<string, number>> | undefined, at: number): string[] {
  const ids = new Set(listings.filter(l => l.at <= at).map(l => l.id))
  for (const [id, seen] of Object.entries(firstSeen ?? {})) if (seen <= at) ids.add(id)
  return [...ids]
}

// What a stopped run leaves to the next (H1): held items not yet in the
// stash, listed or sold, and sales not yet collected.
// Only the run's own: what it carried in itself isn't passed on again.
export function leftOver (run: OutsideRun, sales: readonly Sale[], rates: Rates): Pick<OutsideRun, 'carried' | 'carriedSales'> {
  const o = outsideTotals(run, sales, rates)
  const carried = o.held.filter(h => !h.carried && h.item.unitChaos > 0).map(h => ({ ...h.item, count: h.read, tallyAdded: 0 }))
  const carriedSales = o.sold.filter(r => !r.collected && !r.before && inRun(run, r.item.at)).map(r => r.item.id)
  return { ...(carried.length ? { carried } : {}), ...(carriedSales.length ? { carriedSales } : {}) }
}

// Your override: the sale's item was from before the run, or not.
export function setBefore<R extends OutsideRun> (run: R, id: string, before: boolean): R {
  return { ...run, saleMarks: { ...run.saleMarks, [id]: { ...run.saleMarks?.[id], before } } }
}

// A trade fetch result (pathofexile-trade.ts PricingResult) as a listing.
// null: not a merchant listing, or no price.
export interface FetchedListing {
  id: string
  indexedAt?: string
  hasFee: boolean
  priceAmount: number
  priceCurrency: string
  stackSize?: number
  stash?: { name: string, x?: number, y?: number }
  listedItem?: { id?: string, name?: string, typeLine?: string, baseType?: string, frameType?: number, icon?: string, ilvl?: number, corrupted?: boolean, stackSize?: number, properties?: unknown, sockets?: unknown }
}

// A number property of a trade item ("Level", "Quality", "Map Tier"), as the
// trade history's parseSale reads it (main trade-history.ts).
function itemProperty (props: unknown, name: string): number | undefined {
  if (!Array.isArray(props)) return undefined
  const p = props.find((x: { name?: unknown } | null) => x?.name === name) as { values?: unknown } | undefined
  const values = Array.isArray(p?.values) ? p.values as unknown[][] : []
  const m = /(\d+)/.exec(String(values[0]?.[0] ?? ''))
  return m ? Number(m[1]) : undefined
}

function biggestLinks (sockets: unknown): number {
  if (!Array.isArray(sockets)) return 0
  const groups = new Map<number, number>()
  for (const s of sockets as Array<{ group?: unknown } | null>) {
    if (typeof s?.group === 'number') groups.set(s.group, (groups.get(s.group) ?? 0) + 1)
  }
  return Math.max(0, ...groups.values())
}

export function toListing (r: FetchedListing): Listing | null {
  if (!r.hasFee || !(r.priceAmount > 0) || r.priceCurrency === 'no price' || !r.indexedAt) return null
  const at = Date.parse(r.indexedAt)
  if (!Number.isFinite(at)) return null
  const it = r.listedItem ?? {}
  const frameType = it.frameType ?? 0
  const stack = r.stackSize ?? it.stackSize ?? 1
  const gear = frameType <= 3 && stack <= 1
  // A gem's level and quality, a map's tier and 5 or 6 links, as a sale has
  // them: the price, the vs poe.ninja check and held maps' tier go by them.
  const level = frameType === 4 ? itemProperty(it.properties, 'Level') : undefined
  const quality = itemProperty(it.properties, 'Quality')
  const mapTier = itemProperty(it.properties, 'Map Tier')
  const links = biggestLinks(it.sockets)
  return {
    // The item's id, as a sale has it (the trade history's item_id); the
    // fetch's own id is the listing's.
    id: it.id ?? r.id,
    at,
    name: it.name ?? '',
    typeLine: it.typeLine ?? '',
    baseType: it.baseType ?? it.typeLine ?? '',
    frameType,
    icon: it.icon ?? '',
    stack,
    ...(it.ilvl != null ? { ilvl: it.ilvl } : {}),
    ...(it.corrupted ? { corrupted: true } : {}),
    ...(level ? { gemLevel: level } : {}),
    ...(quality ? { quality } : {}),
    ...(mapTier ? { mapTier } : {}),
    ...(links >= 5 ? { links } : {}),
    price: { amount: r.priceAmount, currency: r.priceCurrency },
    ...(r.stash ? { tab: { name: r.stash.name, ...(r.stash.x != null ? { x: r.stash.x } : {}), ...(r.stash.y != null ? { y: r.stash.y } : {}) } } : {}),
    // Gear's mods for its tooltip, as a sale keeps them.
    ...(gear && r.listedItem ? { tip: r.listedItem as Record<string, unknown> } : {})
  }
}

// The trade search for your own merchant listings, newest first.
export function listingsQuery (account: string) {
  return {
    query: {
      status: { option: 'securable' as const },
      stats: [{ type: 'and' as const, filters: [] }],
      filters: { trade_filters: { filters: { account: { input: account } } } }
    },
    sort: { indexed: 'desc' }
  }
}
