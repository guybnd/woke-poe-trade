// A captured beast's poe.ninja row is its name, unique beasts too (Discord,
// 2026-12-02): Black Mórrigan parsed as a unique had no row, so it skipped the
// instant card that Wild Brambleback got and opened the trade window.
import { describe, it, expect, beforeAll, vi } from 'vitest'
import { loadGameData, fixture, parseItem } from '../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { exactDetailsId } from '@/web/price-check/trends/getDetailsId'
/* eslint-enable import-x/first */

describe('captured beast poe.ninja row', () => {
  beforeAll(loadGameData)

  it('a rare beast is its beast name', () => {
    const item = parseItem(fixture('items/beast-craicic-vassal.txt'))
    expect(item.info.namespace).toBe('CAPTURED_BEAST')
    expect(exactDetailsId(item)).toEqual({ ns: 'CAPTURED_BEAST', name: 'Craicic Vassal', variant: undefined })
  })

  it('a unique beast is its name, mods and all', () => {
    const item = parseItem(fixture('items/beast-black-morrigan.txt'))
    expect(item.info.namespace).toBe('CAPTURED_BEAST')
    expect(exactDetailsId(item)).toEqual({ ns: 'CAPTURED_BEAST', name: 'Black Mórrigan', variant: undefined })
  })
})
