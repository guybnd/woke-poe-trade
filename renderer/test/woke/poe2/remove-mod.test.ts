// Right-click "Remove from item" (Guy, 2026-12-17): search as if a mod weren't on
// the item. Its row goes off and struck, its side counts one fewer, and the side's
// open-affix row is ticked one higher per removed mod; putting it back undoes it.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { toPoe2Request } from '@/web/price-check/trade/poe2-trade'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import { type StatFilter } from '@/web/price-check/filters/interfaces'
import { isEmptyRow, sideOf } from '@/web/price-check/filters/affix-sides'
import { removableSide, removeMenu, removeMod, restoreMod } from '@/web/woke/price-insight/remove-mod'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

function load (text: string) {
  const item = parseItem(text)
  const out = createPresets(item, OPTS)
  const active = out.presets.find(p => p.id === out.active)!
  const rows = active.stats.filter((f): f is StatFilter => !f.group)
  const empty = (side: 'prefix' | 'suffix') => active.stats.find((s): s is StatFilter => isEmptyRow(s) && sideOf(s) === side)
  const mod = (side: 'prefix' | 'suffix') => rows.find(r => removableSide(r, item) === side)!
  return { item, active, empty, mod }
}

describe('PoE 2: Remove from item', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
    usePoe2PriceRows(POE2_PRICE_ROWS)
  })
  afterAll(async () => {
    usePoe2PriceRows(null)
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it('a full rare: removing a prefix adds a ticked "1 Empty Prefix", searched; putting it back takes it away', () => {
    const { item, active, empty, mod } = load(fixture('poe2/HighDamageRareItem.txt'))
    expect(empty('prefix')).toBeUndefined()
    const life = mod('prefix')
    const wasOff = life.disabled
    expect(removeMenu(life, active.stats, item).map(m => [m.label, 'note' in m ? m.note : undefined])).toEqual([['Remove from item', 'empty prefix']])
    removeMod(life, active.stats, item)
    expect(life).toMatchObject({ removedMod: true, disabled: true })
    expect(empty('prefix')).toMatchObject({ text: '1 Empty Prefix', disabled: false, roll: { min: 1 } })
    const sent = toPoe2Request(createTradeRequest(active.filters, active.stats)).query.stats.flatMap(g => g.filters)
    expect(sent.find(f => f.id === 'pseudo.pseudo_number_of_empty_prefix_mods')).toMatchObject({ value: { min: 1 }, disabled: false })
    expect(removeMenu(life, active.stats, item).map(m => m.label)).toEqual(['Put back on the item'])
    restoreMod(life, active.stats, item)
    expect(life.removedMod).toBeFalsy()
    expect(life.disabled).toBe(wasOff)
    expect(empty('prefix')).toBeUndefined()
  })

  it('two removed on a side search two; an open slot the item had stays as it was after', () => {
    const { item, active, empty, mod } = load(fixture('poe2/RareRingResLife.txt'))
    const had = empty('prefix')!
    expect(had.disabled).toBe(true)
    const a = mod('prefix')
    removeMod(a, active.stats, item)
    expect(had).toMatchObject({ disabled: false, roll: { min: 1, default: { max: 2 } } })
    const b = active.stats.find((s): s is StatFilter => !s.group && s !== a && removableSide(s, item) === 'prefix' && !s.removedMod)
    if (b) {
      removeMod(b, active.stats, item)
      expect(had.roll!.min).toBe(2)
      restoreMod(b, active.stats, item)
    }
    restoreMod(a, active.stats, item)
    expect(had).toMatchObject({ disabled: true, roll: { min: 1, default: { max: 1 } } })
  })
})

describe('PoE 1: Remove from item', () => {
  beforeAll(async () => {
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it('a rare body armour: a suffix removed ticks "1 Empty or Crafted Suffix"', () => {
    const { item, active, empty, mod } = load(fixture('items/rare-body-armour-tiers.txt'))
    const res = mod('suffix')
    removeMod(res, active.stats, item)
    expect(res.disabled).toBe(true)
    expect(empty('suffix')).toMatchObject({ text: '1 Empty or Crafted Suffix', disabled: false })
    restoreMod(res, active.stats, item)
    expect(res.disabled).toBe(false)
  })
})
