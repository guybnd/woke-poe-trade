// Session story polish (picks s1 B, s2 A, s3 A, s4 A, 2026-12-20): the card's
// ten fixed tiles, the glance bar's pace fill, the toast's hovered run and the
// card's "After a map" menu. Each in PoE 1 and PoE 2 shapes where they differ.
import { describe, expect, it } from 'vitest'
import { nightTiles } from '@/web/woke/session-story/night-tiles'
import { paceFill } from '@/web/woke/session-story/glance-fields'
import { compareMap, hoveredRun } from '@/web/woke/session-story/chip'
import { chipMenu, glanceMenu } from '@/web/woke/session-story/chip-menu'
import type { ChipMenuHooks } from '@/web/woke/session-story/chip-menu'
import type { MapRecord } from '@/web/woke/session-story/map-log'
import type { MenuEntry } from '@/web/woke/ui/layer'
import type { SessionStoryWidget } from '@/web/woke/session-story/widget'

const MIN = 60_000
const maps = (n: number) => Array.from({ length: n }, () => ({})) as never[]

describe('session card tiles', () => {
  const KEYS = ['profit', 'perHour', 'perMap', 'avgMap', 'mapsPerHour', 'out', 'other', 'afk', 'break', 'deaths']

  it('PoE 1, a full session: ten tiles in the same order, every value there', () => {
    const t = nightTiles({ maps: maps(22), mapMs: 22 * 6 * MIN, otherMs: 40 * MIN, hubMs: 24 * MIN, afkMs: 12 * MIN, longestBreakMs: 9 * MIN, deathsAt: [1, 2] }, 3000, 3)
    expect(t.map(x => x.key)).toEqual(KEYS)
    const v = Object.fromEntries(t.map(x => [x.key, x.value]))
    expect(v.profit).toBe(3000)
    expect(v.perHour).toBe(1000)
    expect(v.perMap).toBeCloseTo(3000 / 22)
    expect(v.avgMap).toBe(6 * MIN)
    expect(v.mapsPerHour).toBeCloseTo(22 / 3)
    expect(v.out).toBe(24 * MIN)
    expect(v.other).toBe(16 * MIN)
    expect(v.afk).toBe(12 * MIN)
    expect(v.break).toBe(9 * MIN)
    expect(v.deaths).toBe(2)
    expect(t.find(x => x.key === 'out')!.label).toBe('Hideout')
  })

  it('PoE 2 sales, a short night: the same ten tiles, what it has not got is null (a dash)', () => {
    const t = nightTiles({ maps: maps(1), mapMs: 5 * MIN, otherMs: 3 * MIN, deathsAt: [] }, 120, 0.1)
    expect(t.map(x => x.key)).toEqual(KEYS)
    const v = Object.fromEntries(t.map(x => [x.key, x.value]))
    expect(v.perHour).toBeNull()
    expect(v.mapsPerHour).toBeNull()
    expect(v.perMap).toBe(120)
    expect(v.other).toBeNull()
    expect(v.afk).toBeNull()
    expect(v.break).toBeNull()
    expect(v.deaths).toBe(0)
    // No hideout time recorded: the tile says what it counts.
    expect(t.find(x => x.key === 'out')!.label).toBe('Out of maps')
  })

  it('no profit and no maps: still ten tiles', () => {
    const t = nightTiles({ maps: [], mapMs: 0, otherMs: 0, hubMs: 0, deathsAt: [] }, null, 1)
    expect(t).toHaveLength(10)
    expect(t.filter(x => x.value == null).map(x => x.key)).toEqual(['profit', 'perHour', 'perMap', 'avgMap', 'mapsPerHour', 'other', 'afk', 'break'])
  })
})

describe('glance bar pace fill', () => {
  it('fills toward the usual time and stays full past it', () => {
    expect(paceFill(3 * MIN, 6 * MIN)).toBe(0.5)
    expect(paceFill(9 * MIN, 6 * MIN)).toBe(1)
    expect(paceFill(0, 6 * MIN)).toBe(0)
  })
  it('no usual time: no bar', () => {
    expect(paceFill(3 * MIN, null)).toBeNull()
    expect(paceFill(3 * MIN, 0)).toBeNull()
  })
})

