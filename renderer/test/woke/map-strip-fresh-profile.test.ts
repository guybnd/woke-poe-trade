/* eslint-disable @typescript-eslint/no-explicit-any -- the component's own setup state */
// On a new profile the price check's map strip stayed hidden until Map mods (or
// the item check) had been opened once.
import fs from 'fs'
import path from 'path'
import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { mountSetup, settle, stubPage } from '../helpers/mount-setup'
import { fixture, parseItem } from '../helpers/game-data'

afterAll(() => { vi.unstubAllGlobals() })
describe.each([
  ['poe1', '@/web/woke/map-mods/MapModStrip.vue', 'items/map-rare-t16-deadly.txt', 'items/rare-ring.txt'],
  ['poe2', '@/web/woke/map-mods/poe2/Poe2Strip.vue', 'poe2/RareWaystoneT15Corrupted.txt', null]
] as const)('%s: the map strip on a new profile', (game, _file, map, notMap) => {
  let Strip: any
  let C: any
  beforeAll(async () => {
    stubPage()
    vi.stubGlobal('fetch', async (url: string) => new Response(fs.readFileSync(path.resolve(__dirname, '../../public/data', String(url).split('data/')[1]))))
    Data.useGameData(game)
    await Data.init('en')
    C = await import('@/web/Config')
    await import('@/web/background/Prices')
    ;(await import('@/web/woke/game')).activeGame.value = game
    if (game === 'poe2') (await import('@/parser/Parser')).useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    Strip = (game === 'poe2' ? await import('@/web/woke/map-mods/poe2/Poe2Strip.vue') : await import('@/web/woke/map-mods/MapModStrip.vue')).default
  }, 60_000)
  beforeEach(() => { C.updateConfig(C.defaultConfig()) })
  const mapMods = () => C.AppConfig().widgets.filter((w: any) => w.wmType === 'woke-map-mods' && w.wmFlags[0] !== 'uninitialized')

  it('shows on the first map checked', async () => {
    expect(mapMods()).toHaveLength(0)
    const { state, unmount } = mountSetup(Strip, { item: parseItem(fixture(map)) })
    await settle(30)
    expect(state.result).toBeTruthy()
    // Looking at a map saves nothing and turns no hotkey on.
    expect(mapMods()).toHaveLength(0)
    unmount()
  })

  it('keeps a rating made on it: the click sets Map mods up first', async () => {
    const { state, unmount } = mountSetup(Strip, { item: parseItem(fixture(map)) })
    await settle(30)
    state.ensureMapModsConfig()
    expect(mapMods()).toHaveLength(1)
    const ratings = () => JSON.stringify(game === 'poe2' ? mapMods()[0].poe2?.waystone.ratings : mapMods()[0].profiles[0].ratings)
    await settle(5)
    const before = ratings()
    if (game === 'poe2') state.rate(state.result.mods.find((m: any) => m.mod && m.rating !== 'bad'), 'bad')
    else state.rate(state.result.verdict.mods.find((m: any) => m.rating === 'ok').matcher, 'bad')
    expect(ratings()).not.toBe(before)
    unmount()
  })

  it('stays hidden with the module off', async () => {
    C.AppConfig().woke = { setupDone: true, off: ['map-mods'] }
    const { state, unmount } = mountSetup(Strip, { item: parseItem(fixture(map)) })
    await settle(30)
    expect(state.result).toBeNull()
    unmount()
  })

  it.runIf(notMap)('sets nothing up for an item that is no map', async () => {
    const { state, unmount } = mountSetup(Strip, { item: parseItem(fixture(notMap!)) })
    await settle(5)
    expect(state.result).toBeNull()
    expect(mapMods()).toHaveLength(0)
    unmount()
  })
})
