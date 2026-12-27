// Shared by net-poe1.golden.ts and net-poe2.golden.ts. One JSON line per case:
// { f: what ran, i: what it was given, o: what today's code answered }.
import fs from 'fs'
import path from 'path'
import { gunzipSync, gzipSync } from 'zlib'
import { nextTick, shallowRef } from 'vue'
import { parseClipboard, type ParsedItem } from '@/parser'
import { isPoe2Data } from '@/assets/data'
import { requestResults, createTradeRequest, type PricingResult } from '@/web/price-check/trade/pathofexile-trade'
import { requestTradeResultList as requestBulk, execBulkSearch, bulkWhisper } from '@/web/price-check/trade/pathofexile-bulk'
import { toPoe2Request, tradeApiPath, tradeSitePath } from '@/web/price-check/trade/poe2-trade'
import { RATE_LIMIT_RULES } from '@/web/price-check/trade/common'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { clusterResColumnStats } from '@/web/price-check/filters/pseudo/cluster-res'
import { pseudoRuleStats } from '@/web/price-check/filters/pseudo'
import type { FilterOrGroup, StatFilter } from '@/web/price-check/filters/interfaces'
import { exactDetailsId, getDetailsId } from '@/web/price-check/trends/getDetailsId'
import { displayRounding, usePoeninja } from '@/web/background/Prices'
import { emptyDays } from '@/web/background/poe2/price-days'
import { loadPoe2Overviews, POE2_EXCHANGE_TYPES } from '@/web/background/poe2/ninja'
import { gemListingTip } from '@/web/woke/price-insight/gem-listing-tip'
import { grantedSkillLines, listingTipItem, runeSlots, socketDots, socketSummary, type ListingItem } from '@/web/woke/price-insight/listing-tip'
import { listingDetail } from '@/web/woke/price-insight/listing-tip-detail'
import { eldritchMark, isCorruption, loadImplicitTable } from '@/web/woke/price-insight/eldritch-listing'
import { formatStatValue, listingStatValue, pickAddedColumns, pickStatColumns, statTone, statColumnsThatFit } from '@/web/woke/price-insight/stat-columns'
import { buildInsight, oneUnvaluedCurrency, yourUnitText } from '@/web/woke/price-insight/insight'
import { useInsight } from '@/web/woke/price-insight/useInsight'
import { CURRENCY_TAGS } from '@/web/woke/trade/whispers'
import { POE2_CURRENCY_TAGS } from '@/web/woke/trade/poe2/trade-lines'
import { groupListings, rowTitle, sortByValue } from '@/web/woke/price-insight/listing-rows'
import { bulkAmount, bulkSides, cheapestFirst, cheapestSide, dropJunkAsks, ninjaRatio } from '@/web/woke/price-insight/bulk-sides'
import { foldSellerListings, sellerRuns } from '@/web/woke/price-insight/fold-seller'
import { chaosMayHide, currencySteps, currencyTitle, nextCurrencyView, strikesAsk } from '@/web/woke/price-insight/price-currency'
import { compareToSearched, listingFits } from '@/web/woke/price-insight/local-filter'
import { chaosOrbRow, fixedPriceItem, instantCardKind, isPoe2UnidUnique, isUnidUniqueJewel, isUnidVariableUnique, ninjaPrice, ninjaRates, ninjaTotal, cheapUnit } from '@/web/woke/price-insight/ninja-first'
import { dataAge } from '@/web/woke/price-insight/data-age'
import { asksOf } from '@/web/woke/price-insight/last-asks'
import { dailySeries, doubtText, savedStep } from '@/web/woke/price-insight/ninja-trust'
import { heldPrice, heldText, ninjaDoubt } from '@/web/woke/shared/price-trust'
import { cardChance, withDropRate } from '@/web/woke/shared/card-cap'
import { feedDays, parseDenseChunks } from '@/web/woke/market/parse'
import { leagueSeries, lastDays, ninjaWeek, openingRange, pointReadout, rangeForLeagueAge, RANGE_ORDER, seriesChange } from '@/web/woke/price-insight/history'
import { alignLastLeague } from '@/web/woke/price-insight/last-league'
import { sameDayExtend } from '@/web/woke/price-insight/same-day-line'
import { busiestPair, detailsUrls, ninjaDetailsPoints } from '@/web/woke/price-insight/ninja-daily'
import { divRateView } from '@/web/woke/price-insight/div-rate'
import { identifiedSpread, rangeText, unidRead } from '@/web/woke/price-insight/unid-compare'
import { quoteFromListings } from '@/web/woke/shared/trade-quotes'
import { tradeQuery } from '@/web/woke/shared/unid-prices'
import { lastLeagueOf } from '@/web/woke/shared/poe1-leagues'
import { POE2_LEAGUES } from '@/web/background/poe2/league-dates'
import { exaltChaos, setDivineRate, setExaltRate, setSmallUnitPick, type PriceUnit } from '@/web/woke/ui/small-unit'
import { formatPrice } from '@/web/woke/ui/format'
import { FIXTURES, fixture } from '../../../../renderer/test/helpers/game-data'
import * as app from './net-mocks'

export const mocks = app
export type Game = 'poe1' | 'poe2'
const NOW = Date.UTC(2026, 11, 21, 12)
const HOUR = 3600_000
const DAY = 24 * HOUR

// ---- the same made-up numbers every run ----
let seed = 1
function rnd (): number {
  seed = (Math.imul(seed ^ (seed >>> 15), 0x2C1B3C6D) + 0x9E3779B9) | 0
  let t = seed ^ (seed >>> 13)
  t = Math.imul(t, 0x297A2D39)
  return ((t ^ (t >>> 16)) >>> 0) / 4294967296
}
const int = (lo: number, hi: number) => lo + Math.floor(rnd() * (hi - lo + 1))
const one = <T>(list: readonly T[]): T => list[int(0, list.length - 1)]
/** A price from a hundredth to a hundred thousand, rounded as sellers and poe.ninja do. */
const price = () => Number((10 ** (rnd() * 7 - 2)).toPrecision(int(1, 5)))

