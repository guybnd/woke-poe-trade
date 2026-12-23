// The Always on page lists only the sections of the game the filter is for:
// PoE 1 showed "Precursor tablets", PoE 2 showed Replicas and Awakened gems.
import { afterEach, describe, expect, it } from 'vitest'
import { alwaysLists } from '@/web/woke/loot-filter/always-on'
import { ALL_CATEGORIES, kindOf } from '@/web/woke/loot-filter/loot-sections'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { lootGame, sectionInGame } from '@/web/woke/loot-filter/loot-game'

afterEach(() => { lootGame.value = 'poe1' })

const cats = () => alwaysLists(defaultCurrency(), []).shown.find(g => g.id === 'sections')!.rows.map(r => r.cat)

describe('Always on: one game at a time', () => {
  it('PoE 1 lists none of PoE 2\'s sections', () => {
    lootGame.value = 'poe1'
    const list = cats()
    expect(list).toEqual(expect.arrayContaining(['uniqboss', 'uniqchase', 'uniqrep']))
    expect(list.filter(id => id.endsWith('2'))).toEqual([])
  })

  it('PoE 2 lists its own sections and the uniques both games have', () => {
    lootGame.value = 'poe2'
    const list = cats()
    expect(list).toEqual(expect.arrayContaining(['uniqboss', 'uniqchase', 'uniqtablet2']))
    expect(list).not.toContain('uniqrep')
    expect(list.filter(id => !id.endsWith('2') && !['uniques', 'gold'].includes(kindOf(id)))).toEqual([])
  })

  it('no name is listed twice in either game', () => {
    for (const game of ['poe1', 'poe2'] as const) {
      lootGame.value = game
      const names = ALL_CATEGORIES.filter(c => cats().includes(c.id)).map(c => c.name)
      expect(new Set(names).size, game).toBe(names.length)
    }
  })

  it('PoE 2 has no Foulborn, replica, special roll or 6-link section', () => {
    lootGame.value = 'poe2'
    for (const id of ['uniqfoul', 'uniqrep', 'uniqspec', 'uniqlinks']) expect(sectionInGame(id, 'uniques')).toBe(false)
    lootGame.value = 'poe1'
    for (const id of ['uniqfoul', 'uniqrep', 'uniqspec', 'uniqlinks']) expect(sectionInGame(id, 'uniques')).toBe(true)
  })
})
