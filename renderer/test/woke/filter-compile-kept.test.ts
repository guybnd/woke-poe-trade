// Gear page perf (2026-12-01): every edit rebuilds the whole filter, and the
// Loot tab's compiles are reused when what goes in is the same (an edit on
// the Gear page). The reused rules must be exactly the fresh ones, and each
// rebuild gets its own copy (later steps change blocks in place).
import fs from 'fs'
import path from 'path'
import { beforeAll, describe, expect, it } from 'vitest'
import { composeFilter } from '@/web/woke/loot-filter/compose'
import type { ComposeInput } from '@/web/woke/loot-filter/compose'
import { DEFAULT_BUILD_RULES } from '@/web/woke/loot-filter/build-rules'
import { defaultPresets, normalizePresets } from '@/web/woke/loot-filter/presets'
import { dropLookup, priceLookup, safetyLookup } from '@/web/woke/loot-filter/economy'
import { loadOwnTables, ownTables } from '@/web/woke/loot-filter/own-lists'
import { loadBaseRanks } from '@/web/woke/loot-filter/base-ranks'
import { gemLinesOf } from '@/web/woke/loot-filter/gem-classes'
import { randomDropsOnBase } from '@/web/woke/loot-filter/random-drops'
import { uniquesOnBase } from '@/web/woke/shared/uniques-on-base'
import { compileCurrencyKept, compiledKeptCount, forgetCompiled } from '@/web/woke/loot-filter/loot-rules'
import { currencyItems } from '@/web/woke/loot-filter/priced-rows'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { parseFilterCopy, serializeFilter } from '@/web/woke/loot-filter/parse'
import { ownBaseText } from '@/web/woke/loot-filter/own-base'
import type { PriceItem } from '@/web/woke/market/types'
import type { TipPack } from '@/web/woke/ui/tooltip/tip-content'
import { neverSink } from '../helpers/neversink'
import { loadGameData } from '../helpers/game-data'

const LEVEL = '4-VERY-STRICT'
const day1 = JSON.parse(fs.readFileSync(path.join(__dirname, '../../src/web/woke/loot-filter/day1-prices.json'), 'utf8')) as { items: Array<[string, string, string, number]> }
const drops = JSON.parse(fs.readFileSync(path.join(__dirname, '../../public/data/tips/drops.json'), 'utf8')) as NonNullable<TipPack['drops']>
const priceItems: PriceItem[] = day1.items.map(([type, name, variant, chaos]) => ({ type, name, variant, chaos }))

beforeAll(async () => {
  await loadGameData()
  await loadOwnTables()
  await loadBaseRanks()
}, 600_000)

function input (): ComposeInput {
  const p = defaultPresets()
  p.currency.on = true
  p.weights.on = true
  const random = randomDropsOnBase(drops)
  return {
    presets: normalizePresets(p),
    rules: [],
    edits: [],
    buildRules: { ...DEFAULT_BUILD_RULES },
    build: null,
    moves: [],
    safetyNet: { on: true, minChaos: 20 },
    prices: { lookup: priceLookup(priceItems, random, 'max'), safety: safetyLookup(priceItems, random), breakdown: null, loot: dropLookup(priceItems, random, null, new Set(), uniquesOnBase), pricedTypes: new Set(priceItems.map(i => i.type)) },
    dustList: null,
    heldBack: () => false,
    stackHeld: () => false,
    gems: gemLinesOf(priceItems),
    own: ownTables.value,
    ownBase: true
  } as ComposeInput
}

describe('the Loot tab compiles kept between rebuilds', () => {
  it('a Gear edit reuses them and the filter comes out as a fresh build', () => {
    const cfg = input()
    const text = neverSink(LEVEL)
    forgetCompiled()
    composeFilter(text, cfg)
    const kept = compiledKeptCount()
    expect(kept).toBeGreaterThan(0)
    // A Gear page edit, then a Loot tab one: both as a fresh build makes them.
    cfg.presets.weights.mult.l6 = cfg.presets.weights.mult.l6 * 2
    const reused = serializeFilter(composeFilter(text, cfg).doc)
    // Nothing new to compile: the same inputs.
    expect(compiledKeptCount()).toBe(kept)
    forgetCompiled()
    expect(reused).toBe(serializeFilter(composeFilter(text, cfg).doc))
    cfg.presets.currency.line = cfg.presets.currency.line * 2
    const changed = serializeFilter(composeFilter(text, cfg).doc)
    forgetCompiled()
    expect(changed).toBe(serializeFilter(composeFilter(text, cfg).doc))
    expect(changed).not.toBe(reused)
  })

  it('hands out a copy each time, kept apart from what later steps change', () => {
    const cfg = defaultCurrency()
    const doc = parseFilterCopy(ownBaseText(LEVEL))
    const items = currencyItems(doc, priceLookup(priceItems, randomDropsOnBase(drops), 'max'), {}, null, null, ownTables.value)
    forgetCompiled()
    const a = compileCurrencyKept(cfg, items)
    const b = compileCurrencyKept(cfg, items)
    expect(b.blocks.length).toBe(a.blocks.length)
    expect(b.blocks.length).toBeGreaterThan(0)
    const was = JSON.stringify(b.blocks)
    // The first call's blocks are the compile's own (they share conditions with
    // the items, as before); a reused copy can be changed freely.
    for (const bl of b.blocks) { bl.conditions.forEach(c => c.values.push('Changed')); bl.actions.length = 0; bl.dirty = false }
    const c = compileCurrencyKept(cfg, items)
    expect(JSON.stringify(c.blocks)).toBe(was)
    expect(c.items).toBe(items)
  })
})
