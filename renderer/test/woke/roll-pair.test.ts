// "Adds # to #" lines read with both rolled numbers in the price check.
import { beforeAll, describe, expect, it, vi } from 'vitest'
import { fixture, loadGameData, parseItem } from '../helpers/game-data'
import { initUiModFilters } from '@/web/price-check/filters/create-stat-filters'
import type { StatFilter } from '@/web/price-check/filters/interfaces'
import { rollPair } from '@/web/woke/price-insight/roll-pair'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))

describe('Adds # to # lines', () => {
  beforeAll(loadGameData)

  it('read with both rolled numbers', () => {
    const rows = initUiModFilters(parseItem(fixture('items/rare-sword-local-phys.txt')), { searchStatRange: 10 })
      .filter((f): f is StatFilter => !f.group)
    const row = (text: string) => rows.find(f => f.text.includes(text))!
    expect(rollPair(row('Adds'))).toEqual([30, 60])
    expect(rollPair(row('increased Attack Speed'))).toBeUndefined()
  })
})
