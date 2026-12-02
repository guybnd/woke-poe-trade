// The Blood Altar keep chance, read from a real copy and real trade listings (Covens, 2026-12-02).
import { readFileSync } from 'fs'
import { describe, it, expect, beforeAll, vi } from 'vitest'
import { loadGameData, fixture, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { beastKeepChance } from '@/web/woke/shared/beast-keep'
/* eslint-enable import-x/first */

const LISTINGS: Array<{ explicitMods: Array<{ description: string }> }> =
  JSON.parse(readFileSync(new URL('../../../testing/fixtures/trade/listing-beasts.json', import.meta.url), 'utf-8'))

describe('beast keep chance', () => {
  beforeAll(loadGameData)

  it('reads it from a copied beast', () => {
    const item = parseItem(fixture('items/beast-wild-hellion-alpha-keep.txt'))
    expect(item.info.namespace).toBe('CAPTURED_BEAST')
    expect(beastKeepChance(item.rawText.split('\n'))).toBe(20)
  })

  it('is null for a beast without it', () => {
    const item = parseItem(fixture('items/beast-black-morrigan.txt'))
    expect(beastKeepChance(item.rawText.split('\n'))).toBeNull()
  })

  it('reads an advanced copy roll with its range', () => {
    expect(beastKeepChance(['{ Unique Modifier }', '20(10-20)% chance not to be consumed when sacrificed at the Blood Altar'])).toBe(20)
  })

  it('reads it from trade listings', () => {
    expect(LISTINGS.map(l => beastKeepChance(l.explicitMods))).toEqual([null, 20, null, 10])
  })
})
