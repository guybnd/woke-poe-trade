// Stores kept per game (main/src/woke/data-files.ts gameDataDir): PoE 1 keeps
// its folders, PoE 2 writes beside them, and neither reads the other's.
import { describe, it, expect, beforeEach, afterEach } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { gameStoreName } from '../../main/src/woke/data-files'
import { setActiveGame } from '../../main/src/woke/game'
import { tradeLogHandlers } from '../../main/src/woke/trade-log'
import { marketHandlers } from '../../main/src/woke/market-store'
import { gameStoreName as rendererStoreName } from '../../renderer/src/web/woke/game-profile'

const trade = (id: string) => ({ id, league: 'Allflame', at: 1 })
const exists = (name: string) => fs.existsSync(path.join(process.env.WOKE_FAKE_USER_DATA!, name))

describe('per-game stores', () => {
  beforeEach(() => {
    process.env.WOKE_FAKE_USER_DATA = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-game-stores-'))
  })
  afterEach(() => setActiveGame('poe1'))

  it('names PoE 1 folders as always and PoE 2 ones beside them, the same in main and renderer', () => {
    for (const name of ['woke-market', 'woke-sessions', 'woke-deck-sessions', 'woke-trades', 'woke-offer-history', 'woke-personal']) {
      expect(gameStoreName(name, 'poe1')).toBe(name)
      expect(gameStoreName(name, 'poe2')).toBe(`${name}-poe2`)
      expect(rendererStoreName(name, 'poe2')).toBe(gameStoreName(name, 'poe2'))
    }
  })

  it('keeps each game\'s trades to itself', async () => {
    await tradeLogHandlers['trades-add']({ trade: trade('a') })
    setActiveGame('poe2')
    expect(await tradeLogHandlers['trades-list']({})).toEqual([])
    await tradeLogHandlers['trades-add']({ trade: trade('b') })
    expect(exists('woke-trades-poe2')).toBe(true)
    setActiveGame('poe1')
    expect((await tradeLogHandlers['trades-list']({}) as Array<{ id: string }>).map(t => t.id)).toEqual(['a'])
  })

  it('never brings the old PoE 1 browser history into PoE 2\'s market', async () => {
    expect(await marketHandlers['market-import-status'](undefined as never)).toEqual({ imported: false })
    setActiveGame('poe2')
    expect(await marketHandlers['market-import-status'](undefined as never)).toEqual({ imported: true })
  })
})
