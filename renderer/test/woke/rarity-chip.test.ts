// The rarity chip on gear: Any / Normal / Magic / Rare, to hunt white and magic bases.
import { beforeAll, describe, expect, it, vi } from 'vitest'
import { fixture, loadGameData, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { createFilters, hasRarityChip } from '@/web/price-check/filters/create-item-filters'
import { initUiModFilters } from '@/web/price-check/filters/create-stat-filters'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { nextRarity, rarityStep, magicAffixClash, normalModClash } from '@/web/price-check/filters/rarity-chip'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { applyBasePreset } from '@/web/woke/price-insight/base-preset'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
/* eslint-enable import-x/first */

const OPTS = { league: 'Mirage', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }
const rarityOption = (filters: ReturnType<typeof createFilters>) =>
  createTradeRequest(filters, []).query.filters.type_filters?.filters.rarity?.option

describe('Rarity chip', () => {
  beforeAll(loadGameData)

  it('is on rare gear, jewellery and jewels, not on uniques, flasks or maps', () => {
    expect(hasRarityChip(parseItem(fixture('items/rare-body-armour-es.txt')))).toBe(true)
    expect(hasRarityChip(parseItem(fixture('items/rare-ring.txt')))).toBe(true)
    expect(hasRarityChip(parseItem(fixture('items/rare-cluster-large.txt')))).toBe(true)
    expect(hasRarityChip(parseItem(fixture('items/unique-kaoms-heart.txt')))).toBe(false)
    expect(hasRarityChip(parseItem(fixture('items/magic-flask.txt')))).toBe(false)
    expect(hasRarityChip(parseItem(fixture('items/map-rare-t16.txt')))).toBe(false)
  })

  it('steps Any, Normal, Magic, Rare, Any and searches that rarity', () => {
    const filters = createFilters(parseItem(fixture('items/rare-body-armour-es.txt')), OPTS)
    const rarity = filters.rarity!
    expect(rarityStep(rarity)).toBe('nonunique')
    expect(rarityOption(filters)).toBe('nonunique')
    nextRarity(rarity)
    expect(rarityOption(filters)).toBe('normal')
    nextRarity(rarity)
    expect(rarityOption(filters)).toBe('magic')
    nextRarity(rarity)
    expect(rarityOption(filters)).toBe('rare')
    nextRarity(rarity)
    expect(rarityOption(filters)).toBe('nonunique')
  })

  it('reads a turned-off Magic (exact mode) as Any, and steps on to Normal', () => {
    const rarity = { value: 'magic', disabled: true }
    expect(rarityStep(rarity)).toBe('nonunique')
    nextRarity(rarity)
    expect(rarity).toEqual({ value: 'normal', disabled: false })
  })

  it('warns when more than one prefix or suffix is ticked', () => {
    const item = parseItem(fixture('items/rare-body-armour-es.txt'))
    const stats = initUiModFilters(item, { searchStatRange: 10 })
    const rows = stats.filter((f): f is StatFilter => !f.group)
    const pick = (re: RegExp) => rows.find(f => re.test(f.text))!
    for (const row of rows) row.disabled = true
    // Totals summed from several mods (both resistance suffixes) can't be told apart.
    pick(/Elemental Resistance/).disabled = false
    pick(/maximum Life/).disabled = false
    pick(/Chaos Resistance/).disabled = false
    expect(magicAffixClash(stats)).toBeNull()
    pick(/Stun and Block Recovery/).disabled = false
    expect(magicAffixClash(stats)).toMatch(/2 prefixes/)
  })

  it('a white base opens on Normal (Guy pick B): whites priced against whites', () => {
    const item = parseItem(fixture('items/normal-glorious-plate.txt'))
    const { presets, active } = createPresets(item, OPTS)
    const filters = presets.find(p => p.id === active)!.filters
    expect(rarityStep(filters.rarity!)).toBe('normal')
    expect(rarityOption(filters)).toBe('normal')
    // The chip steps on: Magic, Rare, Any, back to Normal.
    nextRarity(filters.rarity!)
    expect(rarityOption(filters)).toBe('magic')
  })

  it('magic and rare items keep their start (magic opens on Magic, rare on Any)', () => {
    expect(rarityOption(createFilters(parseItem(fixture('items/rare-body-armour-es.txt')), OPTS))).toBe('nonunique')
    expect(rarityOption(createFilters(parseItem(fixture('items/rare-body-armour-es.txt')), { ...OPTS, exact: true }))).toBe('nonunique')
  })

  it('the Base step keeps a white base on Normal, a rare goes to Any', () => {
    const white = parseItem(fixture('items/normal-glorious-plate.txt'))
    const wf = createFilters(white, { ...OPTS, exact: true })
    applyBasePreset(white, wf, initUiModFilters(white, { searchStatRange: 10 }))
    expect(rarityOption(wf)).toBe('normal')
    const rare = parseItem(fixture('items/rare-body-armour-es.txt'))
    const rf = createFilters(rare, OPTS)
    nextRarity(rf.rarity!)
    applyBasePreset(rare, rf, initUiModFilters(rare, { searchStatRange: 10 }))
    expect(rarityOption(rf)).toBe('nonunique')
  })

  it('warns on Normal when explicit mods are ticked', () => {
    const item = parseItem(fixture('items/rare-body-armour-es.txt'))
    const stats = initUiModFilters(item, { searchStatRange: 10 })
    const rows = stats.filter((f): f is StatFilter => !f.group)
    for (const row of rows) row.disabled = true
    expect(normalModClash(stats)).toBeNull()
    rows.find(f => /maximum Life/.test(f.text))!.disabled = false
    expect(normalModClash(stats)).toMatch(/1 mod is ticked/)
  })
})

describe('rarity chip icons (Guy, 21 Dec)', () => {
  it('each step has its own orb, with art in each game', async () => {
    const { rarityStepIcon, RARITY_STEPS } = await import('@/web/price-check/filters/rarity-chip')
    const { readFileSync } = await import('fs')
    const poe1 = readFileSync('public/data/en/items.ndjson', 'utf8')
    const poe2 = readFileSync('public/data/poe2/en/items.ndjson', 'utf8')
    expect(RARITY_STEPS.map(s => rarityStepIcon(s.value, false))).toEqual(['Chaos Orb', 'Orb of Scouring', 'Orb of Alteration', 'Orb of Alchemy'])
    expect(RARITY_STEPS.map(s => rarityStepIcon(s.value, true))).toEqual(['Chaos Orb', 'Orb of Annulment', 'Orb of Transmutation', 'Orb of Alchemy'])
    for (const s of RARITY_STEPS) {
      expect(poe1).toContain(`"name":"${rarityStepIcon(s.value, false)}"`)
      expect(poe2).toContain(`"name":"${rarityStepIcon(s.value, true)}"`)
    }
  })
})
