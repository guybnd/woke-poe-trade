// PoE 2 day-one prices (PoE 1's gen-day1-prices.mjs, for PoE 2 1.0): what
// every item poe.ninja priced in the last PoE 2 league was worth over that
// league's first three days, the middle of the three. Until poe.ninja prices
// the new league, price checks, Net worth and the loot filter's own PoE 2
// filter use them, marked as an estimate (background/poe2/day1.ts).
//
// Items the last league never priced get a rough estimate from NeverSink 2's
// tier instead: the middle day-one price of the items NeverSink files in the
// same tier. Only stackable kinds (currency, fragments, runes, lineage gems...),
// and only tiers with at least 3 priced items. Rerun once NeverSink 2 has its
// file for the new patch, so its new items get one.
//
//   node scripts/gen-poe2-day1-prices.mjs [league] [--neversink <file or url>]
//
// Writes renderer/public/data/poe2/day1-prices.json (in the live data download:
// run `node src/assets/bump-data-version.mjs` in renderer/ after it, so
// installed apps get it without a release):
//   { league, made, divineChaos, items: [[type, name, variant, divines, est], ...] }
// est: 0 = the last league's first days, 1 = NeverSink tier estimate.
import fs from 'node:fs/promises'
import { readFileSync } from 'node:fs'
import path from 'node:path'
import zlib from 'node:zlib'

const OUT = path.resolve(import.meta.dirname, '../renderer/public/data/poe2/day1-prices.json')
const UA = { 'User-Agent': 'woke-poe-trade poe2-day1-prices' }
const NINJA = 'https://poe.ninja/poe2/api'
const NEVERSINK = "https://raw.githubusercontent.com/NeverSinkDev/NeverSink-Filter-for-PoE2/main/NeverSink's%20filter%202%20-%202-SEMI-STRICT.filter"

// Kept in step with background/poe2/ninja.ts (poe2-day1-prices.test.ts checks):
// its own list, then the trade site's exchange groups (data/poe2/exchange-groups.json).
const BASE_EXCHANGE_TYPES = [
  'Currency', 'Fragments', 'Runes', 'Essences', 'SoulCores', 'Abyss', 'UncutGems',
  'Delirium', 'Breach', 'Ritual', 'Expedition', 'LineageSupportGems', 'Idols', 'Verisium'
]
const GROUPS = JSON.parse(readFileSync(path.resolve(import.meta.dirname, '../renderer/public/data/poe2/exchange-groups.json'), 'utf8')).groups
export const EXCHANGE_TYPES = [...BASE_EXCHANGE_TYPES, ...GROUPS.map(g => g.id).filter((id, i, all) => /^\w+$/.test(id) && !BASE_EXCHANGE_TYPES.includes(id) && all.indexOf(id) === i)]
export const ITEM_TYPES = {
  UniqueWeapons: 'UniqueWeapon',
  UniqueArmours: 'UniqueArmour',
  UniqueAccessories: 'UniqueAccessory',
  UniqueFlasks: 'UniqueFlask',
  UniqueJewels: 'UniqueJewel',
  UniqueCharms: 'UniqueCharm',
  UniqueTablets: 'UniqueTablet',
  UniqueSanctumRelics: 'UniqueSanctumRelic'
}

const sleep = ms => new Promise(resolve => setTimeout(resolve, ms))

// poe.ninja's PoE 2 API blocks for about 2 minutes after some 75 quick
// requests: one at a time, spaced out, and a block is waited out without
// counting as a try.
const GAP_MS = 1300
async function get (url, tries = 5) {
  for (let i = 1; ; i++) {
    try {
      const res = await fetch(url, { headers: UA, signal: AbortSignal.timeout(30_000) })
      if (res.status === 404) return null
      if (res.ok) return await res.json()
      if (res.status === 429) {
        const wait = (Number(res.headers.get('retry-after')) || 120) + 5
        console.warn(`blocked, waiting ${wait} s`)
        await sleep(wait * 1000)
        i--
        continue
      }
      throw new Error(`HTTP ${res.status}`)
    } catch (e) {
      if (i >= tries) { console.warn(`gave up on ${url}: ${e.message}`); return null }
      await sleep(1500 * i * i)
    }
  }
}

