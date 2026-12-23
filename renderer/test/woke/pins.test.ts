// Pins: what's stored reads back safely, and each pin keeps one spot in towns
// and hideouts and another everywhere else.
import { beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'

type PinsModule = typeof import('@/web/woke/pins/pins')
type ZoneModule = typeof import('@/web/woke/shared/zone')

describe('pins', () => {
  let m: PinsModule
  let z: ZoneModule
  const store = new Map<string, string>()

  beforeAll(async () => {
    await import('vue')
    vi.stubGlobal('window', { addEventListener () {}, innerWidth: 1000, innerHeight: 1000 })
    vi.stubGlobal('localStorage', { getItem: (k: string) => store.get(k) ?? null, setItem: (k: string, v: string) => { store.set(k, v) } })
    vi.doMock('@/web/woke/shared/game-log', () => ({ followGameLog () {} }))
    z = await import('@/web/woke/shared/zone')
    m = await import('@/web/woke/pins/pins')
  })
  beforeEach(() => {
    m.pins.value = []
    z.zone.kind = 'map'
  })

  it('drops malformed stored pins and clamps values', () => {
    expect(m.parsePins(null)).toEqual([])
    expect(m.parsePins('nope')).toEqual([])
    expect(m.parsePins('{}')).toEqual([])
    const read = m.parsePins(JSON.stringify([
      { id: 'a', kind: 'dock', title: 'A', opacity: 5, spots: { town: { x: 150, y: 10 }, field: { x: 'x' } }, data: { id: 'run-timer', n: 3 } },
      { id: 'a', kind: 'dock' },
      { kind: 'dock' },
      null
    ]))
    expect(read).toEqual([{ id: 'a', kind: 'dock', title: 'A', icon: 'fas fa-thumbtack', opacity: 20, spots: { town: { x: 98, y: 10 } }, data: { id: 'run-timer' } }])
  })

  it('reads hideouts and towns as one place, everything else as another', () => {
    expect(m.placeOf('hideout')).toBe('town')
    expect(m.placeOf('town')).toBe('town')
    expect(m.placeOf('map')).toBe('field')
    expect(m.placeOf(null)).toBe('field')
  })

  it('moves a pin only where you are, and falls back to the other spot', () => {
    m.addPin({ id: 'p', kind: 'dock', title: 'Timer', icon: 'x', data: {}, at: { x: 10, y: 20 } })
    const pin = () => m.pins.value[0]
    expect(m.spotOf(pin(), 'field', 0)).toEqual({ x: 10, y: 20 })
    // Never placed in town: it uses the map spot.
    expect(m.spotOf(pin(), 'town', 0)).toEqual({ x: 10, y: 20 })
    z.zone.kind = 'hideout'
    m.movePin('p', { x: 50, y: 60 })
    expect(m.spotOf(pin(), 'town', 0)).toEqual({ x: 50, y: 60 })
    expect(m.spotOf(pin(), 'field', 0)).toEqual({ x: 10, y: 20 })
  })

  it('drops the kinds that are gone, of both games, and keeps the dock cards as they were', () => {
    const dock = { kind: 'dock', icon: 'fas fa-map', data: { id: 'pob-builds' }, opacity: 60, spots: { town: { x: 3, y: 4 }, field: { x: 50, y: 60 } } }
    const cards = [{ ...dock, id: 'dock:pob-builds', title: 'PoB builds' }, { ...dock, id: 'dock:run-timer', title: 'Run timer', data: { id: 'run-timer' } }]
    const old = (id: string, kind: string, data: Record<string, string>) => ({ id, kind, title: 'Old', icon: 'x', opacity: 85, spots: { field: { x: 1, y: 1 } }, data })
    const read = m.parsePins(JSON.stringify([
      old('pob-tree:a.xml', 'pob-tree', { relPath: 'a.xml' }),
      cards[0],
      old('pob-slot:a.xml:Helmet@poe2', 'pob-slot', { relPath: 'a.xml', slot: 'Helmet', game: 'poe2' }),
      old('pob-gems:a.xml:Body Armour|x|0', 'pob-gems', { relPath: 'a.xml', group: 'Body Armour|x|0' }),
      old('pob-next:a.xml@poe2', 'pob-next', { relPath: 'a.xml', game: 'poe2' }),
      old('atlas-tree:12:3', 'atlas-tree', { widget: '12', strategy: '3' }),
      old('item-price:Divine Orb', 'item-price', { name: 'Divine Orb' }),
      old('item-price:Divine Orb@poe2', 'item-price', { name: 'Divine Orb', game: 'poe2' }),
      cards[1]
    ]))
    expect(read).toEqual(cards)
  })

  it('pins, saves and clamps opacity, and unpins', () => {
    const p = { id: 'q', kind: 'dock' as const, title: 'Run timer', icon: 'x', data: { id: 'run-timer' } }
    m.addPin(p)
    expect(m.isPinned('q')).toBe(true)
    m.setPinOpacity('q', 400)
    expect(m.pins.value[0].opacity).toBe(100)
    m.setPinOpacity('q', 3)
    expect(m.pins.value[0].opacity).toBe(20)
    m.removePin('q')
    expect(m.isPinned('q')).toBe(false)
  })

  it('reads the pinned size safely', () => {
    expect(m.parsePinScale(null)).toBe(100)
    expect(m.parsePinScale('60')).toBe(60)
    expect(m.parsePinScale('10')).toBe(50)
    expect(m.parsePinScale('500')).toBe(100)
  })
})
