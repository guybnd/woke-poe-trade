// poe.ninja's PoE 2 prices (WOKEPOET-732). PoE 2 has no dense overview like
// PoE 1's: each category is its own reply, priced in Divine Orbs. Exchange
// categories (currency, runes, uncut gems...) name their rows in `items`;
// item categories (uniques, Precursor Tablets) name them on the row. They're
// turned into the text PoE 1's reader already searches, priced in Chaos Orbs
// (PoE 2's chaos is a real orb), so every price lookup works unchanged.
// poe.ninja's PoE 2 rows have no 7-day line we can use, so the line comes from
// our own daily record (price-days.ts).
import { emptyDays, graphOf, recordDay, rowKey, type PriceDays } from './price-days'

// The exchange categories poe.ninja has for PoE 2 (2026-11-29). Gems are here
// too: poe.ninja prices PoE 2's uncut gems by level ("Uncut Skill Gem (Level
// 20)", the name the game gives them) and lineage supports by name. Cut skill
// gems have no poe.ninja price.
export const POE2_EXCHANGE_TYPES = [
  'Currency', 'Fragments', 'Runes', 'Essences', 'SoulCores', 'Abyss', 'UncutGems',
  'Delirium', 'Breach', 'Ritual', 'Expedition', 'LineageSupportGems', 'Idols', 'Verisium'
]

// poe.ninja's PoE 2 unique categories (2026-12-01), each with the type name the
// rows are filed under: PoE 1's where one exists (so the UNIQUE namespace and
// the Market's slugs match), else poe.ninja's in the singular. Its Precursor
// Tablets category is left out: rows by rarity no lookup asks for, mostly
// single listings.
export const POE2_ITEM_TYPES: Record<string, string> = {
  UniqueWeapons: 'UniqueWeapon',
  UniqueArmours: 'UniqueArmour',
  UniqueAccessories: 'UniqueAccessory',
  UniqueFlasks: 'UniqueFlask',
  UniqueJewels: 'UniqueJewel',
  UniqueCharms: 'UniqueCharm',
  UniqueTablets: 'UniqueTablet',
  UniqueSanctumRelics: 'UniqueSanctumRelic'
}

interface ExchangeReply {
  core?: { rates?: Record<string, number>, primary?: string }
  items?: Array<{ id?: string, name?: string }>
  lines?: Array<{ id?: string, primaryValue?: number, volumePrimaryValue?: number }>
}

interface ItemReply {
  core?: { rates?: Record<string, number>, primary?: string }
  lines?: Array<{ name?: string, baseType?: string, variant?: string, primaryValue?: number, listingCount?: number }>
}

// vol: what poe.ninja saw traded, in divines (volumePrimaryValue), exchange rows
// only: under a little the price is thin straight away (Guy's pick P3 A).
// list: how many are listed, unique rows only (the Market map's uniques map).
export interface Row { name: string, variant?: string, chaos: number, vol?: number, list?: number }
interface Category { type: string, rows: Row[] }

const toChaos = (divines: number, chaosPerDivine: number) => Number((divines * chaosPerDivine).toPrecision(6))

function chaosRate (reply: { core?: { rates?: Record<string, number>, primary?: string } }): number | null {
  const rate = reply.core?.rates?.chaos
  return rate && rate > 0 && reply.core?.primary === 'divine' ? rate : null
}