async function pool (jobs, size = 1) {
  const out = []
  let next = 0
  await Promise.all(Array.from({ length: size }, async () => {
    while (next < jobs.length) {
      const i = next++
      out[i] = await jobs[i]()
      await sleep(GAP_MS)
    }
  }))
  return out
}

// The middle of the three oldest points ({ at: ms, value }).
export function firstDays (points) {
  const vals = (points ?? [])
    .filter(p => p && Number.isFinite(p.at) && p.value > 0)
    .sort((a, b) => a.at - b.at)
    .slice(0, 3)
    .map(p => p.value)
    .sort((a, b) => a - b)
  return vals.length ? vals[Math.floor(vals.length / 2)] : null
}

// An exchange details reply: the item's dated rates against one pair.
export function pairPoints (details, pair) {
  const p = (details?.pairs ?? []).find(x => x?.id === pair)
  return (p?.history ?? []).map(h => ({ at: Date.parse(h.timestamp), value: h.rate }))
}

// Each day's divine price from an exchange details reply, read on that day's
// busiest pair (a cheap orb trades mostly for chaos or exalts in a league's
// first days, and its divine pair is thin: price-insight/ninja-daily.ts
// busiestPair). `perDivine`: that day's chaos and exalts per divine, from the
// Divine Orb's own reply.
const dayOf = ts => new Date(ts).toISOString().slice(0, 10)
export function exchangePoints (details, perDivine) {
  const byDay = new Map()
  for (const p of details?.pairs ?? []) {
    if (p?.id !== 'chaos' && p?.id !== 'divine' && p?.id !== 'exalted') continue
    for (const h of p.history ?? []) {
      const at = Date.parse(h?.timestamp)
      if (!Number.isFinite(at) || !(h.rate > 0)) continue
      const day = dayOf(at)
      const per = p.id === 'divine' ? 1 : perDivine[p.id]?.get(day)
      if (!(per > 0)) continue
      const vol = h.volumePrimaryValue ?? 0
      const best = byDay.get(day)
      if (!best || vol > best.vol) byDay.set(day, { at, value: h.rate / per, vol })
    }
  }
  return [...byDay.values()].map(({ at, value }) => ({ at, value }))
}

// The Divine Orb's own reply: chaos and exalts per divine by day.
export function divineRates (details) {
  const out = { chaos: new Map(), exalted: new Map() }
  for (const p of details?.pairs ?? []) {
    if (!out[p?.id]) continue
    for (const h of p.history ?? []) {
      const at = Date.parse(h?.timestamp)
      if (Number.isFinite(at) && h.rate > 0) out[p.id].set(dayOf(at), h.rate)
    }
  }
  return out
}

// An item history reply: points by days ago (divines). Days priced from
// under 3 listings are left out, as the app leaves out such rows (ninja.ts).
export function historyPoints (h, now = Date.now()) {
  return (Array.isArray(h) ? h : [])
    .filter(p => !(typeof p.count === 'number' && p.count < 3))
    .map(p => ({ at: now - p.daysAgo * 86400e3, value: p.value }))
}

// Only the league's first weeks: an item first seen months in isn't a
// day-one price.
export const FIRST_WEEKS_MS = 21 * 86400e3
export const early = (points, start) => start == null ? points : points.filter(p => p.at < start + FIRST_WEEKS_MS)

// A unique's variant as ninja.ts itemRows files it.
export function uniqueVariant (type, line) {
  return type === 'UniqueFlask' ? '' : type === 'UniqueSanctumRelic' ? 'Relic' : (line.baseType || '')
}

const round = v => v >= 100 ? Math.round(v) : Number(v.toPrecision(3))

