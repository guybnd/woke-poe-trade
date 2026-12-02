// PoE 1's stats.ndjson is refreshed by our own script from the game's stat
// descriptions and the trade site's stat list (scripts/refresh-poe1-stats.mjs,
// WOKEPOET-890), no longer merged from Awakened PoE Trade's file. Every real
// PoE 1 copy in testing/fixtures/items* must read the same as it did on the
// data before: same base, same mods, same trade search. The snapshot
// (testing/fixtures/poe1-parity/parse.json) was taken on the old data; a data
// refresh that changes how an item reads fails here.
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
// words, or a hash clash in the matcher index, would take it from the old one.
describe('PoE 1 data refresh: every wording reads its own stat', () => {
  it('each matcher finds a stat that has it, and the same one as on the shipped data', async () => {
    await Data.init('en')
    const shipped = fs.readFileSync(path.join(DATA, 'stats.ndjson'), 'utf8')
    const before = new Map<string, string | undefined>()
    const strings = (text: string) => text.split(/\r?\n/).filter(Boolean)
      .flatMap(l => { const o = JSON.parse(l); return (o.stats ?? [o]) as Array<{ matchers: Array<{ string: string, advanced?: string }> }> })
      .flatMap(s => s.matchers.flatMap(m => m.advanced ? [m.string, m.advanced] : [m.string]))
    for (const s of strings(shipped)) before.set(s, Data.STAT_BY_MATCH_STR(s)?.stat.ref)
    const file = process.env.WOKE_PARITY_STATS
    if (file) Data.useLiveData('en', fs.readFileSync(path.join(DATA, 'items.ndjson'), 'utf8'), fs.readFileSync(file, 'utf8'))
    const problems: string[] = []
    for (const s of new Set(strings(file ? fs.readFileSync(file, 'utf8') : shipped))) {
      const got = Data.STAT_BY_MATCH_STR(s)
      if (before.has(s) && got?.stat.ref !== before.get(s)) problems.push(`"${s}": ${before.get(s)} -> ${got?.stat.ref}`)
      else if (!before.has(s) && !got) problems.push(`"${s}": new wording finds nothing`)
    }
    // A wording two lines share on purpose (a group the reader picks from) finds nothing alone.
    const unread = [...before].filter(([, ref]) => ref === undefined).length
    expect(problems).toEqual([])
    expect(unread).toBeLessThan(200)
  })
})