const lines: string[] = []
/** Items the filters fail on, by what they said. */
const failed = new Set<string>()
let last = ''
const save = (f: string, i: unknown, o: unknown) => {
  if (f !== last && process.env.STEPS) fs.appendFileSync(process.env.STEPS, `${f} ${performance.now() | 0}\n`)
  last = f
  lines.push(JSON.stringify({ f, i, o }))
}
const json = (rel: string) => JSON.parse(fixture(rel))
const fromMap = (m: ReadonlyMap<string, unknown>) => Object.fromEntries(m)

export async function writeGoldens (game: Game) {
  const log = console.log
  console.log = () => {}
  vi.useFakeTimers({ now: NOW, toFake: ['Date'] })
  const poe2 = game === 'poe2'
  const items = texts(game)
  if (!poe2) implicitTableNow = await loadImplicitTable()
  const real = listed(game)
  for (const [i, x] of [...real, ...poe2 ? [] : altarItems(), ...changed(real)].entries()) tips(i, x)
  await fetches(game)
  if (!poe2) await bulkAnswers()
  columns(items, game)
  localFilter(items)
  insights(poe2)
  bulks(poe2)
  currencies(poe2)
  lookups(items)
  await prices(game)
  trust(poe2)
  units(poe2)
  history(game)
  requests(game)
  console.log = log
  const file = path.join(__dirname, `net-${game}.ndjson.gz`)
  fs.writeFileSync(file, gzipSync(lines.join('\n') + '\n', { level: 9 }))
  if (failed.size) console.log([...failed].slice(0, 5))
  console.log(`${game}: ${lines.length} cases -> ${file}`)
}

/** The parser goldens' items: both sides read the texts from there. */
function texts (game: Game): Array<{ id: string, item: ParsedItem }> {
  const file = path.join(__dirname, `../parser-${game}.ndjson.gz`)
  const out: Array<{ id: string, item: ParsedItem }> = []
  for (const line of gunzipSync(fs.readFileSync(file)).toString('utf-8').split('\n').slice(1).filter(Boolean)) {
    const { id, text } = JSON.parse(line) as { id: string, text: string }
    const res = parseClipboard(text)
    if (res.isOk()) out.push({ id, item: res.value })
  }
  return out
}

// ---- listings ----

function listed (game: Game): ListingItem[] {
  if (game === 'poe1') return ['beasts', 'items', 'tiers'].flatMap(f => json(`trade/listing-${f}.json`) as ListingItem[])
  const fetched = ['fetch-gold-rings', 'fetch-stash-unpriced'].flatMap(f => (json(`poe2-trade2/${f}.json`).result as any[]).map(r => r.item))
  return [...fetched, ...json('poe2-trade2/listings-properties.json')]
}

/** Items with altar and corruption implicits from the app's own table, some a step off it. */
function altarItems (): ListingItem[] {
  const table = implicitTableNow
  if (!table) throw new Error('no implicit table')
  const out: any[] = []
  for (const [kind, rows] of [['eldritch', table.eldritch], ['corrupted', table.corrupted]] as Array<[string, Record<string, number[][]>]>) {
    for (const [stat, ranges] of Object.entries(rows)) {
      if (rnd() < 0.5) continue
      const [low, high] = one(ranges)
      const off = rnd() < 0.15 ? 1 : 0
      const line = { description: `${low}% to a thing`, hash: `implicit.stat_${stat}`, mods: [{ name: '', tier: '', magnitudes: [{ min: String(-low), max: String(high + off) }] }] }
      out.push({ frameType: 2, name: 'Doom Shell', typeLine: 'Vaal Regalia', baseType: 'Vaal Regalia', ilvl: 85, implicitMods: [line], explicitMods: [], ...(kind === 'eldritch' ? { searing: rnd() < 0.7, tangled: rnd() < 0.6 } : { corrupted: true }) })
    }
  }
  return out
}

/** The saved items with fields dropped, and marks set, at random. */
function changed (real: ListingItem[]): ListingItem[] {
  const marks = ['corrupted', 'doubleCorrupted', 'fractured', 'synthesised', 'duplicated', 'searing', 'tangled']
  return Array.from({ length: 200 }, () => {
    const item: any = { ...one(real) }
    for (const k of Object.keys(item)) if (rnd() < 0.12) delete item[k]
    for (const m of marks) if (rnd() < 0.2) item[m] = true
    if (rnd() < 0.3) item.frameType = int(0, 10)
    return item
  })
}

function tips (at: number, item: ListingItem) {
  const detail = listingDetail(item)
  const props = item.properties ?? []
  const level = props.find(p => p.type === 5)?.values[0][0] as string | undefined
  const quality = props.find(p => p.type === 6)?.values[0][0] as string | undefined
  const gem = (x: ListingItem) => (gemListingTip(x, level, quality) as any) ?? null
  const table = (key: any) => key && implicitTableNow ? { corruption: isCorruption(key, implicitTableNow), mark: eldritchMark(key, implicitTableNow) } : null
  save('tip', { at, item }, {
    tip: listingTipItem(item),
    detail,
    marks: detail.implicits.map(l => table(l.eldritch ?? l.corruption)),
    sockets: socketSummary(item.sockets).text,
    dots: socketDots(item.sockets),
    runes: runeSlots(item),
    skills: grantedSkillLines(item),
    gem: gem({ ...item, frameType: 4 } as ListingItem)
  })
}
let implicitTableNow: any = null

const CURRENCIES = { poe1: ['chaos', 'divine', 'exalted', 'mirror', 'alch', 'no price'], poe2: ['exalted', 'divine', 'chaos', 'transmute', 'annul', 'no price'] }

