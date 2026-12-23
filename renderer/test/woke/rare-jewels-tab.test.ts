/* eslint-disable @typescript-eslint/no-explicit-any -- the component's own setup state */
// The Rare jewels tab itself: when it warns that no jewel fits, and which
// saved setups it lists.
import fs from 'fs'
import path from 'path'
import { reactive } from 'vue'
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import { mountSetup, settle, stubPage } from '../helpers/mount-setup'
import { initMegaloWidget } from '@/web/woke/megalo/widget'

afterAll(() => { vi.unstubAllGlobals() })
describe.each(['poe1', 'poe2'] as const)('%s: the Rare jewels tab', (game) => {
  let RareTab: any
  beforeAll(async () => {
    stubPage()
    vi.stubGlobal('fetch', async (url: string) => new Response(fs.readFileSync(path.resolve(__dirname, '../../public/data', String(url).split('data/')[1]))))
    Data.useGameData(game)
    await Data.init('en')
    const C = await import('@/web/Config')
    await import('@/web/background/Prices')
    C.updateConfig(C.defaultConfig())
    ;(await import('@/web/woke/game')).activeGame.value = game
    RareTab = (await import('@/web/woke/megalo/rare/RareTab.vue')).default
  }, 60_000)

  async function open (config = reactive(initMegaloWidget(1)), buildKey = '') {
    const { state, unmount } = mountSetup(RareTab, { config, shown: true, anchor: () => undefined, buildTags: [], buildKey, buildLabel: '' })
    await settle(30)
    return { config, state, unmount }
  }

  it('warns only when every ticked mod must be on one jewel', async () => {
    const { state, unmount } = await open()
    // PoE 2's Diamond rolls every plain jewel mod; the Time-Lost pool has Time-Lost Diamond as well.
    const cols: any[] = state.pool.cols
    const on = (kind: string) => state.mods.find((m: any) => m.kinds.length === 1 && m.kinds[0] === kind)
    const [a, b] = [on(cols[0].kind), on(cols[1].kind)]
    state.put(a, { on: true })
    state.put(b, { on: true })
    const never = Boolean(state.pool.alsoRolls)
    state.state.mode = 'weight'
    expect(state.noFit).toBe(false)
    state.state.mode = 'count'
    state.state.need = 1
    expect(state.noFit).toBe(false)
    state.state.need = 2
    expect(state.noFit).toBe(!never)
    state.state.need = 1
    state.put(a, { must: true })
    state.put(b, { must: true })
    expect(state.noFit).toBe(!never)
    unmount()
  })

  it('a setup saved with no build shows with one', async () => {
    const { config, state, unmount } = await open()
    state.put(state.mods[0], { on: true })
    state.saveFilter('Everyone')
    unmount()
    const later = await open(config, 'my build.xml')
    expect(later.state.savedHere.map((s: any) => s.name)).toEqual(['Everyone'])
    later.unmount()
  })
})
