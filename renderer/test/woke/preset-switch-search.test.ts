/* eslint-disable @typescript-eslint/no-explicit-any -- the component's own setup state */
// Each preset (Pseudo, Base item) holds its own trade options. Switching to one
// whose options differ is not a change to search for; changing an option is.
import { beforeAll, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { mountSetup, settle, stubPage } from '../helpers/mount-setup'

describe.each([['poe1', 'items/rare-body-armour-ar-ev.txt', 'items/map-rare-t16.txt'], ['poe2', 'poe2/HighDamageRareItem.txt', 'poe2/RareWaystoneT15Corrupted.txt']] as const)('%s: switching preset', (game, file, mapFile) => {
  let CheckedItem: any
  let item: ReturnType<typeof parseItem>
  beforeAll(async () => {
    stubPage()
    Data.useGameData(game)
    await Data.init()
    useGameReader(game === 'poe2' ? (await import('@/parser/poe2/steps')).POE2_READER : null)
    const C = await import('@/web/Config')
    await import('@/web/background/Prices')
    C.updateConfig(C.defaultConfig())
    CheckedItem = (await import('@/web/price-check/CheckedItem.vue')).default
    item = parseItem(fixture(file))
  }, 60_000)

  it('starts no search of its own; the trade options of the open preset still do', async () => {
    const { state, unmount } = mountSetup(CheckedItem, { item, advancedCheck: true })
    await settle()
    const presets: Array<{ id: string, active: boolean }> = state.presets
    expect(presets.length).toBeGreaterThan(1)
    const first = presets.find(p => p.active)!.id
    const other = presets.find(p => !p.active)!.id
    state.doSearch = false
    await settle()
    state.itemFilters.trade.listed = '1day'
    await settle()
    expect(state.doSearch).toBe(true)

    state.selectPreset(other)
    await settle()
    expect(state.itemFilters.trade.listed).toBe(null)
    expect(state.doSearch).toBe(false)
    state.selectPreset(first)
    await settle()
    expect(state.doSearch).toBe(false)

    state.itemFilters.trade.listed = '3days'
    await settle()
    expect(state.doSearch).toBe(true)
    unmount()
  })

  it('on a map\'s exchange view closes it, with no exchange search of its own', async () => {
    const { state, unmount } = mountSetup(CheckedItem, { item: parseItem(fixture(mapFile)), advancedCheck: true })
    await expect.poll(() => state.mapEx, { timeout: 10_000 }).toBeTruthy()
    const presets: Array<{ id: string, active: boolean }> = state.presets
    const other = presets.find(p => !p.active)!.id
    state.searchExchange()
    await settle()
    expect(state.exchangeView).toBe(true)
    // The online filter still searches the exchange again.
    state.itemFilters.trade.listed = '1day'
    await settle()
    expect([state.exchangeView, state.doSearch]).toEqual([true, true])

    state.selectPreset(other)
    await settle()
    expect([state.exchangeView, state.doSearch]).toEqual([false, false])
    unmount()
  })

  // Bulk has no rows to show or untick a mod added by hand.
  it('to Bulk leaves the added mods behind, and they are there again on the way back', async () => {
    const { state, unmount } = mountSetup(CheckedItem, { item: parseItem(fixture(mapFile)), advancedCheck: true })
    await settle()
    const presets: Array<{ id: string, active: boolean }> = state.presets
    const first = presets.find(p => p.active)!.id
    expect(presets.map(p => p.id)).toContain('filters.preset_bulk')
    const added = [{ ref: 'x', text: 'x', tradeIds: ['explicit.stat_1'], disabled: false }]
    state.itemFilters.addedMods = added
    state.selectPreset('filters.preset_bulk')
    await settle()
    expect(state.itemFilters.addedMods).toBeUndefined()
    state.selectPreset(first)
    await settle()
    expect(state.itemFilters.addedMods).toEqual(added)
    unmount()
  })
})