// NeverSink 2's stackable tiers: `type|tier` -> base names. Leveling, supply
// and gear groups are left out (their names aren't poe.ninja's).
const TIER_TYPES = /^(currency|fragments|sockets|gems->lineage|verisium|miscmapitemsextra)/
// NeverSink's hide tiers lump many real tiers together: no estimate from them.
const SKIP_TIERS = /leveling|suppl|hide/
// Precursor tablets sit in NeverSink's fragment tiers, but they aren't
// stackables: each is graded by rarity and mods, and poe.ninja prices none by
// name. A tier's price on the plain base read as 129 exalts for an Abyss Tablet.
const NOT_STACKABLE = / Tablet$/
export function neverSinkTiers (text) {
  const groups = new Map()
  let key = null
  for (const line of text.split(/\r?\n/)) {
    const head = /^(?:Show|Hide|Minimal)\b.*\$type->(\S+)\s+\$tier->(\S+)/.exec(line)
    if (head) { key = TIER_TYPES.test(head[1]) && !SKIP_TIERS.test(`${head[1]}|${head[2]}`) ? `${head[1]}|${head[2]}` : null; continue }
    if (/^(Show|Hide|Minimal)\b/.test(line)) { key = null; continue }
    if (!key) continue
    const bt = /^\s*BaseType\s*==\s*(.*)$/.exec(line)
    if (!bt) continue
    const names = [...bt[1].matchAll(/"([^"]+)"/g)].map(m => m[1])
    if (!groups.has(key)) groups.set(key, new Set())
    for (const n of names) if (!NOT_STACKABLE.test(n)) groups.get(key).add(n)
  }
  return groups
}

// Each tier's middle day-one price for the names it has none for, filed under
// the kind most of its priced names are. Tiers with under 3 priced names give none.
export function tierEstimates (groups, priced, min = 3) {
  const out = new Map()
  for (const names of groups.values()) {
    const have = [...names].filter(n => priced.has(n))
    if (have.length < min) continue
    const vals = have.map(n => priced.get(n).divines).sort((a, b) => a - b)
    const mid = vals[Math.floor(vals.length / 2)]
    const kinds = new Map()
    for (const n of have) kinds.set(priced.get(n).type, (kinds.get(priced.get(n).type) ?? 0) + 1)
    const type = [...kinds].sort((a, b) => b[1] - a[1])[0][0]
    for (const n of names) {
      if (priced.has(n)) continue
      // A name in two tiers keeps the lower estimate.
      const was = out.get(n)
      if (!was || mid < was.divines) out.set(n, { type, divines: mid })
    }
  }
  return out
}

async function readNeverSink (src) {
  if (/^https?:/.test(src)) {
    const res = await fetch(src, { headers: UA, signal: AbortSignal.timeout(60_000) })
    if (!res.ok) throw new Error(`NeverSink 2: HTTP ${res.status}`)
    return await res.text()
  }
  const buf = await fs.readFile(src)
  return src.endsWith('.gz') ? zlib.gunzipSync(buf).toString('utf8') : buf.toString('utf8')
}