/** A made-up listing around `item`, as the trade site sends it. */
function rawListing (game: Game, n: number, item: any) {
  const fee = rnd() < 0.4 ? int(1, 9999) : undefined
  const currency = one(CURRENCIES[game])
  return {
    id: `r${n}`,
    listing: {
      indexed: new Date(NOW - rnd() ** 4 * 40 * DAY).toISOString().replace(/\.\d+Z/, 'Z'),
      ...(rnd() < 0.7 ? { stash: { name: one(['~b/o 1 chaos', 'Dump', '']), ...(rnd() < 0.8 ? { x: int(0, 23), y: int(0, 23) } : {}) } } : {}),
      ...(rnd() < 0.5 ? { whisper: '@a Hi, I would like to buy your thing' } : {}),
      price: currency === 'no price' ? null : { type: '~price', amount: one([1, 2, 5, 10, 25, 0.5, 100]), currency },
      ...(fee != null ? { fee, hideout_token: 'token' } : {}),
      account: { name: one(['Ann#1234', 'bob', 'Cid#1', 'me#1', 'Eve']), lastCharacterName: 'Char', online: one([null, {}, { status: 'afk' }, { league: 'x' }]) }
    },
    item: { ...item, ...(rnd() < 0.5 ? { note: '~price 1 chaos' } : {}), ...(rnd() < 0.2 ? { stackSize: int(1, 40) } : {}), ...(rnd() < 0.3 ? { corrupted: true } : {}), ...(rnd() < 0.05 ? { doubleCorrupted: true } : {}) }
  }
}

const corruptKind = (r: PricingResult) => r.corrupted ? (r.twiceCorrupted ? 2 : 1) : 0

async function fetches (game: Game) {
  const all = listed(game)
  const answers: any[] = game === 'poe2'
    ? ['fetch-gold-rings', 'fetch-stash-unpriced'].map(f => json(`poe2-trade2/${f}.json`))
    : [json('http/www.pathofexile.com/api/trade/fetch/_any.json')]
  let n = 0
  for (let i = 0; i < 40; i++) answers.push({ result: Array.from({ length: 10 }, () => rnd() < 0.03 ? null : rawListing(game, n++, one(all))) })
  for (const [i, body] of answers.entries()) {
    app.answer.body = JSON.stringify(body)
    for (const l of RATE_LIMIT_RULES.FETCH) l.destroy()
    RATE_LIMIT_RULES.FETCH.clear()
    const results = await requestResults('q', [`ids${i}`], { accountName: 'me' })
    // A missing item level or character reads "undefined" there, and is left out here.
    const out = results.map(({ tipItem, ...r }) => ({ ...r, itemLevel: r.itemLevel === 'undefined' ? undefined : r.itemLevel, ign: r.ign ?? '' }))
    save('fetch', { body, account: 'me' }, out)
    for (const collapse of [true, false]) {
      const grouped = foldSellerListings(results.map(r => ({ ...r })), { foldFee: collapse, same: (a, b) => corruptKind(a) === corruptKind(b) && a.itemLevel === b.itemLevel })
      save('group', { collapse, listings: out }, grouped.map(g => ({ id: g.id, times: g.listedTimes, ids: g.memberIds, stack: g.stackSize })))
      save('runs', { collapse, listings: out }, sellerRuns(grouped))
    }
  }
}

async function bulkAnswers () {
  const body = json('http/www.pathofexile.com/api/trade/exchange/_any.post.json')
  const text = 'Item Class: Stackable Currency\nRarity: Currency\nDivine Orb\n--------\nStack Size: 1/20\n--------\nRandomises the values of the random modifiers on an item'
  const item = parseClipboard(text)._unsafeUnwrap()
  void requestBulk
  let n = 0
  for (const have of [['chaos'], ['divine', 'chaos']]) {
    for (let k = 0; k < 12; k++) {
      // The saved answer first, then made-up ones of its shape.
      const results = Object.values(body.result) as any[]
      const made = k === 0
        ? body
        : {
            ...body,
            total: int(1, 300),
            result: Object.fromEntries(Array.from({ length: int(1, 90) }, () => {
              const r = JSON.parse(JSON.stringify(one(results)))
              r.id = `b${n++}`
              r.listing.indexed = new Date(NOW - rnd() ** 3 * 20 * DAY).toISOString()
              r.listing.account.name = `acc${int(1, 30)}`
              r.listing.offers[0].exchange = { ...r.listing.offers[0].exchange, currency: one(have), amount: int(1, 300) }
              r.listing.offers[0].item = { ...r.listing.offers[0].item, amount: int(1, 20), stock: int(0, 500) }
              return [r.id, r]
            }))
          }
      app.answer.body = JSON.stringify(made)
      for (const set of [RATE_LIMIT_RULES.EXCHANGE]) { for (const l of set) l.destroy(); set.clear() }
      const league = `bulk${have.length}-${k}`
      const got = await execBulkSearch(item, { trade: { league, offline: false }, searchExact: {} } as any, have, { accountName: 'acc3' })
      save('bulk', { body: made, have, account: 'acc3' }, got)
      const first = got[0]?.listed[0]
      if (first) save('bulkWhisper', { offer: first, lots: 3 }, bulkWhisper(first, 3))
    }
  }
}

// ---- columns ----

