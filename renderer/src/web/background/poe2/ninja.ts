// poe.ninja's PoE 2 prices (WOKEPOET-732). PoE 2 has no dense overview like
// PoE 1's: each category is its own reply, priced in Divine Orbs. Exchange
// categories (currency, runes, uncut gems...) name their rows in `items`;
// item categories (uniques, Precursor Tablets) name them on the row. They're
// turned into the text PoE 1's reader already searches, priced in Chaos Orbs
// (PoE 2's chaos is a real orb), so every price lookup works unchanged.
// poe.ninja's PoE 2 rows have no 7-day line we can use, so the line comes from
// our own daily record (price-days.ts).
import { emptyDays, graphOf, recordDay, rowKey, type PriceDays } from './price-days'
import { NINJA_OLD_NAME } from '../ninja-id'
import { day1Rows, loadDay1Table2 } from './day1'
import type { Day1Table2, Est } from './day1'
import { learnArt } from '@/web/woke/ui/poe2/listed-art'
import { chaosPerOrb, chaosPerPrimary, divinesPerOrb, type NinjaCore } from '../ninja-units'
import { BUNDLED_EXCHANGE_GROUPS, loadExchangeGroups, type ExchangeGroup } from './exchange-groups'

// The exchange categories poe.ninja has for PoE 2 (2026-11-29). Gems are here
// too: poe.ninja prices PoE 2's uncut gems by level ("Uncut Skill Gem (Level
// 20)", the name the game gives them) and lineage supports by name. Cut skill
// gems have no poe.ninja price. Kept first and in this order: a name priced in
// two categories is found in the first.
const POE2_BASE_EXCHANGE_TYPES = [
  'Currency', 'Fragments', 'Runes', 'Essences', 'SoulCores', 'Abyss', 'UncutGems',
  'Delirium', 'Breach', 'Ritual', 'Expedition', 'LineageSupportGems', 'Idols', 'Verisium'
]

// Then every bulk exchange group of the trade site (data/poe2/exchange-groups.json,
// written by scripts/poe2-trade-sync.mjs): its ids are poe.ninja's type names
// (Forgemarks, Abyss, UncutGems...), so a category a new league adds is
// downloaded, and shown in the Market, without a code change. A group poe.ninja
// has nothing under (Vaal, Waystones so far) costs one empty reply.
export function poe2ExchangeTypes (groups: ReadonlyArray<{ id: string }>, base: readonly string[] = POE2_BASE_EXCHANGE_TYPES): string[] {
  const out = [...base]
  for (const g of groups) if (/^\w+$/.test(g.id) && !out.includes(g.id)) out.push(g.id)
  return out
}

// Every type the app downloads. A newer groups file from the live data adds to
// this same list (addPoe2ExchangeGroups), so every reader sees the new ones.
export const POE2_EXCHANGE_TYPES: string[] = poe2ExchangeTypes(BUNDLED_EXCHANGE_GROUPS)

export function addPoe2ExchangeGroups (groups: ReadonlyArray<{ id: string }>): void {
  for (const type of poe2ExchangeTypes(groups, POE2_EXCHANGE_TYPES)) if (!POE2_EXCHANGE_TYPES.includes(type)) POE2_EXCHANGE_TYPES.push(type)
}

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
  core?: { rates?: Record<string, number>, primary?: string, items?: Array<{ name?: string, image?: string }> }
  items?: Array<{ id?: string, name?: string, image?: string }>
  lines?: Array<{ id?: string, primaryValue?: number, volumePrimaryValue?: number }>
}

interface ItemReply {
  core?: { rates?: Record<string, number>, primary?: string }
  lines?: Array<{ name?: string, baseType?: string, variant?: string, primaryValue?: number, listingCount?: number, icon?: string }>
}