async function main () {
  const args = process.argv.slice(2)
  const nsAt = args.indexOf('--neversink')
  const nsSrc = nsAt >= 0 ? args.splice(nsAt, 2)[1] : NEVERSINK
  let league = args[0]
  if (!league) {
    // The last league poe.ninja kept, softcore.
    const idx = await get(`${NINJA}/data/index-state`)
    league = (idx?.oldEconomyLeagues ?? []).find(l => !l.hardcore && !/^(Standard|Hardcore)$/.test(l.name))?.name
  }
  if (!league) throw new Error('No PoE 2 league found.')
  const q = encodeURIComponent(league)
  console.log(`league ${league}`)
  const items = []

  // Exchange kinds: one details call per item; its divine pair's dated rates.
  // The Divine Orb first: its rates by day convert the other pairs, and its
  // first day is the league's.
  const divine = await get(`${NINJA}/economy/exchange/current/details?league=${q}&type=Currency&id=divine-orb`)
  const perDivine = divineRates(divine)
  const divineChaos = firstDays(pairPoints(divine, 'chaos'))
  const start = Math.min(...[...perDivine.chaos.keys()].map(d => Date.parse(d)))
  const leagueStart = Number.isFinite(start) ? start : null
  console.log(`league start ${leagueStart ? dayOf(leagueStart) : '?'}, ${divineChaos} chaos per divine`)
  for (const type of EXCHANGE_TYPES) {
    const page = await get(`${NINJA}/economy/exchange/current/overview?league=${q}&type=${type}`)
    const list = (page?.items ?? []).filter(i => i?.detailsId && i.name)
    if (!list.length) { console.warn(`${type}: no page`); continue }
    const rows = await pool(list.map(it => async () => {
      if (it.id === 'divine') return [type, it.name, '', 1, 0]
      const d = await get(`${NINJA}/economy/exchange/current/details?league=${q}&type=${type}&id=${encodeURIComponent(it.detailsId)}`)
      const v = firstDays(early(exchangePoints(d, perDivine), leagueStart))
      return v ? [type, it.name, '', v, 0] : null
    }))
    const got = rows.filter(Boolean)
    items.push(...got)
    console.log(`${type}: ${got.length} of ${list.length}`)
  }

  // Uniques: one history call per row (divines by days ago).
  for (const [ninjaType, type] of Object.entries(ITEM_TYPES)) {
    const page = await get(`${NINJA}/economy/stash/current/item/overview?league=${q}&type=${ninjaType}`)
    const lines = (page?.lines ?? []).filter(l => l?.name && !l.variant && l.id != null && !(typeof l.listingCount === 'number' && l.listingCount < 3))
    if (!lines.length) { console.warn(`${ninjaType}: no page`); continue }
    const seen = new Set()
    const rows = await pool(lines.map(l => async () => {
      const variant = uniqueVariant(type, l)
      const key = `${l.name}\n${variant}`
      if (seen.has(key)) return null
      seen.add(key)
      const v = firstDays(early(historyPoints(await get(`${NINJA}/economy/stash/current/item/history?league=${q}&type=${ninjaType}&id=${l.id}`)), leagueStart))
      return v ? [type, l.name, variant, v, 0] : null
    }))
    const got = rows.filter(Boolean)
    items.push(...got)
    console.log(`${ninjaType}: ${got.length} of ${lines.length}`)
  }

  if (items.length < 300) throw new Error(`Only ${items.length} items priced: poe.ninja may have changed. Not writing.`)
  if (!(divineChaos > 0)) throw new Error('No Divine Orb price in chaos. Not writing.')

  // NeverSink 2's tiers for what the league never priced.
  const priced = new Map()
  for (const [type, name, variant, divines] of items) if (!variant && !priced.has(name)) priced.set(name, { type, divines })
  let estimates = 0
  try {
    const est = tierEstimates(neverSinkTiers(await readNeverSink(nsSrc)), priced)
    for (const [name, e] of est) items.push([e.type, name, '', e.divines, 1])
    estimates = est.size
    console.log(`NeverSink 2 tier estimates: ${est.size}`)
  } catch (e) {
    console.warn(`no NeverSink 2 estimates: ${e.message}`)
  }

  for (const r of items) r[3] = round(r[3])
  items.sort((a, b) => a[0].localeCompare(b[0]) || a[1].localeCompare(b[1]) || a[2].localeCompare(b[2]))
  const made = new Date().toISOString().slice(0, 10)
  await fs.writeFile(OUT, JSON.stringify({ league, made, divineChaos: round(divineChaos), items }) + '\n')
  console.log(`wrote ${items.length} items (${estimates} estimates) to ${path.relative(process.cwd(), OUT)}`)
}

if (process.argv[1] && import.meta.filename === path.resolve(process.argv[1])) {
  main().catch(e => { console.error(e); process.exit(1) })
}