const box = (v: unknown) => typeof v === 'number' ? v : null
const statRow = (f: FilterOrGroup) => {
  if (f.group) return { isGroup: true, disabled: f.disabled, tradeId: [] }
  const pick = (f as any).swapPick as { keys: Array<{ label: string, ref: string }> } | undefined
  const total = clusterResColumnStats(f) ?? (f.tradeId[0]?.startsWith('pseudo.') ? pseudoRuleStats(f.statRef) : undefined)
  return {
    tradeId: f.tradeId,
    statRef: f.statRef,
    text: f.text,
    disabled: f.disabled,
    not: !!f.not,
    hasOption: f.option != null,
    mapExtra: !!f.mapExtra,
    ...(f.roll ? { roll: { value: f.roll.value, min: box(f.roll.min), max: box(f.roll.max), dp: !!f.roll.dp, isNegated: f.roll.isNegated, better: f.roll.better ?? null } } : {}),
    // A few PoE 2 stats set how many decimals show.
    ...(typeof f.roll?.dp === 'number' ? { places: f.roll.dp } : {}),
    swap: pick?.keys.map(k => ({ label: k.label, ref: k.ref })) ?? [],
    ...(total ? { total: total.map((s: any) => [s.ref, s.multiplier ?? 1]) } : {})
  }
}
const PRESET = { league: 'x', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

/** An item's own copy as a trade listing: its marked lines by kind, the rest explicit. */
function asListing (item: ParsedItem): ListingItem {
  const out: Record<string, string[]> = { explicitMods: [] }
  for (const line of item.rawText.split(/\r?\n/).slice(3)) {
    const m = /^(.+) \((implicit|enchant|crafted|fractured|rune)\)$/.exec(line)
    if (m) (out[`${m[2]}Mods`] ??= []).push(m[1])
    else if (/\d/.test(line) && !/:|^\{|^-+$/.test(line)) out.explicitMods.push(line.replace(/(\d)\([^)]*\)/g, '$1'))
  }
  return { ...out, properties: [{ name: 'Quality', values: [[`+${item.quality ?? 0}%`, 1]], displayMode: 0, type: 6 }], ilvl: item.itemLevel } as unknown as ListingItem
}

function columns (items: Array<{ id: string, item: ParsedItem }>, game: Game) {
  const real = listed(game)
  let before: ListingItem = {}
  for (const { id, item } of items) {
    let stats: FilterOrGroup[]
    try {
      const { presets, active } = createPresets(item, PRESET)
      stats = presets.find(p => p.id === active)!.stats
    } catch (e) { failed.add(`${id}: ${(e as Error).stack?.split("\n").slice(0, 3).join(" ")}`); continue }
    if (!stats.length) continue
    for (const s of stats) s.disabled = false
    const cols = pickStatColumns(stats)
    if (!cols.length) continue
    const own = asListing(item)
    const seen = [own, before, one(real)]
    before = own
    save('columns', { id, rows: stats.map(statRow), listings: seen }, {
      columns: cols.map(({ source, ...c }) => ({ ...c, dp: !!c.dp })),
      values: seen.map(l => cols.map(c => {
        const v = listingStatValue(l, c, item.category)
        const tone = statTone(v, c)
        return [v, formatStatValue(v, c), tone && [tone.dir === 'higher', tone.strength]]
      }))
    })
  }
  added(items)
  for (let i = 0; i < 60; i++) {
    const args = [int(0, 900), int(100, 500), one([1, 1.25, 0.9]), int(0, 12)] as const
    save('fit', args, statColumnsThatFit(...args))
  }
}

/** Mods added under the stats: some the item has, some another item's. */
function added (items: Array<{ id: string, item: ParsedItem }>) {
  let others: StatFilter[] = []
  for (const { id, item } of items) {
    let rows: FilterOrGroup[]
    try {
      const { presets, active } = createPresets(item, PRESET)
      rows = presets.find(p => p.id === active)!.stats
    } catch { continue }
    const own = rows.filter((s): s is StatFilter => !s.group && s.roll != null)
    const from = [...own, ...others.slice(0, 4)]
    others = own.length ? own : others
    if (!from.length || rnd() < 0.5) continue
    const mods = Array.from({ length: int(1, 4) }, () => {
      const s = one(from)
      return { statRef: s.statRef, tradeId: s.tradeId, kind: s.tradeId[0].split('.')[0], min: one(['' as const, 10, 1.5]), max: one(['' as const, 90]), disabled: rnd() < 0.1, group: int(0, 1) }
    }).filter(m => ['pseudo', 'explicit', 'implicit', 'crafted', 'fractured', 'enchant', 'rune'].includes(m.kind))
    if (!mods.length) continue
    const notGroup = rnd() < 0.3
    const cols = pickAddedColumns({ addedMods: mods, addedGroups: [{ id: 0, type: 'and', min: '', max: '' }, { id: 1, type: notGroup ? 'not' : 'and', min: '', max: '' }] } as any, rows, item)
    const seen = [asListing(item)]
    save('added', {
      id,
      rows: rows.map(statRow),
      mods: mods.map(m => {
        const total = m.kind === 'pseudo' ? pseudoRuleStats(m.statRef) : undefined
        return { ...m, min: box(m.min), max: box(m.max), notGroup: notGroup && m.group === 1, ...(total ? { total: total.map((s: any) => [s.ref, s.multiplier ?? 1]) } : {}) }
      }),
      listings: seen
    }, { columns: cols.map(({ source, ...c }) => c), values: seen.map(l => cols.map(c => listingStatValue(l, c, item.category))) })
  }
}

function localFilter (items: Array<{ id: string, item: ParsedItem }>) {
  for (const { id, item } of items) {
    if (rnd() < 0.6) continue
    let filters: any, stats: FilterOrGroup[]
    try {
      const { presets, active } = createPresets(item, PRESET)
      const p = presets.find(p => p.id === active)!
      filters = p.filters
      stats = p.stats
    } catch (e) { failed.add(`${id}: ${(e as Error).stack?.split("\n").slice(0, 3).join(" ")}`); continue }
    const rolled = stats.filter((s): s is StatFilter => !s.group && s.roll != null)
    if (!rolled.length) continue
    // The request is the price crate's: here each row's own part of it stands in.
    const query = () => JSON.stringify(createTradeRequest(filters, stats))
    const searchedQuery = query()
    const searched = JSON.parse(JSON.stringify(stats)) as FilterOrGroup[]
    for (let k = int(1, 2); k > 0; k--) {
      const s = one(rolled)
      const what = rnd()
      if (what < 0.2) s.disabled = !s.disabled
      else if (what < 0.7) s.roll!.min = Number((s.roll!.value * (0.7 + rnd() * 0.6)).toFixed(1))
      else if (what < 0.9) s.roll!.max = Number((s.roll!.value * (0.9 + rnd())).toFixed(1))
      else s.roll!.min = ''
    }
    // Every request the comparison asks for, by the ranges it puts in.
    const asked: Record<string, string> = {}
    const live = stats.map(statRow)
    const orig = JSON.stringify
    const state = compareToSearched(searchedQuery, searched, filters, stats)
    void orig
    const texts = [query()]
    const ranges = (row: number, from: any) => {
      const s = stats[row] as StatFilter
      const keep = [s.disabled, s.roll!.min, s.roll!.max] as const
      ;[s.disabled, s.roll!.min, s.roll!.max] = from
      return () => { [s.disabled, s.roll!.min, s.roll!.max] = keep }
    }
    const put = (changes: Array<[number, any]>) => {
      const undo = changes.map(([row, from]) => ranges(row, from))
      const q = query()
      undo.forEach(u => u())
      let at = texts.indexOf(q)
      if (at < 0) at = texts.push(q) - 1
      asked[changes.map(([row, [d, lo, hi]]) => `${row}:${d}:${box(lo) ?? ''}:${box(hi) ?? ''}`).join('|')] = String(at)
    }
    const changed = stats.flatMap((s, row) => {
      const o = searched[row]
      if (s.group || o.group || !s.roll || !o.roll) return []
      const a = [s.disabled, box(s.roll.min), box(s.roll.max)]; const b = [o.disabled, box(o.roll.min), box(o.roll.max)]
      return JSON.stringify(a) === JSON.stringify(b) ? [] : [[row, [o.disabled, o.roll.min, o.roll.max]] as [number, any]]
    })
    put([])
    put(changed)
    for (const c of changed) put([c])
    for (const [row] of changed) put([[row, [(stats[row] as StatFilter).disabled, '', '']]])
    let from = texts.indexOf(searchedQuery)
    if (from < 0) from = texts.push(searchedQuery) - 1
    const checks = state.kind === 'narrowed' ? state.checks : []
    const seen = [asListing(item)]
    save('local', { id, searched: searched.map(statRow), live, query: String(from), asked, listings: seen }, {
      kind: state.kind,
      checks: checks.map((c: any) => ({ key: c.column.key, min: c.min ?? null, max: c.max ?? null, required: c.required })),
      fits: seen.map(l => listingFits(l, checks, item.category))
    })
  }
}

// ---- the verdict and rows ----

function rates (poe2: boolean) {
  const r = {
    divine: rnd() < 0.08 ? undefined : poe2 ? int(5, 60) + 0.5 : int(80, 900),
    exalt: poe2 && rnd() < 0.95 ? Number((0.02 + rnd()).toPrecision(3)) : undefined,
    pick: one<PriceUnit>(poe2 ? ['ex', 'chaos', 'div'] : ['chaos', 'div'])
  }
  setSmallUnitPick(r.pick)
  setDivineRate(r.divine)
  setExaltRate(r.exalt)
  return r
}

const STATUS = ['offline', 'online', 'afk'] as const
function listing (n: number, center: number, r: { divine?: number }, poe2: boolean) {
  const chaos = center * (rnd() < 0.15 ? 0.05 + rnd() * 0.5 : 0.85 + rnd() ** 2 * 2)
  const cur = one(poe2 ? ['chaos', 'divine', 'exalted', 'annul', 'exalted'] : ['chaos', 'chaos', 'divine', 'exalted', 'mirror'])
  const amount = cur === 'divine' && r.divine ? chaos / r.divine : chaos
  const age = rnd() < 0.3 ? rnd() * HOUR : rnd() ** 3 * 30 * DAY
  return {
    id: `l${n}`,
    priceAmount: Math.max(0, Number(amount.toPrecision(2))),
    priceCurrency: cur,
    ...(rnd() < 0.95 ? { indexedAt: new Date(NOW - Math.floor(age / 1000) * 1000).toISOString() } : {}),
    relativeDate: '',
    hasNote: rnd() < 0.9,
    hasFee: rnd() < 0.45,
    isMine: rnd() < 0.05,
    accountName: `acc${int(1, 14)}`,
    accountStatus: one(STATUS),
    listedTimes: rnd() < 0.15 ? int(2, 9) : 1,
    ...(rnd() < 0.15 ? { stackSize: int(1, 30) } : {}),
    ign: '',
    twiceCorrupted: false,
    listedItem: null
  }
}

function insights (poe2: boolean) {
  const other = poe2 ? { exalted: 0.4, annul: 60 } : { exalted: 12, annul: 6 }
  for (let k = 0; k < 900; k++) {
    const r = rates(poe2)
    const center = 10 ** (rnd() * 4.5 - 0.5)
    const list = Array.from({ length: int(0, 28) }, (_, i) => listing(i, center, r, poe2))
    const opts = { divine: r.divine, otherRates: other, now: NOW }
    const ins = buildInsight(list, opts)
    const { ceiling, floor, buyout, ...rest } = ins
    const chaosOf = (l: any) => ins.prices.get(l.id) ?? null
    const rows = groupListings(list, { now: NOW, dropped: ins.dropped, merge: k % 5 !== 0, detail: l => String(l.stackSize ?? '') })
    const sorted = sortByValue(rows, x => chaosOf(x.lead))
    const asks = asksOf(list, r.divine ?? null, null, null, false, list.length, ins.dropped, r.exalt)
    save('insight', { rates: r, other, now: NOW, merge: k % 5 !== 0, listings: list }, {
      insight: { ...rest, ceiling, floor, buyout, dropped: fromMap(ins.dropped), prices: fromMap(ins.prices) },
      rows: rows.map(x => ({ ids: x.members.map(m => m.id), count: x.count, sellers: x.sellers, status: x.status, band: x.band, tone: x.tone, ageText: x.ageText, dropped: x.dropped, title: rowTitle(x) })),
      sorted: sorted.map(x => x.lead.id),
      unvalued: oneUnvaluedCurrency(list, opts),
      units: list.map(l => yourUnitText(l.priceAmount, l.priceCurrency, opts)),
      asks: { chaos: asks.chaos, mine: asks.mine, loaded: asks.loaded, cheapest: asks.cheapest },
      quote: quoteFromListings(list, r.divine ?? 0, 3)
    })
  }
}

function bulks (poe2: boolean) {
  const sides = bulkSides(poe2)
  const offers = (n: number, unit: number) => Array.from({ length: n }, (_, i) => {
    const itemAmount = one([1, 1, 1, 5, 10, 100, 0])
    return {
      id: `o${i}`, relativeDate: '', ign: '', accountStatus: 'online',
      exchangeAmount: Math.max(rnd() < 0.05 ? 0 : 1, Math.round(itemAmount * unit * (rnd() < 0.1 ? 0.3 : 0.9 + rnd() * 0.5) * (rnd() < 0.05 ? 40 : 1))),
      itemAmount,
      stock: int(0, 400),
      accountName: `acc${int(1, 12)}`,
      isMine: rnd() < 0.05
    }
  })
  for (let k = 0; k < 600; k++) {
    const r = rates(poe2)
    const unit = 10 ** (rnd() * 3 - 1)
    const list = offers(int(0, 25), unit)
    const need = one([1, 1, 5, 10, 100])
    const side = one(sides)
    const loaded = sides.map(curr => ({
      curr,
      offers: rnd() < 0.15 ? null : offers(int(0, 12), unit * one([1, 1, 0.3, 4]) / (curr === 'xchgChaos' ? 1 : curr === 'xchgStable' ? r.divine || 200 : r.exalt || 3)),
      total: rnd() < 0.1 ? null : int(0, 200),
      inChaos: curr === 'xchgChaos' ? 1 : curr === 'xchgStable' ? r.divine : r.exalt
    }))
    const kept = dropJunkAsks(list, unit)
    save('bulkTable', { rates: r, need, side, ninja: unit, offers: list, sides: loaded }, {
      rows: cheapestFirst(kept).map(o => [list.indexOf(o), bulkAmount(o.exchangeAmount / o.itemAmount)]),
      ratio: ninjaRatio(unit, side),
      cheapest: cheapestSide(loaded, need)
    })
  }
}

function currencies (poe2: boolean) {
  const views = ['all', 'chaos', 'divine', 'exalted'] as const
  for (const searched of [null, 'chaos', 'divine', 'chaos_divine', 'exalted', 'exalted_divine']) {
    save('currency', { searched }, {
      steps: currencySteps(poe2, searched).map(s => [s.value, s.label, s.what]),
      next: views.map(v => nextCurrencyView(v, poe2, searched)),
      titles: views.map(v => currencyTitle(v, searched, poe2))
    })
  }
  for (let k = 0; k < 120; k++) {
    const list = Array.from({ length: int(0, 60) }, (_, i) => ({ ...listing(i, 100, { divine: 200 }, poe2), ...(k % 2 ? { priceCurrency: 'divine', priceAmount: int(1, 12) } : {}) }))
    const searched = one([null, 'chaos', 'divine'])
    save('chaosHides', { searched, listings: list }, chaosMayHide(list, searched))
  }
  for (const c of ['chaos', 'divine', 'exalted', 'annul']) save('strikes', c, strikesAsk(c))
}

// ---- prices ----

function lookups (items: Array<{ id: string, item: ParsedItem }>) {
  for (const { id, item } of items) {
    const q = getDetailsId(item) ?? null
    const exact = exactDetailsId(item)
    save('lookup', id, {
      q,
      exact,
      fixed: fixedPriceItem(item as any),
      instant: [instantCardKind(item as any, exact?.variant), instantCardKind(item as any, undefined)],
      unid: [isUnidUniqueJewel(item as any), isUnidVariableUnique(item as any), isPoe2UnidUnique(item as any)],
      chaosOrb: chaosOrbRow(item as any, 200, [0, 100, null, -50])
    })
    if (item.rarity === 'Unique' || rnd() < 0.05) save('tradeQuery', item.info.refName, [true, false].map(u => tradeQuery(item.info.refName, u)))
  }
}

async function prices (game: Game) {
  const poe2 = game === 'poe2'
  const league = poe2 ? 'Conquerors of Wraeclast' : 'Covens'
  let blob: string
  const names = new Set<string>(['Divine Orb', 'Exalted Orb', 'Nothing'])
  if (poe2) {
    const replies: Record<string, any> = {}
    for (const f of ['Currency', 'Runes', 'UniqueAccessories', 'UniqueFlasks', 'UniqueSanctumRelics', 'UniqueWeapons']) replies[f] = json(`poe2-ninja/${f}.json`)
    for (const f of ['Abyss', 'Breach', 'Delirium', 'Expedition', 'Fragments', 'Ritual', 'Verisium']) replies[f] = json(`http/poe.ninja/poe2/1.0-${f.toLowerCase()}.json`)
    let days: any = null
    const day = async (n: number, only: string[], out: 'text' | 'none') => {
      const now = NOW + n * DAY
      const given = Object.fromEntries(Object.entries(replies).filter(([k]) => !only.length || only.includes(k)))
      const text = await loadPoe2Overviews(league, async url => {
        const body = given[new URL(`https://${url}`).searchParams.get('type')!]
        return body ? new Response(JSON.stringify(body)) : new Response('', { status: 503 })
      }, { load: () => days, save: (_, d) => { days = JSON.parse(JSON.stringify(d)) } }, now, async () => null, async () => null)
      save('overviews', { league, now, answers: given }, out === 'text' ? { text, days } : null)
      return text
    }
    await day(0, [], 'text')
    await day(1, ['Currency', 'Runes'], 'text')
    // One without its Currency answer keeps yesterday's.
    await day(3, ['Runes', 'Abyss'], 'text')
    blob = await day(4, [], 'text')
    void emptyDays
  } else {
    const rows: Array<{ type: string, name: string, variant?: string, chaos: number, graph: unknown }> = []
    for (const f of ['ninja-mod-keyed/covens-rows.json', 'ninja-picks-price/covens-rows.json']) collectRows(json(f), rows)
    const real = json('http/poe.ninja/poe1/api/economy/current/dense/overviews.json')
    const more = new Map<string, any[]>()
    for (const r of rows) (more.get(r.type) ?? more.set(r.type, []).get(r.type)!).push({ name: r.name, variant: r.variant, chaos: r.chaos, graph: r.graph ?? [] })
    for (const [type, lines] of more) (real.currencyOverviews ?? real.overviews ?? real.itemOverviews).push({ type, lines })
    blob = JSON.stringify(real)
  }
  app.pickLeague(league)
  app.answer.of = url => url.includes('poe.ninja') ? { body: blob, status: 200 } : { body: '{}', status: 404 }
  if (poe2) {
    // Straight in as poe.ninja's answers, a category each, would go through
    // the PoE 2 loader again: the text above is what it reads.
    const mod = await import('@/web/background/poe2/ninja')
    vi.spyOn(mod, 'loadPoe2Overviews').mockResolvedValue(blob)
  }
  const ninja = usePoeninja()
  ninja.queuePricesFetch()
  for (let i = 0; i < 50 && !ninja.updatedAt.value; i++) { await new Promise(resolve => setTimeout(resolve, 20)); await nextTick() }
  for (const m of blob.matchAll(/\{"name":("(?:[^"\\]|\\.)*")(?:,"variant":("(?:[^"\\]|\\.)*"))?/g)) names.add(JSON.stringify([JSON.parse(m[1]), m[2] ? JSON.parse(m[2]) : undefined]))
  const found = [...names].flatMap(n => {
    const [name, variant] = n.startsWith('[') ? JSON.parse(n) : [n]
    return ['ITEM', 'UNIQUE', 'GEM', 'DIVINATION_CARD'].map(ns => ({ q: { ns, name, ...(variant != null ? { variant } : {}) }, row: ninja.findPriceByQuery({ ns, name, variant: variant ?? undefined }), byName: ninja.findRowByName(ns, name), all: ninja.findPricesByName(ns, name).length }))
  }).filter((x, i) => x.row || i % 40 === 0)
  const asked = askedIn(poe2, league)
  save('book', { league, text: blob, now: NOW, asks: asked.map(a => a.i) }, { divine: ninja.xchgRate.value, exalt: ninja.exaltRateRaw.value, found, asks: asked.map(a => a.o) })
}

/** Listings asking in every orb of both games, by the app's own rates: which of them count towards
 * the estimate, a suggested price and an unidentified unique's price. */
function askedIn (poe2: boolean, league: string) {
  // The cases after this one keep their numbers.
  const was = seed
  seed = 7
  setSmallUnitPick(poe2 ? 'ex' : 'chaos')
  const ninja = usePoeninja()
  const tags = [...new Set([...Object.keys(CURRENCY_TAGS), ...Object.keys(POE2_CURRENCY_TAGS), 'mystery'])]
  const orb = (n: number, tag: string, amount: number) => ({ ...listing(n, 1, {}, poe2), isMine: false, priceCurrency: tag, priceAmount: amount })
  const lists = tags.map(tag => [orb(0, tag, 1), orb(1, 'chaos', 3), orb(2, tag, 7)])
  for (let k = 0; k < 300; k++) lists.push(Array.from({ length: int(1, 24) }, (_, i) => orb(i, one(tags), rnd() < 0.5 ? int(1, 5) : price())))
  const out = lists.map((list, k) => {
    // The last ones are of a league whose prices the app doesn't have.
    const at = k < lists.length - 20 ? league : 'Before'
    const { insight, divine, options } = useInsight(shallowRef(list), shallowRef(at))
    const { ceiling, floor, buyout, ...rest } = insight.value
    const asks = asksOf(list, divine.value ?? null, null, null, false, list.length, insight.value.dropped)
    return {
      i: { league: at, listings: list },
      o: {
        insight: { ...rest, ceiling, floor, buyout, dropped: fromMap(insight.value.dropped), prices: fromMap(insight.value.prices) },
        // In another league today's app still turns chaos into divines, by the rate of the league played
        // (format.ts reads it itself). Native has no divine there.
        units: at === league ? list.map(l => yourUnitText(l.priceAmount, l.priceCurrency, options.value)) : null,
        asks: { chaos: asks.chaos, mine: asks.mine, loaded: asks.loaded, cheapest: asks.cheapest },
        // As unid-prices.ts asks for it, of the league played.
        quotes: [1, 3].map(min => quoteFromListings(list, ninja.xchgRate.value ?? 0, min, ninja.exaltRateRaw.value))
      }
    }
  })
  seed = was
  return out
}

function collectRows (v: any, out: any[], type = '') {
  if (Array.isArray(v)) { v.forEach(x => collectRows(x, out, type)); return }
  if (!v || typeof v !== 'object') return
  if (typeof v.name === 'string' && typeof v.chaos === 'number') { out.push({ type: v.type ?? type, ...v }); return }
  for (const [k, x] of Object.entries(v)) collectRows(x, out, typeof v.type === 'string' ? v.type : k)
}

function graph (): Array<number | null> {
  const n = rnd() < 0.05 ? int(0, 6) : 7
  let v = rnd() * 40 - 20
  const jump = rnd() < 0.3 ? int(1, 6) : -1
  const gaps = rnd() < 0.4 ? rnd() : 0
  return Array.from({ length: n }, (_, i) => {
    v += rnd() * 20 - 10
    if (i === jump) v += 10 ** (1 + rnd() * 3.5)
    return i < n - 1 && rnd() < gaps ? null : Number(v.toFixed(2))
  })
}

function trust (poe2: boolean) {
  const cards = ['The Doctor', 'Loyalty', 'Rain of Chaos', 'Nobody']
  for (let k = 0; k < 1500; k++) {
    const r = rates(poe2)
    const chaos = price()
    const g = graph()
    const days = one([7, 7, 7, 1, 2, 4])
    const category = one([undefined, 'currency', 'cards', 'gear', 'other'] as const)
    const history = rnd() < 0.5 ? undefined : Array.from({ length: 14 }, () => rnd() < 0.3 ? null : Number((chaos / one([1, 1, 1.4, 8, 90])).toPrecision(4)))
    const vol = poe2 && rnd() < 0.5 ? rnd() * 0.1 : undefined
    const est = poe2 && rnd() < 0.05 ? one(['day1', 'tier'] as const) : undefined
    const text = (c: number) => formatPrice(c, r.divine)
    const doubt = ninjaDoubt({ chaos, graph: g, days, history, category, vol, est })
    const held = heldPrice(chaos, g, days, category)
    const card = one(cards)
    const deck = one([null, 1, 3])
    const over = withDropRate(chaos, held, cardChance(card), deck)
    save('trust', { rates: r, row: { name: 'X', chaos, graph: g, vol, est }, days, category, history, card, deck }, {
      doubt, text: doubt && doubtText(doubt, text).replace(/from \w+'s tier/, "from the reference filter's tier"), held, over, overText: over && heldText(over, text), step: savedStep(chaos, g[5] ?? undefined, g[0] ?? undefined) ?? null
    })
  }
  for (let k = 0; k < 60; k++) {
    const rows = Array.from({ length: int(0, 12) }, () => ({ date: new Date(NOW - int(0, 18) * DAY).toISOString().slice(0, 10), chaos: price() }))
    save('daily', rows, dailySeries(rows, '2026-12-21') ?? null)
  }
}

function units (poe2: boolean) {
  for (let k = 0; k < 1500; k++) {
    const r = rates(poe2)
    const chaos = one([price(), price(), (r.divine ?? 100) * one([0.995, 1, 1.05, 0.1]), 0])
    const own = one([null, 'divine', 'chaos', 'exalted'] as const)
    const ex = exaltChaos.value
    const at = one([null, NOW - int(0, 100) * 60_000, NOW - int(1, 80) * HOUR])
    const loading = rnd() < 0.5
    const hi = chaos * (1 + rnd() * 5)
    const spread = identifiedSpread(Array.from({ length: int(0, 7) }, () => ({ chaos: price() })))
    save('units', { rates: r, chaos, own, at, loading, now: NOW, hi, spread }, {
      price: ninjaPrice(chaos, r.divine, own === 'divine', cheapUnit(), ex),
      total: ninjaTotal(chaos, r.divine, ex),
      rates: ninjaRates(chaos, r.divine, own, r.exalt),
      age: dataAge(r.divine, at, NOW, loading, ex),
      div: divRateView({ game: poe2 ? 'poe2' : 'poe1', unit: r.pick, divine: r.divine, exalt: r.exalt }),
      text: formatPrice(chaos, r.divine),
      round: [displayRounding(chaos), displayRounding(chaos, true)],
      point: pointReadout({ ts: NOW, chaos }, 'week', r.divine, r.exalt).prices,
      range: rangeText(chaos, hi, r.divine, v => rangeNum(v), ex),
      read: spread && unidRead(chaos, spread)
    })
  }
}
/** The instant card's own rounding, which it doesn't export. */
function rangeNum (v: number): string {
  if (Math.round(v) >= 1000) return Math.round(v).toLocaleString('en-US')
  if (v >= 100) return String(Math.round(v))
  if (v >= 10) return String(Number(v.toFixed(1)))
  return String(Number(v.toPrecision(2)))
}

function history (game: Game) {
  const poe2 = game === 'poe2'
  const files = [...fs.readdirSync(path.join(FIXTURES, 'ninja-history')).map(f => `ninja-history/${f}`)]
    .filter(f => f.includes('/poe2-') === poe2)
  const orbDays = new Map(Array.from({ length: 400 }, (_, i) => [new Date(NOW - i * DAY).toISOString().slice(0, 10), 100 + i % 37] as [string, number]))
  const start = Date.UTC(2026, 10, 13, 19)
  for (const f of files) {
    const body = json(f)
    for (const how of [{}, { now: NOW }, { now: NOW, days: true }, ...(poe2 ? [{ inDivines: true }, { inDivines: true, days: true }] : [])] as Array<{ now?: number, days?: boolean, inDivines?: boolean }>) {
      const points = ninjaDetailsPoints(body, { game, now: how.now, inDivines: how.inDivines, ...(how.days ? { divineByDate: orbDays, pairByDate: orbDays } : {}) })
      const last = { league: 'Allflame', start: Date.UTC(2026, 6, 24, 18), thisStart: start }
      const moved = alignLastLeague(points, last as any, NOW)
      const mine = ninjaWeek(points[0]?.chaos ?? 5, graph(), NOW)
      save('details', { file: f, how, days: how.days ? Object.fromEntries(orbDays) : null, last, mine }, {
        pair: busiestPair(body, game),
        points,
        moved,
        extend: sameDayExtend(moved?.points, mine)
      })
    }
  }
  for (let k = 0; k < 200; k++) {
    const g = graph()
    const chaos = price()
    const rows = Array.from({ length: int(0, 9) }, () => { const ts = NOW - Math.floor(rnd() * 8 * DAY); return { ts, chaos: price(), date: new Date(ts).toISOString().slice(0, 10) } })
    const today = rnd() < 0.8 ? { ts: NOW, chaos } : null
    const week = ninjaWeek(chaos, g, NOW)
    const age = rnd() * 12 * DAY
    const can = RANGE_ORDER.filter(() => rnd() < 0.5)
    save('series', { graph: g, chaos, rows: rows.map(({ ts, chaos }) => ({ ts, chaos })), today, age, can }, {
      week, three: lastDays(week, 3, NOW), change: seriesChange(week), league: leagueSeries(rows, today), range: rangeForLeagueAge(NOW - age, NOW), opening: openingRange(rangeForLeagueAge(NOW - age, NOW), can)
    })
  }
  const types = poe2
    ? ['Currency', 'UniqueArmour', 'UniqueArmours', 'UniqueJewel', 'Runes', 'Breach', 'Abyss', 'Fragments', 'Ritual', 'Verisium']
    : ['Currency', 'UniqueArmour', 'SkillGem', 'Beast', 'Scarab', 'Fragment', 'Essence', 'Runes', 'BlightedMap', 'DivinationCard']
  for (const type of types) {
    save('detailsUrls', type, detailsUrls('Hardcore Covens', type, "maven's-orb", game, POE2_EXCHANGE_TYPES))
  }
  const names = ['Covens', 'Hardcore Covens', 'Allflame', 'Keepers', 'Standard', 'Hardcore', 'SSF Covens', 'My League (PL123)', 'Next Thing', 'Hardcore Next Thing', 'Conquerors of Wraeclast', 'HC Conquerors of Wraeclast', 'Forbidden Rites', 'Runes of Aldur']
  for (const name of names) {
    for (const at of [null, start, Date.UTC(2027, 3, 1)]) save('lastLeague', { name, at }, poe2 ? lastLeagueOf(name, at, POE2_LEAGUES, 'HC ') : lastLeagueOf(name, at))
  }
}

function requests (game: Game) {
  const poe2 = game === 'poe2'
  for (const kind of ['search', 'exchange'] as const) {
    for (const league of ['Covens', 'Hardcore Covens', 'My League (PL1)']) save('paths', { kind, league }, [tradeApiPath(kind, league), tradeSitePath(kind, league)])
  }
  if (!poe2) return
  for (const [name, bodies] of Object.entries(json('trade-queries.json') as Record<string, Record<string, unknown>>)) {
    for (const [how, query] of Object.entries(bodies)) save('toPoe2', { name, how, body: { query, sort: { price: 'asc' } } }, toPoe2Request({ query, sort: { price: 'asc' } } as any))
  }
}

export { feedDays, parseDenseChunks, isPoe2Data }