// One exchange category's rows. Rows without a name or a price are left out.
export function exchangeRows (type: string, reply: ExchangeReply): Row[] | null {
  const chaosPerDivine = chaosRate(reply)
  if (!chaosPerDivine) return null
  const names = new Map((reply.items ?? []).map(i => [i.id, i.name]))
  const rows: Row[] = []
  for (const line of reply.lines ?? []) {
    const name = names.get(line.id)
    if (!name || typeof line.primaryValue !== 'number' || !(line.primaryValue > 0)) continue
    const vol = line.volumePrimaryValue
    rows.push(typeof vol === 'number' && vol >= 0 ? { name, chaos: toChaos(line.primaryValue, chaosPerDivine), vol: Number(vol.toPrecision(4)) } : { name, chaos: toChaos(line.primaryValue, chaosPerDivine) })
  }
  // The Divine Orb is the unit; give it a row when the reply has none.
  if (type === 'Currency' && !rows.some(r => r.name === 'Divine Orb')) {
    rows.push({ name: 'Divine Orb', chaos: chaosPerDivine })
  }
  // So is the Exalted Orb (PoE 2's everyday price unit, the Market's): from
  // the reply's own rate when its row is missing.
  const exaltsPerDivine = reply.core?.rates?.exalted
  if (type === 'Currency' && exaltsPerDivine && exaltsPerDivine > 0 && !rows.some(r => r.name === 'Exalted Orb')) {
    rows.push({ name: 'Exalted Orb', chaos: toChaos(1 / exaltsPerDivine, chaosPerDivine) })
  }
  return rows.length ? rows : null
}

// One unique category's rows, with PoE 1's variants so price check and Net
// worth find them the same way (price-check/trends/getDetailsId.ts
// forUniqueItem): by its base, a flask by name alone, a Sanctum relic as
// "Relic". Left out: a row poe.ninja splits further by its own variant (none
// yet; it would read as the plain unique), and one priced from one or two
// listings (5,601 divines for a Redbeak, 2026-12-01).
const MIN_LISTINGS = 3

export function itemRows (type: string, reply: ItemReply): Row[] | null {
  const chaosPerDivine = chaosRate(reply)
  if (!chaosPerDivine) return null
  const rows: Row[] = []
  const seen = new Set<string>()
  for (const line of reply.lines ?? []) {
    const name = line.name
    if (!name || line.variant || typeof line.primaryValue !== 'number' || !(line.primaryValue > 0)) continue
    if (typeof line.listingCount === 'number' && line.listingCount < MIN_LISTINGS) continue
    const variant = type === 'UniqueFlask' ? undefined
      : type === 'UniqueSanctumRelic' ? 'Relic'
        : line.baseType || undefined
    // The first of two rows that read the same is kept (lookups find it first).
    const key = `${name}\n${variant ?? ''}`
    if (seen.has(key)) continue
    seen.add(key)
    const list = typeof line.listingCount === 'number' && line.listingCount >= 0 ? { list: line.listingCount } : {}
    rows.push(variant ? { name, variant, chaos: toChaos(line.primaryValue, chaosPerDivine), ...list } : { name, chaos: toChaos(line.primaryValue, chaosPerDivine), ...list })
  }
  return rows.length ? rows : null
}

// A category as PoE 1's dense block: {"type":"Runes","lines":[{"name":..,"chaos":..,"graph":[..]}]}.
// Key order matters: lookups search for `{"name":..,"variant":..,"chaos":`.
export function denseBlock (type: string, rows: Row[], graph: (row: Row) => Array<number | null> = () => []): string {
  // vol and list go last: lookups read a row from its name to its first "}".
  const lines = rows.map(r => JSON.stringify({
    ...(r.variant ? { name: r.name, variant: r.variant } : { name: r.name }),
    chaos: r.chaos,
    graph: graph(r),
    ...(r.vol != null ? { vol: r.vol } : {}),
    ...(r.list != null ? { list: r.list } : {})
  }))
  return `{"type":"${type}","lines":[${lines.join(',')}]}`
}

// One exchange category's reply as a dense block (no line).
export function exchangeBlock (type: string, reply: ExchangeReply): string | null {
  const rows = exchangeRows(type, reply)
  return rows ? denseBlock(type, rows) : null
}

export function exchangeUrl (league: string, type: string): string {
  return `poe.ninja/poe2/api/economy/exchange/current/overview?league=${encodeURIComponent(league)}&type=${type}`
}

