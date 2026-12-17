// PoE 1 side of the PoE 2 Affinity fix (poe2/pale-sovereign-affinity.test.ts):
// a PoE 1 unique's fixed line still hides as before.
import { beforeAll, expect, it } from 'vitest'
import { fixture, loadGameData, parseItem } from '../helpers/game-data'
import { initUiModFilters } from '@/web/price-check/filters/create-stat-filters'
import type { StatFilter } from '@/web/price-check/filters/interfaces'

beforeAll(loadGameData)

it("PoE 1: Auxium's fixed line stays hidden", () => {
  const stats = initUiModFilters(parseItem(fixture('items/unique-belt-catalysed.txt')), { searchStatRange: 10 }) as StatFilter[]
  const fixed = stats.find(f => f.text.startsWith('Chill Effect and Freeze Duration on you are based on'))!
  expect(fixed.hidden).toBe('filters.hide_const_roll')
  expect(fixed.disabled).toBe(true)
})
