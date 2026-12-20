// A Chronicle's rooms strip ticks rooms with the price check's own filters (Guy,
// 2026-12-03: pick several rooms and price that exact temple). Real PoE 1 copy;
// PoE 2 has no Chronicle (special-items/panel.ts never shows the strip there).
import { describe, it, expect, beforeAll, afterEach, vi } from 'vitest'
import { loadGameData, parseItem, fixture } from '../helpers/game-data'
import { createPresets } from '@/web/price-check/filters/create-presets'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { TICK_SEARCH_MS, debounce, markStripRooms, myTempleState, openRooms, stripRooms, tickMyTemple, toggleMyTemple, roomStat, tickedRooms, myTempleCount } from '@/web/woke/special-items/temple'

// vi.mock is hoisted above the imports.
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

beforeAll(loadGameData)

const OPTS = { league: 'Mirage', merchantOnly: true, currency: null, collapseListings: 'api' as const, activateStockFilter: false, searchStatRange: 10, useEn: true }

// Temple Nexus (Tier 3) is a room the search leaves out (atzoatl-rules.ts removes it);
// Storm of Corruption (Tier 3) is one it folds away.
const SECOND = `Item Class: Misc Map Items
Rarity: Normal
Chronicle of Atzoatl
--------
Area Level: 83
--------
Item Level: 83
--------
Open Rooms:
Locus of Corruption (Tier 3)
Temple Nexus (Tier 3)
Storm of Corruption (Tier 3)
Apex of Atzoatl
Surveyor's Study (Tier 1)
--------
Take this item to Alva Valai in Highgate to access the Temple of Atzoatl.`

