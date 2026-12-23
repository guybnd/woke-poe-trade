// Prefix and suffix mistakes in the price check's side rows (affix audit, Dec 21):
// - a property row (Armour: #, Attacks per Second) isn't a prefix or suffix, even
//   when explicit mods add to it;
// - "Remove from item" works on mods, not rows: a total of several mods can't be
//   removed, a hybrid's rows go together and free one slot;
// - PoE 1's crafted mod already counts as an open slot, so it isn't removed again;
// - a corrupted or mirrored item can't lose a mod, and its heading never reads 3/2.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../helpers/game-data'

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
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
import { POE2_PRICE_ROWS } from '@/web/price-check/filters/poe2/rows'
import { type StatFilter } from '@/web/price-check/filters/interfaces'
import { isEmptyRow, removedModCount, sideOf } from '@/web/price-check/filters/affix-sides'
import { affixSlots } from '@/web/price-check/filters/create-stat-filters'
import { removableSide, removeMod, restoreMod } from '@/web/woke/price-insight/remove-mod'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false }

function load (text: string) {
  const item = parseItem(text)
  const out = createPresets(item, OPTS)
  const active = out.presets.find(p => p.id === out.active)!
  const rows = active.stats.filter((f): f is StatFilter => !f.group)
  const row = (text: string) => {
    const r = rows.find(r => r.text.trim() === text)
    if (!r) throw new Error(`no row "${text}" in ${rows.map(r => r.text).join(' | ')}`)
    return r
  }
  const empty = (side: 'prefix' | 'suffix') => active.stats.find((s): s is StatFilter => isEmptyRow(s) && sideOf(s) === side)
  return { item, active, rows, row, empty }
}

function withoutBlock (text: string, header: RegExp) {
  const lines = text.split(/\r?\n/)
  const at = lines.findIndex(l => header.test(l))
  let end = at + 1
  while (end < lines.length && !lines[end].startsWith('{') && lines[end] !== '--------') end++
  lines.splice(at, end - at)
  return lines.join('\n')
}

