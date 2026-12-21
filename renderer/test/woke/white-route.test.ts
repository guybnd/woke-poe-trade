// Guy's pick C1 (2026-12-21): on a magic or rare item, the rarity chip's Normal
// step prices its base as a white (mods off, item level and influence on), and
// stepping on puts the item's own ticks back. PoE 2: poe2/white-route.test.ts.
import { beforeAll, describe, expect, it, vi } from 'vitest'
import { fixture, loadGameData, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { createFilters } from '@/web/price-check/filters/create-item-filters'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { initUiModFilters } from '@/web/price-check/filters/create-stat-filters'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { stepRarityChip, isWhiteRoute } from '@/web/woke/price-insight/white-route'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
/* eslint-enable import-x/first */

const OPTS = { league: 'Standard', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }
const ticked = (stats: ReturnType<typeof initUiModFilters>) => stats.filter((f): f is StatFilter => !f.group && !f.disabled).map(f => f.text)

function setup (file: string) {
  const item = parseItem(fixture(file))
  const filters = createFilters(item, OPTS)
  const stats = initUiModFilters(item, { searchStatRange: 10 })
  return { item, filters, stats }
}

describe('PoE 1: Normal on a rare prices its base as a white', () => {
  beforeAll(loadGameData)

  it('steps Any → Normal (base search) → Magic (own ticks back)', () => {
    const { item, filters, stats } = setup('items/rare-body-armour-es.txt')
    const before = ticked(stats)
    expect(before.length).toBeGreaterThan(0)
    stepRarityChip(item, filters, stats)
    expect(filters.rarity).toEqual({ value: 'normal', disabled: false })
    expect(isWhiteRoute(filters)).toBe(true)
    expect(ticked(stats)).toEqual([])
    expect(filters.itemLevel?.disabled).toBe(false)
    expect(filters.searchRelaxed?.disabled ?? true).toBe(true)
    const q = createTradeRequest(filters, stats).query
    expect(q.filters.type_filters?.filters.rarity?.option).toBe('normal')
    expect(q.filters.misc_filters?.filters.ilvl?.min).toBe(86)

    stepRarityChip(item, filters, stats)
    expect(filters.rarity).toEqual({ value: 'magic', disabled: false })
    expect(isWhiteRoute(filters)).toBe(false)
    expect(ticked(stats)).toEqual(before)
  })

  it('keeps your own edits made on Normal', () => {
    const { item, filters, stats } = setup('items/rare-body-armour-es.txt')
    stepRarityChip(item, filters, stats)
    const life = stats.find((f): f is StatFilter => !f.group && /maximum Life/.test(f.text))!
    life.disabled = false
    stepRarityChip(item, filters, stats)
    expect(filters.rarity?.value).toBe('magic')
    expect(ticked(stats)).toEqual([life.text])
  })

  it('a white item only changes its rarity', () => {
    const item = parseItem(fixture('items/normal-glorious-plate.txt'))
    const { presets, active } = createPresets(item, OPTS)
    const { filters, stats } = presets.find(p => p.id === active)!
    const ilvl = filters.itemLevel?.disabled
    stepRarityChip(item, filters, stats)
    expect(filters.rarity?.value).toBe('magic')
    expect(isWhiteRoute(filters)).toBe(false)
    expect(filters.itemLevel?.disabled).toBe(ilvl)
  })

  it('a second lap after the Base button still gets the item\'s own ticks back', async () => {
    const { applyBasePreset } = await import('@/web/woke/price-insight/base-preset')
    const { item, filters, stats } = setup('items/rare-body-armour-es.txt')
    const before = ticked(stats)
    stepRarityChip(item, filters, stats) // Normal
    applyBasePreset(item, filters, stats) // the poe.ninja chip's Base step: rarity Any
    expect(filters.rarity?.value).toBe('nonunique')
    stepRarityChip(item, filters, stats) // Normal again
    expect(filters.rarity?.value).toBe('normal')
    stepRarityChip(item, filters, stats) // Magic
    expect(ticked(stats)).toEqual(before)
  })

  it('a rare jewel only changes its rarity (no Base step)', () => {
    const { item, filters, stats } = setup('items/rare-jewel-cobalt.txt')
    const before = ticked(stats)
    stepRarityChip(item, filters, stats)
    expect(filters.rarity?.value).toBe('normal')
    expect(ticked(stats)).toEqual(before)
  })

  it('a fractured rare: Normal unticks the fractured mod and the fractured filter, Magic puts both back', () => {
    const { item, filters, stats } = setup('items/rare-ring-fractured.txt')
    const before = ticked(stats)
    const fractured = filters.fractured && { ...filters.fractured }
    stepRarityChip(item, filters, stats)
    expect(ticked(stats)).toEqual([])
    expect(filters.fractured).toBeUndefined()
    const q = createTradeRequest(filters, stats).query
    expect(q.filters.misc_filters?.filters.fractured_item).toBeUndefined()
    stepRarityChip(item, filters, stats)
    expect(ticked(stats)).toEqual(before)
    expect(filters.fractured).toEqual(fractured)
  })

  it('an edit on Normal keeps your ticks, but Magic still asks for a fractured item', () => {
    const { item, filters, stats } = setup('items/rare-ring-fractured.txt')
    const fractured = filters.fractured && { ...filters.fractured }
    stepRarityChip(item, filters, stats)
    const row = stats.find((f): f is StatFilter => !f.group && /to Fire Resistance/.test(f.text))!
    row.disabled = false
    stepRarityChip(item, filters, stats)
    expect(ticked(stats)).toEqual([row.text])
    expect(filters.fractured).toEqual(fractured)
  })
})