function chronicle (text = fixture('items/chronicle-atzoatl.txt')) {
  const item = parseItem(text)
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
    const rows = stripRooms(openRooms(item), n => NINJA[n] ?? null, PAGE, stats)
    // Until the strip is up it marks nothing: every room stays a stat row.
    expect(stats.filter(f => f.roomStrip)).toEqual([])
    markStripRooms(rows)
    const own = stats.filter(f => f.roomStrip)
    expect(rows.map(r => [r.name, r.filter ? (r.filter.disabled ? 'off' : 'on') : 'none'])).toEqual([
      ['Locus of Corruption (Tier 3)', 'on'],
      ["Doryani's Institute (Tier 3)", 'on'],
      ['Apex of Atzoatl', 'on'],
      ['Breach Containment Chamber (Tier 2)', 'off']
    ])
    // Each row's filter is the price check's own object: a tick there is the search's tick.
    for (const r of rows) if (r.filter) expect(stats).toContain(r.filter)
    // The stat rows leave out exactly the rooms with a tick on the strip: no room has two
    // tick boxes, the folded Breach (92 c) included.
    const onStrip = new Set(rows.flatMap(r => r.filter ? [r.filter] : []))
    expect(new Set(own)).toEqual(onStrip)
    expect(own.some(f => f.hidden)).toBe(true)
    // The strip going away puts them back.
    markStripRooms(rows, false)
    expect(stats.filter(f => f.roomStrip)).toEqual([])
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
  it('My temple ticks every important room (Tier 3, the Apex, a pricey lower room) in one click; again clears them', () => {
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

  it('a room the search leaves out shows without a tick and is not counted by My temple', () => {
    const { item, filters, stats } = chronicle(SECOND)
    const rows = stripRooms(openRooms(item), () => null, [], stats)
    const nexus = rows.find(r => r.name === 'Temple Nexus (Tier 3)')!
    expect(nexus.important).toBe(true)
    expect(nexus.filter).toBeNull()
    // The folded Tier 3 room is listed with its tick, and leaves the stat rows.
    const storm = rows.find(r => r.name === 'Storm of Corruption (Tier 3)')!
    expect(storm.filter?.hidden).toBeTruthy()
    markStripRooms(rows)
    expect(storm.filter!.roomStrip).toBe(true)
    expect(stats.some(f => f.roomStrip && nexus.tradeIds.includes(f.tradeId[0]))).toBe(false)
    // My temple reads on once every tickable important room is ticked, and its search asks for them.
    expect(toggleMyTemple(rows)).toBe('on')
    const asked = (createTradeRequest(filters, stats).query.stats ?? []).flatMap(g => g.filters.filter(f => !f.disabled).map(f => f.id))
    expect(asked).toEqual(expect.arrayContaining(storm.filter!.tradeId))
  })

  it('My temple, on, ticks a pricey room that poe.ninja prices list after the click', () => {
    const { item, stats } = chronicle()
    // Clicked before prices load: Tier 3 rooms and the Apex.
    const before = stripRooms(openRooms(item), () => null, [], stats)
    before[0].filter!.disabled = true
    expect(toggleMyTemple(before)).toBe('on')
    // Prices load: Breach (92 c, twice the usual) joins the set, unticked.
    const after = stripRooms(openRooms(item), n => NINJA[n] ?? null, PAGE, stats)
    expect(myTempleState(after)).toBe('mixed')
    // The strip re-applies My temple: one change, so one search is due.
    expect(tickMyTemple(after)).toBe(true)
    expect(myTempleState(after)).toBe('on')
    expect(tickMyTemple(after)).toBe(false)
  })

  it("a line's one icon searches that room alone; Search all ticked asks for every ticked room (pick A)", () => {
    const { item, filters, stats } = chronicle()
    const rows = stripRooms(openRooms(item), n => NINJA[n] ?? null, PAGE, stats)
    const ids = (rs: typeof rows) => (createTradeRequest(filters, rs.map(roomStat)).query.stats ?? [])
      .flatMap(g => g.filters).map(f => [f.id, f.value?.option, !!f.disabled])
    const breach = rows.find(r => r.name === 'Breach Containment Chamber (Tier 2)')!
    // Search: Breach alone, open.
    expect(ids([breach])).toEqual([[breach.tradeIds[0], 1, false]])
    // Search all ticked: the search's default ticks (Locus, Doryani's, the Apex), Breach (unticked) not.
    expect(tickedRooms(rows).map(r => r.name)).toEqual([
      'Locus of Corruption (Tier 3)', "Doryani's Institute (Tier 3)", 'Apex of Atzoatl'
    ])
    expect(ids(tickedRooms(rows))).toEqual(tickedRooms(rows).map(r => [r.tradeIds[0], 1, false]))
    // Ticking Breach adds it; the count beside the button follows.
    breach.filter!.disabled = false
    expect(tickedRooms(rows)).toHaveLength(4)
    // Nothing ticked: nothing to search (the button is off).
    for (const r of rows) r.filter!.disabled = true
    expect(tickedRooms(rows)).toEqual([])
  })

  it("My temple's badge counts the rooms it ticks: important rooms with a tick, not one the search leaves out", () => {
    const { item, stats } = chronicle()
    expect(myTempleCount(stripRooms(openRooms(item), n => NINJA[n] ?? null, PAGE, stats))).toBe(4)
    // Without poe.ninja prices: the Tier 3 rooms and the Apex.
    expect(myTempleCount(stripRooms(openRooms(item), () => null, [], stats))).toBe(3)
    // Temple Nexus (Tier 3) is important but has no tick: neither counted nor in Search all ticked.
    const second = chronicle(SECOND)
    const rows = stripRooms(openRooms(second.item), () => null, [], second.stats)
    const nexus = rows.find(r => r.name === 'Temple Nexus (Tier 3)')!
    expect(myTempleCount(rows)).toBe(rows.filter(r => r.important).length - 1)
    toggleMyTemple(rows)
    expect(tickedRooms(rows)).not.toContain(nexus)
  })

  describe('ticks in a row', () => {
    afterEach(() => { vi.useRealTimers() })
    it('are one search, TICK_SEARCH_MS after the last', () => {
      vi.useFakeTimers()
      const search = vi.fn()
      const soon = debounce(search, TICK_SEARCH_MS)
      for (let i = 0; i < 4; i++) { soon(); vi.advanceTimersByTime(200) }
      expect(search).not.toHaveBeenCalled()
      vi.advanceTimersByTime(TICK_SEARCH_MS)
      expect(search).toHaveBeenCalledTimes(1)
      // Closed before it fires (next item): no search.
      soon(); soon.cancel(); vi.advanceTimersByTime(TICK_SEARCH_MS * 2)
      expect(search).toHaveBeenCalledTimes(1)
    })
  })
})
