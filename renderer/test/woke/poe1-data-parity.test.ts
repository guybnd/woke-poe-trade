// PoE 1's stats.ndjson is refreshed by our own script from the game's stat
// descriptions and the trade site's stat list (scripts/refresh-poe1-stats.mjs,
// WOKEPOET-890), no longer merged from Awakened PoE Trade's file. Every real
// PoE 1 copy in testing/fixtures/items* must read the same as it did on the
// data before: same base, same mods, same trade search. The snapshot
// (testing/fixtures/poe1-parity/parse.json) was taken on the data before the
// first refresh; a later refresh that changes how an item reads fails here.
//
// A refresh that rightly changes a read (a new league's wording): look at the
// diff, then rewrite the snapshot with WOKE_WRITE_PARITY=1 and say why in the PR.
// WOKE_PARITY_STATS=<file> reads another stats.ndjson (to try a refresh before
// writing it to public/data).
import fs from 'fs'
import path from 'path'
import { describe, it, expect, beforeAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { FIXTURES, fixture, fixtureFiles, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import type { ParsedItem } from '@/parser'
import { createPresets } from '@/web/price-check/filters/create-presets'
import type { ItemFilters, StatFilter } from '@/web/price-check/filters/interfaces'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
/* eslint-enable import-x/first */

const SNAPSHOT = path.join(FIXTURES, 'poe1-parity/parse.json')
const DATA = path.join(__dirname, '../../public/data/en')
const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }
const DIRS = ['items', 'items-new-league']

function summary (item: ParsedItem) {
  const { presets } = createPresets(item, OPTS)
  return {
    item: { namespace: item.info.namespace, name: item.info.name, refName: item.info.refName, tradeTag: item.info.tradeTag ?? null },
    category: item.category ?? null,
    rarity: item.rarity ?? null,
    itemLevel: item.itemLevel ?? null,
    mapTier: item.mapTier ?? null,
    mods: item.statsByType.map(s => ({
      ref: s.stat.ref,
      type: s.type,
      trade: s.stat.trade.ids,
      values: s.sources.map(x => x.contributes?.value ?? null)
    })),
    unknown: item.unknownModifiers.map(u => u.text),
    // Every preset, every mod filter ticked: the searches the price check can send.
    searches: presets.map(p => {
      const stats = (p.stats as StatFilter[]).map(s => ({ ...s, disabled: false }))
      return createTradeRequest(p.filters as ItemFilters, stats)
    })
  }
}

describe('PoE 1 data refresh: real items read as before', () => {
  const now: Record<string, unknown> = {}
  beforeAll(async () => {
    await Data.init('en')
    if (process.env.WOKE_PARITY_STATS) {
      Data.useLiveData('en', fs.readFileSync(path.join(DATA, 'items.ndjson'), 'utf8'), fs.readFileSync(process.env.WOKE_PARITY_STATS, 'utf8'))
    }
    for (const dir of DIRS) {
      for (const f of fixtureFiles(dir, '.txt')) {
        // A copy the reader can't read stays unreadable (its error is the snapshot).
        let read: unknown
        try { read = summary(parseItem(fixture(`${dir}/${f}`))) } catch (e) { read = { error: String(e) } }
        now[`${dir}/${f}`] = JSON.parse(JSON.stringify(read))
      }
    }
    if (process.env.WOKE_PARITY_OUT) fs.writeFileSync(process.env.WOKE_PARITY_OUT, JSON.stringify(now, null, 1) + '\n')
    if (process.env.WOKE_WRITE_PARITY) {
      fs.mkdirSync(path.dirname(SNAPSHOT), { recursive: true })
      fs.writeFileSync(SNAPSHOT, JSON.stringify(now, null, 1) + '\n')
    }
  })

  it('reads every copy the way the snapshot does', () => {
    const before = JSON.parse(fs.readFileSync(SNAPSHOT, 'utf8')) as Record<string, unknown>
    expect(Object.keys(now).sort()).toEqual(Object.keys(before).sort())
    for (const f of Object.keys(before)) expect(now[f], f).toEqual(before[f])
  })
})

// Every wording in the file must find its own line: a new line with the same
// The file before the first refresh (testing/fixtures/poe1-parity/stats-before.json:
// per ref, its wordings "m" and the trade stats "h" it searched by). A refresh
// only adds: every old wording reads the same line, no line searches by
// another stat than before, and no new wording takes an old one's copies.
describe('PoE 1 data refresh: old wordings and searches stay', () => {
  type Before = Record<string, { m: string[], h: string[] }>
  const before = JSON.parse(fs.readFileSync(path.join(FIXTURES, 'poe1-parity/stats-before.json'), 'utf8')) as Before
  const now = () => fs.readFileSync(process.env.WOKE_PARITY_STATS ?? path.join(DATA, 'stats.ndjson'), 'utf8').split(/\r?\n/).filter(Boolean)
    .flatMap(l => { const o = JSON.parse(l); return (o.stats ?? [o]) as Array<{ ref: string, matchers: Array<{ string: string, advanced?: string }>, trade: { ids: Record<string, string[]> } }> })
  // How the reader sees a wording: numbers as "#" (it tries a copy's numbers
  // as written first, then as "#"), a sign folded in, case aside.
  const key = (s: string) => s.replace(/[+-]?\d+(\.\d+)?/g, '#').replace(/[+-]#/g, '#').toLowerCase()

  it('every old wording finds the line it found before', async () => {
    await Data.init('en')
    if (process.env.WOKE_PARITY_STATS) Data.useLiveData('en', fs.readFileSync(path.join(DATA, 'items.ndjson'), 'utf8'), fs.readFileSync(process.env.WOKE_PARITY_STATS, 'utf8'))
    const problems: string[] = []
    let checked = 0
    for (const [ref, { m }] of Object.entries(before)) {
      for (const s of m) {
        const got = Data.STAT_BY_MATCH_STR(s)
        if (!got) continue // a wording two lines share (a group) finds nothing alone, as before
        checked++
        if (got.stat.ref !== ref && !before[got.stat.ref]?.m.includes(s)) problems.push(`"${s}": ${ref} -> ${got.stat.ref}`)
      }
    }
    expect(problems).toEqual([])
    expect(checked).toBeGreaterThan(14000)
  })

  it('no line searches by a stat it did not search by before', () => {
    const problems: string[] = []
    for (const s of now()) {
      const old = before[s.ref]
      if (!old) continue
      for (const id of Object.values(s.trade.ids).flat()) {
        const h = id.split('.').slice(1).join('.')
        if (!old.h.includes(h)) problems.push(`${s.ref}: ${id}`)
      }
    }
    expect(problems).toEqual([])
  })

  it('no new wording reads a copy an old one read ("Pierce 2" before "Pierce #")', () => {
    // The reader tries the copy's own numbers first: a new wording with fewer
    // "#" than an old one of the same shape is read first and takes its copies.
    // One with more only reads numbers the old one never did.
    const holes = (s: string) => (s.match(/#/g) ?? []).length
    const old = new Map<string, { ref: string, holes: number }>()
    for (const [ref, { m }] of Object.entries(before)) {
      for (const s of m) { const o = old.get(key(s)); if (!o || holes(s) > o.holes) old.set(key(s), { ref, holes: holes(s) }) }
    }
    const oldStrings = new Set(Object.values(before).flatMap(e => e.m))
    const problems: string[] = []
    for (const s of now()) {
      for (const m of s.matchers) {
        if (oldStrings.has(m.string)) continue
        const was = old.get(key(m.string))
        // On its own line too: "Gain Unholy Might on Block for 3 seconds" (value
        // 100) would read a 3-second copy as 100.
        if (was && (was.ref !== s.ref ? holes(m.string) <= was.holes : holes(m.string) < was.holes)) problems.push(`"${m.string}" (${s.ref}) reads ${was.ref}'s copies`)
      }
    }
    expect(problems).toEqual([])
  })
})
