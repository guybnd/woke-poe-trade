/* eslint-disable @typescript-eslint/no-explicit-any -- a stand-in page and the component's own setup state */
// The item menu's Wiki button for an item the data has no row for: the wiki of the game being played.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'

const opened: string[] = []
beforeAll(async () => {
  // Anything the imports ask of a page answers with itself.
  const any: any = new Proxy(function () {}, { get: (_t, k) => k === Symbol.toPrimitive ? () => '' : k === Symbol.iterator ? function * () {} : k === 'then' ? undefined : any, apply: () => any, set: () => true })
  vi.stubGlobal('document', any)
  vi.stubGlobal('window', Object.assign(globalThis.window ?? {}, { addEventListener: () => {}, removeEventListener: () => {}, open: (u: string) => { opened.push(u) } }))
  Data.useGameData('poe1')
  await Data.init('en')
  const C = await import('@/web/Config')
  await import('@/web/background/Prices')
  C.updateConfig(C.defaultConfig())
}, 60_000)
afterAll(() => { vi.unstubAllGlobals(); Data.useGameData('poe1') })

describe('Wiki in the item menu', () => {
  it.each([
    ['poe1', 'https://www.poewiki.net/wiki/Crimson_Copper'],
    ['poe2', 'https://www.poe2wiki.net/wiki/Crimson_Copper']
  ] as const)('%s', async (game, url) => {
    Data.useGameData(game)
    await Data.init('en')
    const { activeGame } = await import('@/web/woke/game')
    activeGame.value = game
    const { itemMenuHead } = await import('@/web/woke/ui/tooltip/item-menu')
    opened.length = 0
    const head = itemMenuHead({ name: 'Crimson Copper', type: 'Forgemarks' }, { screenX: 0, screenY: 0 } as MouseEvent)
    await head!.actions!.find(a => a.label === 'Wiki')!.action()
    expect(opened).toEqual([url])
  })
})
