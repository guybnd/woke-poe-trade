// New PoE 2 items downloaded while the app runs (assets/data useLiveData): a
// base 1.0 renamed is unknown to the price check, then reads once the data has
// it. Data that is broken, or PoE 1's, is refused and nothing changes.
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import fs from 'fs'
import path from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { fixture, parseItem } from '../../helpers/game-data'

const listeners = vi.hoisted(() => new Set<() => void>())
vi.mock('@/web/background/IPC', () => ({ MainProcess: { onEvent: () => {}, sendEvent: () => {}, connected: true }, Host: {} }))
// What the palette's other parts need from the app; its item list needs none of it.
vi.mock('@/web/Config', () => ({ poeWebApi: () => '', AppConfig: () => ({}) }))
vi.mock('@/web/background/Prices', () => ({ usePoeninja: () => ({}) }))
vi.mock('@/web/background/Leagues', () => ({ useLeagues: () => ({}) }))
vi.mock('@/web/woke/ui/tooltip/item-price-check', () => ({ canPriceCheck: () => true }))
vi.mock('@/web/woke/app/live-data', () => ({
  dataFileUrl: (file: string) => `/data/${file}`,
  onSharedDataChange: (fn: () => void) => { listeners.add(fn); return () => { listeners.delete(fn) } }
}))

const read = (f: string) => fs.readFileSync(path.resolve(__dirname, '../../../public/data', f), 'utf8')
const items = read('poe2/en/items.ndjson')
const stats = read('poe2/en/stats.ndjson')
// A real helmet's copy, as if 1.0 had renamed its base.
const copy = fixture('poe2/NormalItem.txt').replace('Divine Crown', 'Conqueror Crown')
const renamed = items.replaceAll('"Divine Crown"', '"Conqueror Crown"')

beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init('en')
  useGameReader(POE2_READER)
})
afterAll(() => { Data.useGameData('poe1') })

describe('PoE 2 data downloaded while the app runs', () => {
  it('reads a new base as soon as the data has it', () => {
    expect(() => parseItem(copy)).toThrow('Parser error')
    Data.useLiveData('en', renamed, stats)
    expect(parseItem(copy).info.refName).toBe('Conqueror Crown')
    Data.useLiveData('en', items, stats)
    expect(parseItem(fixture('poe2/NormalItem.txt')).info.refName).toBe('Divine Crown')
  })

  it("Ctrl+Space's list (the Drop counter's too) and the loot filter's follow without a restart", async () => {
    const { readIndex } = await import('@/web/woke/search/poe2/items')
    const { readLists } = await import('@/web/woke/loot-filter/item-lists2')
    const has = (name: string) => [readIndex()!.byName.has(name), [...readLists()!.gear.values()].flat().includes(name)]
    expect(has('Divine Crown')).toEqual([true, true])
    Data.useLiveData('en', renamed, stats)
    for (const fn of listeners) fn()
    expect(has('Conqueror Crown')).toEqual([true, true])
    expect(has('Divine Crown')).toEqual([false, false])
    Data.useLiveData('en', items, stats)
    for (const fn of listeners) fn()
  })

  it("refuses PoE 1's data, broken data and data without its stats, and keeps what it had", () => {
    expect(() => { Data.useLiveData('en', read('en/items.ndjson'), read('en/stats.ndjson')) }).toThrow('PoE 1 data')
    expect(() => { Data.useLiveData('en', items, '{"ref":\n') }).toThrow()
    expect(() => { Data.useLiveData('en', items, stats.split('\n').slice(0, 5).join('\n') + '\n') }).toThrow('Most stats are missing')
    expect(() => { Data.useLiveData('en', renamed.replaceAll('"Divine Orb"', '"Gone"'), stats) }).toThrow('Cannot find item')
    expect(parseItem(fixture('poe2/NormalItem.txt')).info.refName).toBe('Divine Crown')
  })
})
