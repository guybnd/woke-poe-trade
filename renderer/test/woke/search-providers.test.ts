/* eslint-disable @typescript-eslint/no-explicit-any -- a palette's worth of settings */
// Ctrl+Space's pieces in both games: the cards' providers (search/provider.ts),
// and its own rows (search/rows). The whole list is search-palette.test.ts's.
import { ref } from 'vue'
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { defaultConfig, updateConfig } from '@/web/Config'
import { cardEntry, itemEntry } from '@/web/woke/search/entries'
import type { ActionEntry, Entry, Found } from '@/web/woke/search/entries'
import { basesWithUniques, gameItems, uniqueByRef } from '@/web/woke/search/game-items'
import { examplesNow, gameProviders } from '@/web/woke/search/game-providers'
import type { LookupCard } from '@/web/woke/search/lookups/types'
import { commandsOf, fixed, joined, lookupsOf, madeOnce } from '@/web/woke/search/provider'
import type { SearchProvider } from '@/web/woke/search/provider'
import { searchSections } from '@/web/woke/search/results'
import { windowCommands } from '@/web/woke/search/rows/commands'
import { tuckUnderBases } from '@/web/woke/search/rows/items'
import { settingRows } from '@/web/woke/search/rows/settings'
import { uniquesOnBase } from '@/web/woke/shared/uniques-on-base'

// The imports read the page.
await vi.hoisted(async () => { (await import('../helpers/mount-setup')).stubPage() })

const card = (name: string, group = 'Answer'): LookupCard => ({ id: name, group, name, sub: '', icon: '', sections: [], actions: [] })
const ctx = {} as any
const names = (list: Found[]) => list.map(s => [s.label, ...s.entries.map(e => `${e.under ? '> ' : ''}${e.name}`)])

describe('a provider', () => {
  beforeEach(() => { vi.spyOn(console, 'warn').mockImplementation(() => {}) })
  afterEach(() => { vi.restoreAllMocks() })

  it('that fails is skipped, and the others keep their order', () => {
    const list: SearchProvider[] = [
      fixed('a', () => [card('A')]),
      { id: 'broken', lookup: () => { throw new Error('no data') }, commands: () => { throw new Error('no settings') } },
      { id: 'b', lookup: typed => () => [card(typed())], commands: () => [{ name: 'Go', keys: null, target: 'x' }] },
      { id: 'rows only', rows: () => ({}) }
    ]
    expect(lookupsOf(list, () => 'typed').flatMap(l => l('q', ctx)).map(c => c.name)).toEqual(['A', 'typed'])
    expect(commandsOf(list).map(c => c.name)).toEqual(['Go'])
  })

  it('can be made of several lookups', () => {
    expect(joined(() => [card('A'), card('B')], () => [], () => [card('C')])('q', ctx).map(c => c.name)).toEqual(['A', 'B', 'C'])
  })

  it('builds its lists once per load of prices, not per key', () => {
    const build = vi.fn((items: number[]) => items.length)
    const count = madeOnce(build)
    const prices = [1, 2]
    expect([count(prices), count(prices), count(prices)]).toEqual([2, 2, 2])
    expect(build).toHaveBeenCalledTimes(1)
    expect(count([1])).toBe(1)
  })
})

describe('the list', () => {
  const row = (name: string): ActionEntry => ({ kind: 'command', id: name, name, sub: '', icon: '', about: '', verb: '', action () {} })

  it('drops a setting named like a command, and lets a provider move rows last', () => {
    const rows: SearchProvider[] = [
      { id: 'commands', rows: () => ({ rest: [{ label: 'Do it now', entries: [row('Check for updates')] }] }) },
      { id: 'settings', rows: () => ({ rest: [{ label: 'Settings', entries: [row('Check for Updates'), row('Hotkeys')] }] }) },
      { id: 'mover', rows: () => ({ place: s => [...s].reverse() }) }
    ]
    expect(names(searchSections('qq', rows, []))).toEqual([['Settings', 'Hotkeys'], ['Do it now', 'Check for updates']])
  })
})

