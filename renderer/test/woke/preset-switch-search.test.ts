/* eslint-disable @typescript-eslint/no-explicit-any -- the component's own setup state */
// Each preset (Pseudo, Base item) holds its own trade options. Switching to one
// whose options differ is not a change to search for; changing an option is.
import { beforeAll, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { fixture, parseItem } from '../helpers/game-data'
import { mountSetup, settle, stubPage } from '../helpers/mount-setup'

describe.each([['poe1', 'items/rare-body-armour-ar-ev.txt'], ['poe2', 'poe2/HighDamageRareItem.txt']] as const)('%s: switching preset', (game, file) => {
  let CheckedItem: any
  let item: ReturnType<typeof parseItem>
  beforeAll(async () => {
    stubPage()
    Data.useGameData(game)
    await Data.init('en')
    useGameReader(game === 'poe2' ? POE2_READER : null)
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
})