// Pictures for items the data has none for yet (ui/poe2/listed-art.ts): an exchange
// item's image (a base, currency or gem of that name), a unique row's icon.
export function learnNinjaArt (kind: 'exchange' | 'item', reply: unknown): void {
  if (kind === 'exchange') {
    const r = reply as ExchangeReply
    for (const i of [...r?.core?.items ?? [], ...r?.items ?? []]) {
      learnArt('ITEM', i?.name, i?.image)
      learnArt('GEM', i?.name, i?.image)
    }
  } else {
    for (const l of (reply as ItemReply)?.lines ?? []) learnArt('UNIQUE', l?.name, l?.icon)
  }
}

// vol: what poe.ninja saw traded, in divines (volumePrimaryValue), exchange rows
// only: under a little the price is thin straight away (Guy's pick P3 A).
// list: how many are listed, unique rows only (the Market map's uniques map).
// est: a stand-in for a price poe.ninja doesn't have yet (day1.ts).
export interface Row { name: string, variant?: string, chaos: number, vol?: number, list?: number, est?: Est }
interface Category { type: string, rows: Row[] }

// A value in the reply's unit (its `primary`, divines so far) as chaos.
const toChaos = (value: number, chaosPerUnit: number) => Number((value * chaosPerUnit).toPrecision(6))

// Names poe.ninja still lists after a patch renamed the item (ninja-id.ts):
// its row is priced under the game's new name. Once poe.ninja lists the new
// name, that row wins and the entry does nothing.
export const NINJA_RENAMED: Readonly<Record<string, string>> = Object.fromEntries(Object.entries(NINJA_OLD_NAME).map(([now, was]) => [was, now]))