describe.each(['poe1', 'poe2'] as const)('%s', (game) => {
  const other = game === 'poe1' ? 'poe2' : 'poe1'
  beforeAll(async () => {
    Data.useGameData(game)
    await Data.init('en')
    updateConfig(defaultConfig())
    gameProviders()
    await vi.waitFor(() => { expect(gameProviders().length).toBeGreaterThan(10) }, 30_000)
  }, 60_000)

  it('has its own providers, each named once, and the ones both games have', () => {
    const ids = gameProviders().map(p => p.id)
    expect(new Set(ids).size).toBe(ids.length)
    expect(ids.slice(0, 2)).toEqual(['calc', 'currency'])
    for (const id of ['saved', 'keys', 'unique-lists', 'gear-lists', 'skill-lists', 'trade-words', 'quality', 'regex-words']) expect(ids).toContain(id)
    // PoE 2's item cards list every item; PoE 1 has the plain rows.
    expect(gameProviders().some(p => p.lists === 'items')).toBe(game === 'poe2')
    expect(examplesNow().length).toBeGreaterThan(5)
  })

  it('makes every lookup, with nothing loaded yet', () => {
    const warned = vi.spyOn(console, 'warn').mockImplementation(() => {})
    expect(lookupsOf(gameProviders(), () => '')).toHaveLength(gameProviders().length)
    expect(warned).not.toHaveBeenCalled()
    warned.mockRestore()
  })

  it('knows its items, and the bases a query names', () => {
    expect(gameItems().length).toBeGreaterThan(1000)
    expect(uniqueByRef('Headhunter')?.refName).toBe('Headhunter')
    const belt = game === 'poe1' ? 'Leather Belt' : 'Heavy Belt'
    expect(basesWithUniques(belt.toLowerCase()).map(b => b.refName)).toContain(belt)
    // Dozens of bases: none, rather than a page of uniques.
    expect(basesWithUniques('belt')).toEqual([])
  })

  it("tucks a base's uniques under its row, and keeps the rest in their group", () => {
    const base = basesWithUniques(game === 'poe1' ? 'leather belt' : 'heavy belt')[0]
    const uniques = uniquesOnBase(base.refName).map(n => uniqueByRef(n)).filter(u => u?.unique?.base === base.refName).map(u => itemEntry(u!, `${base.name} · 5 div`))
    expect(uniques.length).toBeGreaterThan(1)
    const pool: Found = { label: `Uniques on ${base.name}`, entries: uniques }
    const own: Entry = game === 'poe1'
      ? itemEntry(base, '')
      : cardEntry({ ...card(base.name, 'Items'), item: { name: base.refName, namespace: 'ITEM', trade: '' } as any })
    const [group, ...left] = tuckUnderBases([base], [pool, { label: 'Items', entries: [own, itemEntry(uniqueByRef('Headhunter')!, '')] }])
    expect(left).toEqual([])
    expect(names([group])).toEqual([['Items', base.name, ...uniques.map(u => `> ${u.name}`), 'Headhunter']])
    // The base is right above: the row says its price alone.
    expect(group.entries[1].sub).toBe('5 div')
    // No row for the base: they stay where they were.
    expect(names(tuckUnderBases([base], [pool]))).toEqual(names([pool]))
  })

  it('offers what its own tools do on a hotkey', () => {
    const w = (wmId: number, wmType: string, rest = {}) => ({ wmId, wmType, ...rest }) as any
    const found = windowCommands([w(1, 'woke-map-mods', { scanHotkey: 'Alt + S' }), w(2, 'woke-map-mods'), w(3, 'woke-runeshape-scan'), w(4, 'woke-loot-filter', { reloadViaChat: true })])
    const own = { poe1: 'Map scan on or off', poe2: 'Expedition mode on or off' }
    expect(found.filter(c => c.name === own[game])).toHaveLength(1)
    expect(found.some(c => c.name === own[other])).toBe(false)
    expect(found.some(c => c.name === 'Reload the saved loot filter in game')).toBe(true)
    if (game === 'poe1') expect(found.find(c => c.name === own.poe1)!.keys).toBe('Alt + S')
  })

  it('opens the settings window on the page a row names', () => {
    const flags: string[] = []
    const wm = { widgets: ref([{ wmId: 9, wmType: 'settings' }]), setFlag: (_: number, flag: string) => { flags.push(flag) }, show: (id: number) => { flags.push(`show ${id}`) } } as any
    const [group] = settingRows(wm).rows!('hotkeys').rest!
    const page = group.entries.find(e => e.id === 's:hotkeys') as ActionEntry
    page.action()
    expect(flags).toEqual(['settings::page=hotkeys', 'show 9'])
  })
})