export function itemUrl (league: string, ninjaType: string): string {
  return `poe.ninja/poe2/api/economy/stash/current/item/overview?league=${encodeURIComponent(league)}&type=${ninjaType}`
}

// Where the daily record is kept between loads. Tests pass their own.
export interface DaysStore {
  load: (league: string) => PriceDays | null
  save: (league: string, days: PriceDays) => void
}

// Its own key, apart from PoE 1's: both games have a "Standard" league.
const STORE_KEY = 'woke.poe2.priceDays.'
// A league's record not added to for this long is removed (an old league's).
const STALE_RECORD_MS = 30 * 24 * 60 * 60 * 1000
let pruned = false

// Once a session: old leagues' records go, so they don't fill localStorage.
function pruneOldRecords (now: number) {
  if (pruned) return
  pruned = true
  for (let i = localStorage.length - 1; i >= 0; i--) {
    const key = localStorage.key(i)
    if (!key?.startsWith(STORE_KEY)) continue
    let last: string | undefined
    try { last = (JSON.parse(localStorage.getItem(key) ?? '') as PriceDays).days?.slice(-1)[0] } catch {}
    if (!last || Date.parse(last) < now - STALE_RECORD_MS) localStorage.removeItem(key)
  }
}

export const localDaysStore: DaysStore = {
  load (league) {
    try {
      const raw = localStorage.getItem(STORE_KEY + league)
      return raw ? JSON.parse(raw) as PriceDays : null
    } catch { return null }
  },
  save (league, days) {
    try {
      pruneOldRecords(Date.now())
      localStorage.setItem(STORE_KEY + league, JSON.stringify(days))
    } catch {}
  }
}

// The last good rows of each category, by league, for a category that fails.
const lastGood = new Map<string, Row[]>()

interface Source { type: string, url: string, read: (reply: unknown) => Row[] | null }

function sources (league: string): Source[] {
  return [
    ...POE2_EXCHANGE_TYPES.map(type => ({ type, url: exchangeUrl(league, type), read: (r: unknown) => exchangeRows(type, r as ExchangeReply) })),
    ...Object.entries(POE2_ITEM_TYPES).map(([ninjaType, type]) => ({ type, url: itemUrl(league, ninjaType), read: (r: unknown) => itemRows(type, r as ItemReply) }))
  ]
}

// Every category, side by side, as one blob, each row with its line from our
// own daily record. A category that fails keeps its last good prices for that
// league (not recorded as today's); none at all throws, so the last good
// prices stay.
export async function loadPoe2Overviews (
  league: string,
  get: (url: string) => Promise<Response>,
  store: DaysStore = localDaysStore,
  now = Date.now()
): Promise<string> {
  const loaded = await Promise.all(sources(league).map(async ({ type, url, read }): Promise<(Category & { fresh: boolean }) | null> => {
    const key = `${league}|${type}`
    try {
      const res = await get(url)
      const rows = res.ok ? read(await res.json()) : null
      if (rows) {
        lastGood.set(key, rows)
        return { type, rows, fresh: true }
      }
    } catch {}
    const old = lastGood.get(key)
    return old ? { type, rows: old, fresh: false } : null
  }))
  const kept = loaded.filter((c): c is Category & { fresh: boolean } => c != null)
  if (!kept.length) throw new Error('No PoE 2 prices in the reply')

  const today = new Map<string, number>()
  for (const c of kept) {
    if (!c.fresh) continue
    for (const r of c.rows) if (!today.has(rowKey(c.type, r))) today.set(rowKey(c.type, r), r.chaos)
  }
  const days = recordDay(store.load(league) ?? emptyDays(), now, today)
  store.save(league, days)
  return `{"overviews":[${kept.map(c => denseBlock(c.type, c.rows, r => graphOf(days, rowKey(c.type, r), r.chaos, now))).join(',')}]}`
}
