// Guy 2026-12-19: a rare Hook Trap (PoE 2) skipped the Gear weights rules and
// fell to Everything else › Rares. PoE 2's gear class list left Traps out, so
// a trap was never weighed although Gear weights ranks it. Every gear base the
// app knows must be in its game's gear weight classes.
import { describe, it, expect, beforeAll, afterAll } from 'vitest'
import { gearClasses, filterBases } from '@/web/woke/loot-filter/weights'
import { allGearBases, baseInfo } from '@/web/woke/loot-filter/gear-bases'
import { WEIGHT_TYPE } from '@/web/woke/loot-filter/weight-settings'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { setupPoe2Filter, teardownPoe2Filter, poe2Filter, verdict } from '../helpers/poe2/poe2-filter'
import { loadGameData } from '../helpers/game-data'

// Gear classes the weights leave out on purpose: no rare gear rule for them.
const NOT_WEIGHED = ['Charms', 'Life Flasks', 'Mana Flasks']

// Every class of a gear base the game drops that the weights don't cover.
function missed (): string[] {
  const out = new Set<string>()
  for (const n of allGearBases()) {
    const cls = baseInfo(n).cls
    if (cls && !gearClasses().includes(cls) && !NOT_WEIGHED.includes(cls)) out.add(cls)
  }
  return [...out].sort()
}

// PoE 1 first: PoE 2's setup swaps the base tables.
describe('PoE 1: every gear base is in the Gear weights classes', () => {
  beforeAll(async () => { lootGame.value = 'poe1'; await loadGameData() }, 60000)

  it('no gear class is left out', () => {
    expect(allGearBases().length).toBeGreaterThan(100)
    expect(missed()).toEqual([])
    expect(gearClasses()).not.toContain('Traps')
  })
})

describe('PoE 2: every gear base is in the Gear weights classes', () => {
  beforeAll(setupPoe2Filter, 120000)
  afterAll(teardownPoe2Filter)

  it('no gear class is left out', () => {
    expect(allGearBases().length).toBeGreaterThan(100)
    expect(missed()).toEqual([])
    expect(gearClasses()).toContain('Traps')
  })

  it('Hook Trap is a weighed base', () => {
    expect(filterBases(poe2Filter()).find(b => b.name === 'Hook Trap')?.cls).toBe('Traps')
  })

  it('a rare Hook Trap at ilvl 81 lands in a Gear weights rule', () => {
    const hook = ['Item Class: Traps', 'Rarity: Rare', 'Hook Trap', '--------', 'Item Level: 81', '--------', 'Unidentified']
    expect(verdict(poe2Filter(), hook, 81).type).toBe(WEIGHT_TYPE)
  })
})