function rec (name: string, enteredAt: number, mapMs: number): MapRecord {
  return { key: `${name}-${enteredAt}`, name, areaLevel: 83, enteredAt, leftAt: enteredAt + mapMs, mapMs, deaths: 0, npcs: [] } as unknown as MapRecord
}

describe('after-map toast: a hovered run bar', () => {
  it('PoE 1: an earlier run of the map, its time and this map against it', () => {
    const now = rec('Strand', 10 * 60 * MIN, 5 * MIN)
    const cmp = compareMap(now, [rec('Strand', now.enteredAt - 20 * MIN, 7 * MIN), rec('Strand', now.enteredAt - 40 * MIN, 6 * MIN)])
    expect(cmp.runs).toEqual([6 * MIN, 7 * MIN, 5 * MIN])
    expect(hoveredRun(now, cmp, 1)).toEqual({ name: 'Strand', mapMs: 7 * MIN, diff: -2 * MIN, now: false })
    expect(hoveredRun(now, cmp, 2)!.now).toBe(true)
  })
  it('PoE 2 waystone map: same rule; no bar hovered or out of range is null', () => {
    const now = rec('Hidden Grotto', 10 * 60 * MIN, 4 * MIN)
    const cmp = compareMap(now, [rec('Hidden Grotto', now.enteredAt - 10 * MIN, 3 * MIN)])
    expect(hoveredRun(now, cmp, 0)!.diff).toBe(MIN)
    expect(hoveredRun(now, cmp, null)).toBeNull()
    expect(hoveredRun(now, cmp, 5)).toBeNull()
  })
})

describe('the card\'s After a map menu', () => {
  function setup (config: Partial<SessionStoryWidget>) {
    const cfg = config as SessionStoryWidget
    const log: string[] = []
    let shown: MenuEntry[] = []
    const h: ChipMenuHooks = {
      redraw: (items) => { shown = items; log.push('redraw') },
      open: (items) => { shown = items; log.push('open') },
      openKeySettings: () => { log.push('settings') },
      showMe: () => { log.push('show') },
      push: () => { log.push('push') },
      save: () => { log.push('save') }
    }
    shown = chipMenu(cfg, h)
    return { cfg, log, items: () => shown }
  }
  const switches = (items: MenuEntry[]) => items.filter((i): i is Extract<MenuEntry, { switch: true }> => 'switch' in i)
  const line = (items: MenuEntry[], label: string) => items.find((i): i is Extract<MenuEntry, { label: string }> => 'label' in i && i.label === label)

  it('the same choices as the settings grid; a place change applies and redraws', () => {
    const m = setup({ glance: true })
    const [where, secs] = switches(m.items())
    expect(where.options.map(o => o.label)).toEqual(['Bar', 'Dock', 'Middle', 'Off'])
    expect(where.options.find(o => o.on)!.label).toBe('Bar')
    expect(secs.options.find(o => o.on)!.label).toBe('8 s')
    expect(line(m.items(), 'Close key')!.value).toBe('None')
    where.options[2].action()
    expect(m.cfg.chipPlace).toBe('center')
    expect(m.log).toEqual(['push', 'redraw'])
    expect(switches(m.items())[0].options.find(o => o.on)!.label).toBe('Middle')
  })

  it('off hides the time and close key, and Show me is greyed', () => {
    const m = setup({ glance: false, chipPlace: 'off' })
    expect(switches(m.items())).toHaveLength(1)
    expect(switches(m.items())[0].options.map(o => o.label)).not.toContain('Bar')
    expect(line(m.items(), 'Close key')).toBeUndefined()
    expect(line(m.items(), 'Show me')!.disabled).toBe(true)
    expect(line(m.items(), 'Glance bar fields')).toBeUndefined()
  })

  it('glance bar fields open a second menu; ticking keeps the bar\'s order', () => {
    const m = setup({ glance: true, glanceFields: ['time', 'map'] })
    line(m.items(), 'Glance bar fields')!.action()
    expect(m.log).toEqual(['open'])
    line(m.items(), 'Deaths')!.action()
    expect(m.cfg.glanceFields).toEqual(['map', 'time', 'deaths'])
    expect(line(m.items(), 'Deaths')!.checked).toBe(true)
    const sub = glanceMenu(m.cfg, { redraw: () => {}, open: () => {}, openKeySettings: () => {}, showMe: null, push: () => {}, save: () => {} })
    expect(switches(sub)[0].options.find(o => o.on)!.label).toBe('In maps')
  })
})