// One exchange category's rows. Rows without a name or a price are left out.
export function exchangeRows (type: string, reply: ExchangeReply): Row[] | null {
  // Chaos per one of the reply's unit, whichever orb poe.ninja priced it in.
  const perUnit = chaosPerPrimary(reply.core)
  if (!perUnit) return null
  // vol is kept in divines (thin-market checks); dropped if the reply can't say.
  const divPerUnit = divinesPerOrb(reply.core, reply.core!.primary!)
  const names = new Map((reply.items ?? []).map(i => [i.id, i.name]))
  const rows: Row[] = []
  for (const line of reply.lines ?? []) {
    const listed = names.get(line.id)
    const name = listed && (NINJA_RENAMED[listed] ?? listed)
    if (!name || typeof line.primaryValue !== 'number' || !(line.primaryValue > 0)) continue
    // poe.ninja lists the new name too: keep that row, not the old one.
    if (name !== listed && [...names.values()].includes(name)) continue
    const vol = line.volumePrimaryValue
    rows.push(typeof vol === 'number' && vol >= 0 && divPerUnit ? { name, chaos: toChaos(line.primaryValue, perUnit), vol: Number((vol * divPerUnit).toPrecision(4)) } : { name, chaos: toChaos(line.primaryValue, perUnit) })
  }
  // The Divine Orb and the Exalted Orb (PoE 2's everyday price unit, the
  // Market's) get a row from the reply's own rates when it has none.
  for (const [orb, name] of [['divine', 'Divine Orb'], ['exalted', 'Exalted Orb']]) {
    const chaos = chaosPerOrb(reply.core, orb)
    if (type === 'Currency' && chaos && !rows.some(r => r.name === name)) rows.push({ name, chaos: Number(chaos.toPrecision(6)) })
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
const RUNIC_BASE = /^(Runemastered|Runeforged) /

export function itemRows (type: string, reply: ItemReply): Row[] | null {
  const perUnit = chaosPerPrimary(reply.core)
  if (!perUnit) return null
  const rows: Row[] = []
  // A unique on a Runemastered or Runeforged base (1.0) goes after the rest:
  // a lookup by name alone takes the first row, and that is the unique's
  // own price, never the rare runic copy's (Guy, 13 Dec: Constricting
  // Command's hover showed a Runemastered Viper Cap's 5.3 ex).
  const runic: Row[] = []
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
    const row: Row = variant ? { name, variant, chaos: toChaos(line.primaryValue, perUnit), ...list } : { name, chaos: toChaos(line.primaryValue, perUnit), ...list }
    if (variant && RUNIC_BASE.test(variant)) runic.push(row)
    else rows.push(row)
  }
  rows.push(...runic)
  return rows.length ? rows : null
}

// A category as PoE 1's dense block: {"type":"Runes","lines":[{"name":..,"chaos":..,"graph":[..]}]}.
// Key order matters: lookups search for `{"name":..,"variant":..,"chaos":`.
// A block of stand-ins is marked `"est":1` after its type: Prices.ts keeps it
// for lookups only (searched after poe.ninja's, kept out of the Market).
export function denseBlock (type: string, rows: Row[], graph: (row: Row) => Array<number | null> = () => [], est = false): string {
  // vol, list and est go last: lookups read a row from its name to its first "}".
  const lines = rows.map(r => JSON.stringify({
    ...(r.variant ? { name: r.name, variant: r.variant } : { name: r.name }),
    chaos: r.chaos,
    graph: graph(r),
    ...(r.vol != null ? { vol: r.vol } : {}),
    ...(r.list != null ? { list: r.list } : {}),
    ...(r.est ? { est: r.est } : {})
  }))
  return `{"type":"${type}",${est ? '"est":1,' : ''}"lines":[${lines.join(',')}]}`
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

interface Source { type: string, kind: 'exchange' | 'item', url: string, read: (reply: unknown) => Row[] | null }

function sources (league: string): Source[] {
  return [
    ...POE2_EXCHANGE_TYPES.map(type => ({ type, kind: 'exchange' as const, url: exchangeUrl(league, type), read: (r: unknown) => exchangeRows(type, r as ExchangeReply) })),
    ...Object.entries(POE2_ITEM_TYPES).map(([ninjaType, type]) => ({ type, kind: 'item' as const, url: itemUrl(league, ninjaType), read: (r: unknown) => itemRows(type, r as ItemReply) }))
  ]
}

// Starts a blob with stand-ins only (nothing from poe.ninja this time).
export const POE2_NOT_LIVE = '"live":false,'

// Every category, side by side, as one blob, each row with its line from our
// own daily record. A category that fails keeps its last good prices for that
// league (not recorded as today's); none at all throws, so the last good
// prices stay.
export async function loadPoe2Overviews (
  league: string,
  get: (url: string) => Promise<Response>,
  store: DaysStore = localDaysStore,
  now = Date.now(),
  day1: (league: string, now: number) => Promise<Day1Table2 | null> = loadDay1Table2,
  groups: () => Promise<ExchangeGroup[] | null> = loadExchangeGroups
): Promise<string> {
  // A newer groups file (live data) brings a category this build doesn't know.
  const newer = await groups().catch(() => null)
  if (newer) addPoe2ExchangeGroups(newer)
  // Every reply's own rates, exchange ones first: the divine rate when the
  // Currency category itself didn't answer.
  const cores: Array<{ exchange: boolean, core: NinjaCore }> = []
  const loaded = await Promise.all(sources(league).map(async ({ type, kind, url, read }): Promise<(Category & { fresh: boolean }) | null> => {
    const key = `${league}|${type}`
    try {
      const res = await get(url)
      const reply: unknown = res.ok ? await res.json() : null
      const core = (reply as { core?: NinjaCore } | null)?.core
      if (core) cores.push({ exchange: kind === 'exchange', core })
      const rows = reply ? read(reply) : null
      if (reply) { try { learnNinjaArt(kind, reply) } catch {} }
      if (rows) {
        lastGood.set(key, rows)
        return { type, rows, fresh: true }
      }
    } catch {}
    const old = lastGood.get(key)
    return old ? { type, rows: old, fresh: false } : null
  }))
  const kept = loaded.filter((c): c is Category & { fresh: boolean } => c != null)
  // Recorded as today's only beside other fresh rows (else Prices.ts retries soon).
  const orbs = orbsFromRates(kept, cores)
  if (orbs) kept.push({ ...orbs, fresh: kept.some(c => c.fresh) })
  // A new league's first week: the last league's day-one prices stand in
  // for what poe.ninja doesn't price yet, even when it prices nothing.
  const table = await day1(league, now).catch(() => null)
  if (!kept.length && !table) throw new Error('No PoE 2 prices in the reply')

  const today = new Map<string, number>()
  for (const c of kept) {
    if (!c.fresh) continue
    for (const r of c.rows) if (!today.has(rowKey(c.type, r))) today.set(rowKey(c.type, r), r.chaos)
  }
  const days = recordDay(store.load(league) ?? emptyDays(), now, today)
  store.save(league, days)
  const blocks = kept.map(c => denseBlock(c.type, c.rows, r => graphOf(days, rowKey(c.type, r), r.chaos, now)))
  if (table) blocks.push(...estBlocks(table, kept))
  // Stand-ins alone aren't a price download: Prices.ts keeps retrying poe.ninja
  // soon, and doesn't call them fresh.
  const live = kept.some(c => c.fresh)
  return `{${live ? '' : POE2_NOT_LIVE}"overviews":[${blocks.join(',')}]}`
}

// The Divine and Exalted Orb from any category's rates, when no Currency rows
// came (its reply failed or timed out while others answered): every reply
// carries the rates, and without a Divine Orb row there's no divine rate, so
// every listing in divines was left out of the price check.
export function orbsFromRates (kept: Category[], cores: Array<{ exchange: boolean, core: NinjaCore }>): Category | null {
  if (kept.some(c => c.type === 'Currency' && c.rows.some(r => r.name === 'Divine Orb'))) return null
  const ordered = [...cores.filter(c => c.exchange), ...cores.filter(c => !c.exchange)]
  for (const { core } of ordered) {
    const divine = chaosPerOrb(core, 'divine')
    if (!divine) continue
    const exalted = chaosPerOrb(core, 'exalted')
    const rows: Row[] = [{ name: 'Divine Orb', chaos: Number(divine.toPrecision(6)) }]
    if (exalted) rows.push({ name: 'Exalted Orb', chaos: Number(exalted.toPrecision(6)) })
    return { type: 'Currency', rows }
  }
  return null
}

// The day-one stand-ins as blocks of their own, priced at poe.ninja's divine
// when it has one, else at the last league's first days' divine.
// No line: a stand-in has no week of prices, and an empty one reads as thin.
// A unique poe.ninja prices on any base gets no stand-in on any base: 1.0
// moved uniques to new bases and runic copies, and a lookup by name takes the
// cheapest base, so last league's guess for one base undercut the live price
// of another (15 Dec: 134 uniques, Alpha's Howl's Armoured Cap beside its
// Plumed Cap). A unique with only thin rows (under MIN_LISTINGS) keeps its
// stand-in: in a league's first hours that's most of them. So does one
// priced only on a Runemastered or Runeforged copy: the copy's price isn't
// the plain unique's, so its plain base keeps last league's guess.
function estBlocks (table: Day1Table2, live: Category[]): string[] {
  const listed = new Set<string>()
  const priced = new Set<string>()
  let divine: number | undefined
  for (const c of live) {
    for (const r of c.rows) {
      priced.add(`${r.name}
${r.variant ?? ''}`)
      if (c.type.startsWith('Unique') && !(r.variant && RUNIC_BASE.test(r.variant))) listed.add(r.name)
      if (c.type === 'Currency' && r.name === 'Divine Orb') divine = r.chaos
    }
  }
  const rows = day1Rows(table, divine ?? table.divineChaos, (name, variant) => listed.has(name) || priced.has(`${name}
${variant}`))
  return [...rows].map(([type, list]) => denseBlock(type, list, () => [], true))
}