describe('PoE 1: side rows', () => {
  beforeAll(async () => {
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it('a property row isn\'t a prefix, though explicit mods add to it', () => {
    const { item, row } = load(fixture('items/rare-body-armour-es.txt'))
    const es = row('Energy Shield: #')
    expect(es.sources.some(s => s.modifier.info.generation === 'prefix')).toBe(true)
    expect(sideOf(es)).toBeNull()
    expect(removableSide(es, item)).toBeNull()
    expect(sideOf(row('+# total maximum Life'))).toBe('prefix')
  })

  it('a total of two suffixes can\'t be removed; a total of one can', () => {
    const { item, row } = load(fixture('items/rare-body-armour-es.txt'))
    const total = row('+#% total Elemental Resistance')
    expect(sideOf(total)).toBe('suffix')
    expect(removableSide(total, item)).toBeNull()
    expect(removableSide(row('+# total maximum Life'), item)).toBe('prefix')
  })

  it('a hybrid\'s two rows go off together and free one prefix', () => {
    const { item, active, row, empty } = load(fixture('items/rare-body-armour-ar-ev.txt'))
    const armour = row('# to Armour')
    const evasion = row('# to Evasion Rating')
    expect(armour.sources[0].modifier).toBe(evasion.sources[0].modifier)
    const wasOff = armour.disabled
    removeMod(armour, active.stats, item)
    expect(evasion).toMatchObject({ removedMod: true, disabled: true })
    expect(removedModCount(active.stats, 'prefix')).toBe(1)
    expect(empty('prefix')).toMatchObject({ disabled: false, roll: { min: 1 } })
    expect(removableSide(evasion, item)).toBe('prefix')
    restoreMod(evasion, active.stats, item)
    expect(armour.removedMod).toBeFalsy()
    expect(armour.disabled).toBe(wasOff)
    expect(removedModCount(active.stats, 'prefix')).toBe(0)
  })

  it('a crafted prefix already counts as open: it isn\'t removed a second time', () => {
    const text = fixture('items/rare-ring.txt').replace('{ Prefix Modifier "Rotund" (Tier: 3) — Life }', '{ Master Crafted Prefix Modifier "Upgraded" (Rank: 1) — Life }')
    const { item, active, row, empty } = load(text)
    expect(affixSlots(item)!.prefix).toEqual({ used: 2, max: 3, open: 2 })
    const life = row('+# total maximum Life')
    expect(life.sources[0].modifier.info.type).toBe('crafted')
    expect(removableSide(life, item)).toBeNull()
    removeMod(life, active.stats, item)
    expect(life.removedMod).toBeFalsy()
    expect(empty('prefix')!.roll!.default.max).toBe(2)
  })

  it('a corrupted rare can\'t lose a mod', () => {
    const { item, row } = load(fixture('items/rare-ring.txt') + '--------\nCorrupted\n')
    expect(item.isCorrupted).toBe(true)
    expect(removableSide(row('+# total maximum Life'), item)).toBeNull()
  })
})

describe('PoE 2: side rows', () => {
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

  it('Armour, Attacks per Second and Critical Hit Chance aren\'t prefixes or suffixes', () => {
    const armour = load(fixture('poe2/ArmourHighValueRareItem.txt'))
    expect(sideOf(armour.row('Armour: #'))).toBeNull()
    expect(removableSide(armour.row('Armour: #'), armour.item)).toBeNull()
    const crossbow = load(fixture('poe2/BowThreeAugments.txt'))
    expect(sideOf(crossbow.row('Attacks per Second: #'))).toBeNull()
    expect(sideOf(crossbow.row('Critical Hit Chance: #%'))).toBeNull()
    expect(sideOf(crossbow.row('#% increased Attack Speed'))).toBe('suffix')
  })

  it('a total of three resistance suffixes can\'t be removed; the life prefix can', () => {
    const { item, row } = load(fixture('poe2/RareRingResLife.txt'))
    expect(row('#% total Elemental Resistance').sources).toHaveLength(3)
    expect(removableSide(row('#% total Elemental Resistance'), item)).toBeNull()
    expect(removableSide(row('+# total maximum Life'), item)).toBe('prefix')
  })

  it('a hybrid\'s two rows go off together and free one prefix', () => {
    let text = fixture('poe2/ArmourHighValueRareItem.txt')
    text = withoutBlock(text, /"Impenetrable"/)
    text = withoutBlock(text, /"Unmoving"/)
    const { item, active, row, empty } = load(text)
    const flat = row('# to Armour')
    const pct = row('#% increased Armour')
    expect(flat.sources[0].modifier).toBe(pct.sources[0].modifier)
    removeMod(pct, active.stats, item)
    expect(flat).toMatchObject({ removedMod: true, disabled: true })
    expect(removedModCount(active.stats, 'prefix')).toBe(1)
    // One prefix was open; one more now.
    expect(empty('prefix')).toMatchObject({ disabled: false, roll: { min: 1, default: { max: 3 } } })
    restoreMod(flat, active.stats, item)
    expect(pct.removedMod).toBeFalsy()
    expect(empty('prefix')).toMatchObject({ disabled: true, roll: { default: { max: 2 } } })
  })

  it('an essence\'s crafted suffix fills its slot, so it can be removed', () => {
    const { item, rows } = load(fixture('poe2/RareStaffSanctified.txt'))
    const crafted = rows.find(r => r.sources.length === 1 && r.sources[0].modifier.info.origin === 'crafted')!
    expect(removableSide(crafted, item)).toBe('suffix')
  })

  it('a corrupted tablet with three prefixes reads 3/3, and nothing can be removed', () => {
    const { item, rows } = load(fixture('poe2/TabletCorruptedFiveMods.txt'))
    expect(affixSlots(item)).toEqual({ prefix: { used: 3, max: 3, open: 0 }, suffix: { used: 2, max: 2, open: 0 } })
    expect(rows.filter(r => removableSide(r, item))).toEqual([])
  })
})
