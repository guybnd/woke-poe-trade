// PoE 1 uniques poe.ninja prices only by one mod, read off real item copies
// and looked up in real Covens rows: Mageblood by flask count, Grand Spectrum
// by kind, an identified Forbidden Flame or Flesh by its notable. Before, the
// price check asked for a plain row poe.ninja doesn't have ("Heavy Belt") or
// the plain jewel's 97c row.
import { describe, it, expect, beforeAll, vi } from 'vitest'
import { loadGameData, fixture, parseItem } from '../helpers/game-data'
import { covensByQuery } from '../helpers/covens-mod-keyed'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => new Response('{}') } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { getDetailsId, exactDetailsId } from '@/web/price-check/trends/getDetailsId'
import { forbiddenQuery, grandSpectrumKind, magebloodFlasks } from '@/web/woke/shared/unique-mod-variant'
/* eslint-enable import-x/first */

const item = (file: string) => parseItem(fixture(`items/${file}.txt`))

describe('poe.ninja rows keyed by a mod (price check, PoE 1)', () => {
  beforeAll(loadGameData)

  it('Mageblood: the flask count row', () => {
    const four = getDetailsId(item('unique-mageblood-4-flasks'))
    expect(four).toEqual({ ns: 'UNIQUE', name: 'Mageblood', variant: '4 Flasks, Heavy Belt' })
    expect(covensByQuery(four!)?.chaos).toBe(62116)
    const five = getDetailsId(item('unique-mageblood-5-flasks'))
    expect(five?.variant).toBe('5 Flasks, Heavy Belt')
    expect(covensByQuery(five!)?.chaos).toBe(553770)
  })

  it('Mageblood unidentified: no row, never the cheapest count', () => {
    const unid = item('unique-mageblood-unid')
    const q = exactDetailsId(unid)
    expect(q?.variant ?? '').not.toMatch(/Flasks/)
    expect(q ? covensByQuery(q) : null).toBeNull()
  })

  it('Grand Spectrum: the kind row, on its own base', () => {
    const end = getDetailsId(item('unique-grand-spectrum-endurance'))
    expect(end).toEqual({ ns: 'UNIQUE', name: 'Grand Spectrum', variant: 'Endurance, Crimson Jewel' })
    expect(covensByQuery(end!)?.chaos).toBe(35160)
    const minion = getDetailsId(item('unique-grand-spectrum-minion-crit'))
    expect(minion?.variant).toBe('Minion Critical Strike Multiplier, Cobalt Jewel')
    expect(covensByQuery(minion!)?.chaos).toBe(18752)
  })

  it('Forbidden Flame / Flesh: the notable row, under the jewel\'s own name', () => {
    const flame = getDetailsId(item('unique-forbidden-flame-unnatural-strength'))
    expect(flame).toEqual({ ns: 'ITEM', name: 'Unnatural Strength', variant: 'Forbidden Flame, Unnatural Strength' })
    expect(covensByQuery(flame!)?.chaos).toBe(128920)
    const flesh = getDetailsId(item('unique-forbidden-flesh-vile-bastion'))
    expect(flesh).toEqual({ ns: 'ITEM', name: 'Vile Bastion', variant: 'Forbidden Flesh, Vile Bastion' })
    expect(covensByQuery(flesh!)?.chaos).toBe(109887)
  })

  it('other uniques are untouched', () => {
    expect(getDetailsId(item('unique-headhunter'))).toEqual({ ns: 'UNIQUE', name: 'Headhunter', variant: 'Leather Belt' })
    expect(getDetailsId(item('unique-watchers-eye'))?.ns).toBe('UNIQUE')
  })
})

describe('mod lines (Net worth reads the stash\'s)', () => {
  it('reads plain mod lines', () => {
    expect(magebloodFlasks(['Magic Utility Flasks cannot be Used', 'Leftmost 3 Magic Utility Flasks constantly apply their Flask Effects to you'])).toBe(3)
    expect(magebloodFlasks(['+40 to Dexterity'])).toBeNull()
    expect(grandSpectrumKind(['+7% to all Elemental Resistances per Grand Spectrum'])).toBe('Elemental Resistances')
    expect(grandSpectrumKind(['12% chance to Avoid Elemental Ailments per Grand Spectrum'])).toBe('Avoid Elemental Ailments')
    expect(grandSpectrumKind(['25% increased Critical Strike Chance per Grand Spectrum'])).toBe('Critical Strike Chance')
    expect(forbiddenQuery('Forbidden Flame', ['Allocates First to Strike, Last to Fall if you have the matching modifier on Forbidden Flesh']))
      .toEqual({ ns: 'ITEM', name: 'First to Strike, Last to Fall', variant: 'Forbidden Flame, First to Strike, Last to Fall' })
    expect(forbiddenQuery('Headhunter', ['Allocates Vile Bastion if you have the matching modifier on Forbidden Flame'])).toBeNull()
  })
})
