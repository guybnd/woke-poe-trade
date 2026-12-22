// The rarity chip on gear: Any / Normal / Magic / Rare, to hunt white and magic bases.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, loadGameData, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }),
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {}
}))

/* eslint-disable import-x/first */
import { createFilters, hasRarityChip } from '@/web/price-check/filters/create-item-filters'
import { initUiModFilters } from '@/web/price-check/filters/create-stat-filters'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { nextRarity, rarityStep, rarityStepsFor, magicAffixClash, normalModClash } from '@/web/price-check/filters/rarity-chip'
import { stepRarityChip } from '@/web/woke/price-insight/white-route'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { applyBasePreset } from '@/web/woke/price-insight/base-preset'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { useGameReader } from '@/parser/Parser'
import { usePoe2PriceRows } from '@/web/price-check/filters/poe2-hooks'
/* eslint-enable import-x/first */

const OPTS = { league: 'Mirage', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: false, exact: false }
const rarityOption = (filters: ReturnType<typeof createFilters>) =>
  createTradeRequest(filters, []).query.filters.type_filters?.filters.rarity?.option

describe('Rarity chip', () => {
  beforeAll(loadGameData)

  it('is on rare gear, jewellery, jewels, flasks and maps, not on uniques', () => {
    expect(hasRarityChip(parseItem(fixture('items/rare-body-armour-es.txt')))).toBe(true)
    expect(hasRarityChip(parseItem(fixture('items/rare-ring.txt')))).toBe(true)
    expect(hasRarityChip(parseItem(fixture('items/rare-cluster-large.txt')))).toBe(true)
    expect(hasRarityChip(parseItem(fixture('items/unique-kaoms-heart.txt')))).toBe(false)
    // Guy, 22 Dec: rolled items other than gear get the chip too.
    expect(hasRarityChip(parseItem(fixture('items/magic-flask.txt')))).toBe(true)
    expect(hasRarityChip(parseItem(fixture('items/map-rare-t16.txt')))).toBe(true)
    expect(hasRarityChip(parseItem(fixture('items/unique-mageblood-4-flasks.txt')))).toBe(false)
  })

  it('a flask steps Any, Normal, Magic (flasks are never rare); a map steps to Rare too', () => {
    const flask = parseItem(fixture('items/magic-flask.txt'))
    expect(rarityStepsFor(flask).map(s => s.value)).toEqual(['nonunique', 'normal', 'magic'])
    const filters = createFilters(flask, { ...OPTS, exact: true })
    // A magic flask prices on the exact path, which keeps Any.
    expect(rarityOption(filters)).toBe('nonunique')
    nextRarity(filters.rarity!, rarityStepsFor(flask))
    nextRarity(filters.rarity!, rarityStepsFor(flask))
    expect(rarityOption(filters)).toBe('magic')
    nextRarity(filters.rarity!, rarityStepsFor(flask))
    expect(rarityOption(filters)).toBe('nonunique')
    const map = parseItem(fixture('items/map-rare-t16.txt'))
    expect(rarityStepsFor(map).map(s => s.value)).toEqual(['nonunique', 'normal', 'magic', 'rare'])
  })

  it('stepping a map to Normal only sets the rarity (no Base step: maps have no base search)', () => {
    const map = parseItem(fixture('items/map-rare-t16.txt'))
    const filters = createFilters(map, { ...OPTS, exact: true })
    const stats = initUiModFilters(map, { searchStatRange: 10 })
    const ticked = (s: typeof stats) => s.filter((f): f is StatFilter => !f.group && !f.disabled).length
    const before = ticked(stats)
    stepRarityChip(map, filters, stats)
    expect(rarityOption(filters)).toBe('normal')
    expect(ticked(stats)).toBe(before)
    stepRarityChip(map, filters, stats)
    stepRarityChip(map, filters, stats)
    expect(rarityOption(filters)).toBe('rare')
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

// Guy, 22 Dec: "searching tablets, I can't search a normal rarity". Tablets,
// waystones, charms and relics had a rarity filter (any non-unique) but no chip.
describe('rarity chip in PoE 2', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    usePoe2PriceRows((await import('@/web/price-check/filters/poe2/rows')).POE2_PRICE_ROWS)
  })
  afterAll(async () => {
    usePoe2PriceRows(null)
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init('en')
  })
  const active = (text: string) => {
    const item = parseItem(text)
    const { presets, active } = createPresets(item, OPTS)
    return { item, filters: presets.find(p => p.id === active)!.filters }
  }

  it('a normal tablet gets the chip and opens on Normal: white tablets priced against white tablets', () => {
    const { item, filters } = active(fixture('poe2/TabletNormal.txt'))
    expect(item.category).toBe('TowerAugment')
    expect(hasRarityChip(item)).toBe(true)
    expect(rarityOption(filters)).toBe('normal')
    expect(rarityStepsFor(item).map(s => s.label)).toEqual(['Any', 'Normal', 'Magic', 'Rare'])
    nextRarity(filters.rarity!, rarityStepsFor(item))
    expect(rarityOption(filters)).toBe('magic')
  })

  it('a white waystone keeps Any (bulk buys ignore rarity)', () => {
    const w = parseItem(`Item Class: Waystones
Rarity: Normal
Waystone (Tier 16)
--------
Waystone Tier: 16
--------
Item Level: 82
--------
Can be used in a Map Device, allowing you to enter a Map. Waystones can only be used once.`)
    expect(hasRarityChip(w)).toBe(true)
    const { presets, active } = createPresets(w, OPTS)
    for (const p of presets) expect(rarityOption(p.filters), p.id).toBe('nonunique')
    expect(presets.find(p => p.id === active)).toBeTruthy()
  })

  it('a magic tablet opens on Magic, a rare one on Any, as gear does', () => {
    expect(rarityOption(active(fixture('poe2/TabletMagic.txt')).filters)).toBe('magic')
    const rare = active(fixture('poe2/TabletRareRemnant.txt'))
    expect(hasRarityChip(rare.item)).toBe(true)
    expect(rarityOption(rare.filters)).toBe('nonunique')
  })

  it('waystones, charms, relics and jewels get the chip; charms and relics have no Rare step', () => {
    for (const f of ['WaystoneMagic', 'RareWaystoneT15Corrupted', 'CharmQuality', 'MagicRelic', 'RareRubyJewel']) {
      expect(hasRarityChip(parseItem(fixture(`poe2/${f}.txt`))), f).toBe(true)
    }
    expect(rarityStepsFor(parseItem(fixture('poe2/CharmQuality.txt'))).map(s => s.value)).toEqual(['nonunique', 'normal', 'magic'])
    expect(rarityStepsFor(parseItem(fixture('poe2/MagicRelic.txt'))).map(s => s.value)).toEqual(['nonunique', 'normal', 'magic'])
    expect(rarityStepsFor(parseItem(fixture('poe2/WaystoneMagic.txt'))).map(s => s.value)).toEqual(['nonunique', 'normal', 'magic', 'rare'])
    expect(hasRarityChip(parseItem(fixture('poe2/UniqueRelic.txt')))).toBe(false)
  })
})
