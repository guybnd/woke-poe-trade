// A Chronicle's rooms strip ticks rooms with the price check's own filters (Guy,
// 2026-12-03: pick several rooms and price that exact temple). Real PoE 1 copy;
// PoE 2 has no Chronicle (special-items/panel.ts never shows the strip there).
import { describe, it, expect, beforeAll, vi } from 'vitest'
import { loadGameData, parseItem, fixture } from '../helpers/game-data'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { isStripRoomFilter, myTempleState, openRooms, stripRooms, toggleMyTemple } from '@/web/woke/special-items/temple'

// vi.mock is hoisted above the imports.
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

beforeAll(loadGameData)

const OPTS = { league: 'Mirage', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: true }

function chronicle () {
  const item = parseItem(fixture('items/chronicle-atzoatl.txt'))
  const presets = createPresets(item, OPTS)
  const preset = presets.presets.find(p => p.id === presets.active)!
  return { item, filters: preset.filters, stats: preset.stats.filter((f): f is StatFilter => !f.group) }
}

describe('Chronicle rooms strip ticks', () => {
  const NINJA: Record<string, number> = {
    'Locus of Corruption (Tier 3)': 8391,
    "Doryani's Institute (Tier 3)": 1678,
    'Apex of Atzoatl': 106,
    'Breach Containment Chamber (Tier 2)': 92,
    'Hall of Offerings (Tier 2)': 10,
    'Royal Forge (Tier 2)': 20,
    "Surveyor's Study (Tier 1)": 20,
    'Banquet Hall': 15,
    'Wealth of the Vaal (Tier 3)': 20
  }
  // poe.ninja's whole page: most rooms sit at the usual ~20c.
  const PAGE = [...Object.values(NINJA), 20, 20, 20, 20, 20, 20, 19, 18]

  it("ticks rooms on the strip with the price check's own filters: the default ticks, every searchable open room listed", () => {
    const { item, stats } = chronicle()
    const own = stats.filter(isStripRoomFilter)
    const rows = stripRooms(openRooms(item), n => NINJA[n] ?? null, PAGE, stats)
    expect(rows.map(r => [r.name, r.filter ? (r.filter.disabled ? 'off' : 'on') : 'none'])).toEqual([
      ['Locus of Corruption (Tier 3)', 'on'],
      ["Doryani's Institute (Tier 3)", 'on'],
      ['Apex of Atzoatl', 'on'],
      ['Breach Containment Chamber (Tier 2)', 'off']
    ])
    // Each row's filter is the price check's own object: a tick there is the search's tick.
    for (const r of rows) if (r.filter) expect(stats).toContain(r.filter)
    // Every open room the stat rows leave out (isStripRoomFilter) has its tick on the strip.
    const onStrip = new Set(rows.flatMap(r => r.filter ? [r.filter] : []))
    expect(own.length).toBeGreaterThan(0)
    expect(own.every(f => onStrip.has(f))).toBe(true)
    // A folded low room (Surveyor's Study, Tier 1) stays a folded stat row, not a strip row;
    // a folded room worth listing (Breach, 92 c) is ticked on the strip.
    expect(rows.some(r => r.name.startsWith("Surveyor's Study"))).toBe(false)
    expect(stats.find(f => f.statRef === "Has Room: Surveyor's Study (Tier 1)")?.hidden).toBeTruthy()
  })

  it('ticked rooms are one search: every ticked room is asked for, an unticked one is not', () => {
    const { item, filters, stats } = chronicle()
    const rows = stripRooms(openRooms(item), n => NINJA[n] ?? null, PAGE, stats)
    const breach = rows.find(r => r.name === 'Breach Containment Chamber (Tier 2)')!.filter!
    const doryani = rows.find(r => r.name === "Doryani's Institute (Tier 3)")!.filter!
    // The strip's tick: flip the filter itself.
    breach.disabled = false
    doryani.disabled = true
    const asked = (createTradeRequest(filters, stats).query.stats ?? []).flatMap(g => g.filters.filter(f => !f.disabled).map(f => f.id))
    expect(asked).toEqual(expect.arrayContaining([...breach.tradeId, ...rows.find(r => r.name === 'Apex of Atzoatl')!.filter!.tradeId]))
    for (const id of doryani.tradeId) expect(asked).not.toContain(id)
  })
  it('My temple ticks every important room (Tier 3, the Apex, a dear lower room) in one click; again clears them', () => {
    const { item, filters, stats } = chronicle()
    const rows = stripRooms(openRooms(item), n => NINJA[n] ?? null, PAGE, stats)
    expect(rows.filter(r => r.important).map(r => r.name)).toEqual([
      'Locus of Corruption (Tier 3)', "Doryani's Institute (Tier 3)", 'Apex of Atzoatl', 'Breach Containment Chamber (Tier 2)'
    ])
    // The search's defaults tick the Tier 3 rooms and the Apex, not Breach: mixed.
    expect(myTempleState(rows)).toBe('mixed')
    toggleMyTemple(rows)
    expect(myTempleState(rows)).toBe('on')
    expect(rows.every(r => !r.filter!.disabled)).toBe(true)
    const asked = () => (createTradeRequest(filters, stats).query.stats ?? []).flatMap(g => g.filters.filter(f => !f.disabled).map(f => f.id))
    for (const r of rows) for (const id of r.filter!.tradeId) expect(asked()).toContain(id)
    // Again: all cleared, and a single room can still be ticked on its own.
    toggleMyTemple(rows)
    expect(myTempleState(rows)).toBe('off')
    expect(asked().some(id => id.startsWith('pseudo.pseudo_temple'))).toBe(false)
    rows[2].filter!.disabled = false
    expect(myTempleState(rows)).toBe('mixed')
    // Without poe.ninja prices, the important rooms are the Tier 3 ones and the Apex.
    expect(stripRooms(openRooms(item), () => null, [], stats).filter(r => r.important).map(r => r.name)).toEqual([
      'Locus of Corruption (Tier 3)', 'Apex of Atzoatl', "Doryani's Institute (Tier 3)"
    ])
  })
})
