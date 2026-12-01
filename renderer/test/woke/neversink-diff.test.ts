// NeverSink's latest PoE 1 filter against ours (Guy 2026-12-01, WOKEPOET-857):
// the weekly job's report, and a small check of how it sorts items. The
// report only runs when the job sets NS_DIFF_OUT (see
// .github/workflows/neversink-diff.yml); a normal test run checks the sorting
// on two tiny filters and is done.
//
//   NS_DIFF_FILTER  his filter file (required for the report)
//   NS_DIFF_LEVEL   its strictness, e.g. 1-REGULAR (default)
//   NS_DIFF_NINJA   poe.ninja's dense overviews for the league (optional)
//   NS_DIFF_LEAGUE  that league's name, for the report
//   NS_DIFF_OUT     where the Markdown report goes
import fs from 'node:fs'
import path from 'node:path'
import { describe, it, expect } from 'vitest'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { settleDoc } from '@/web/woke/loot-filter/match'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { diffFilters, diffReport } from '../helpers/neversink-diff'
import type { GroundItem } from '../helpers/every-item'
import type { GemLine } from '@/web/woke/loot-filter/gem-classes'

const ground = (name: string, cls: string): GroundItem => ({
  item: { name, kind: 'Currency', baseType: name, itemClass: cls, gear: false, w: 1, h: 1 },
  facts: { name, baseType: name, itemClass: cls, rarity: 'Normal', areaLevel: 83, stackSize: 1, influences: [], explicitModNames: [] } as unknown as ItemFacts,
  label: name
})

describe('NeverSink against ours', () => {
  it('lists what one filter makes loud and the other hides, nothing else', () => {
    const ns = parseFilter([
      'Show # $type->currency $tier->t1', '\tBaseType == "Divine Orb" "Mirror Shard"', '\tPlayAlertSound 1 300', '',
      'Show # $type->currency $tier->t5', '\tBaseType == "Chaos Orb"', '\tSetFontSize 30', '',
      'Hide # $type->currency $tier->hide', '\tBaseType == "Orb of Alchemy"', ''
    ].join('\n'))
    const ours = parseFilter([
      'Hide # $type->woke->loot $tier->x', '\tBaseType == "Mirror Shard"', '',
      'Show # $type->woke->loot $tier->y', '\tBaseType == "Divine Orb" "Orb of Alchemy"', '\tPlayEffect Red', '',
      'Show # $type->woke->loot $tier->z', '\tBaseType == "Chaos Orb"', ''
    ].join('\n'))
    const items = ['Divine Orb', 'Mirror Shard', 'Chaos Orb', 'Orb of Alchemy'].map(n => ground(n, 'Stackable Currency'))
    const d = diffFilters(ns, ours, items)
    expect(d.nsLoudWeHide.map(r => [r.label, r.ns, r.ours])).toEqual([['Mirror Shard', 'currency/t1', 'woke->loot/x']])
    expect(d.weLoudNsHides.map(r => [r.label, r.ns, r.ours])).toEqual([['Orb of Alchemy', 'currency/hide', 'woke->loot/y']])
    const md = diffReport(d, { version: '8.21.2', level: '1-REGULAR', league: null, areaLevel: 83 })
    expect(md).toMatch(/NeverSink makes loud, we hide \(1\)/)
    expect(md).toMatch(/nothing here changes our filter/)
  })

  it.runIf(!!process.env.NS_DIFF_OUT)('writes the weekly report', async () => {
    const { loadGameData } = await import('../helpers/game-data')
    const { loadOwnTables } = await import('@/web/woke/loot-filter/own-lists')
    const { ownFilter, basicLookup } = await import('../helpers/own-filter')
    const { everyItem } = await import('../helpers/every-item')
    await loadGameData()
    await loadOwnTables()
    const level = process.env.NS_DIFF_LEVEL || '1-REGULAR'
    const ns = parseFilter(fs.readFileSync(process.env.NS_DIFF_FILTER!, 'utf8'))
    // Divination cards' set sizes and folds, read from the tooltip data as
    // card-facts.ts reads them (its loader needs a window).
    const { cardCategoryOf } = await import('@/web/woke/loot-filter/card-classes')
    const tips = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../public/data/tips/items.json'), 'utf8')) as Record<string, { n?: number, d?: string }>
    const cards = new Map(Object.entries(tips).filter(([, t]) => t?.n && t.d).map(([name, t]) => [name, { stack: t.n!, cat: cardCategoryOf(t.d!.split('\n')) }]))
    expect(cards.size).toBeGreaterThan(300)
    let prices = { lookup: basicLookup, gems: null as GemLine[] | null }
    const league = process.env.NS_DIFF_NINJA ? (process.env.NS_DIFF_LEAGUE || '?') : null
    if (process.env.NS_DIFF_NINJA) {
      const { ninjaPrices } = await import('../helpers/ninja-lookup')
      prices = ninjaPrices(fs.readFileSync(process.env.NS_DIFF_NINJA, 'utf8'))
    }
    const areaLevel = 83
    const { items } = everyItem(areaLevel)
    const d = diffFilters(settleDoc(ns), ownFilter(level, prices.lookup, { cards, gems: prices.gems }), items)
    fs.writeFileSync(process.env.NS_DIFF_OUT!, diffReport(d, { version: ns.version ?? '?', level, league, areaLevel }))
    expect(d.checked).toBeGreaterThan(3000)
  }, 120000)
})
