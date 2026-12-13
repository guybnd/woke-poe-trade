// Go to rule on a levelling gear rule (Guy, 13 Dec): his magic Omen Sceptre
// was hidden by "white and blue gear for other builds", and Go to rule opened
// the top of Loot › Levelling, far from the reason. The rule now carries the
// item's class and the jump lands on its tile in Your build (levelling-spot.ts).
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { levellingSpots } from '@/web/woke/loot-filter/levelling-spot'
import { LV_GEAR_TYPE, offHandKinds } from '@/web/woke/loot-filter/levelling-gear'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { checkedItemFacts } from '@/web/woke/loot-filter/checked-facts'
import { matchItem } from '@/web/woke/loot-filter/match'
import { fixture } from '../helpers/game-data'
import { poe2Filter, setupPoe2Filter, teardownPoe2Filter } from '../helpers/poe2/poe2-filter'

const PAGE = '[data-loot-levelling]'

describe('levelling Go to rule spots', () => {
  afterAll(() => { lootGame.value = 'poe1' })

  it('PoE 2: a weapon lands on its tile, a focus on Foci, armour on the defences', () => {
    lootGame.value = 'poe2'
    expect(levellingSpots('Sceptres')[0]).toBe(`${PAGE} [data-levelling-weapon="Sceptres"]`)
    expect(levellingSpots('Foci')).toContain(`${PAGE} [data-offhand="Foci"]`)
    expect(levellingSpots('Tower Shields')).toContain(`${PAGE} [data-offhand="Shields"]`)
    expect(levellingSpots('Body Armours')).toContain(`${PAGE} [data-levelling-defences]`)
    expect(offHandKinds().map(k => k.key)).toContain('Bucklers')
  })

  it('PoE 1: shields and quivers land on their off-hand tile', () => {
    lootGame.value = 'poe1'
    expect(levellingSpots('Shields')).toContain(`${PAGE} [data-offhand="Shields"]`)
    expect(levellingSpots('Quivers')).toContain(`${PAGE} [data-offhand="Quivers"]`)
    expect(levellingSpots('Claws')[0]).toBe(`${PAGE} [data-levelling-weapon="Claws"]`)
    expect(levellingSpots('Gloves')).toContain(`${PAGE} [data-levelling-defences]`)
  })
})

describe("Guy's magic Omen Sceptre in his own PoE 2 filter", () => {
  beforeAll(setupPoe2Filter)
  afterAll(teardownPoe2Filter)

  it('a build without sceptres hides it by a levelling gear rule, with the class the jump needs', () => {
    const doc = poe2Filter('1-REGULAR', p => { p.weapons = { on: false, archetype: 'melee', classes: [] } })
    const text = fixture('poe2/MagicOmenSceptre.txt')
    const facts = { ...checkedItemFacts(doc, text, null), areaLevel: 30 }
    expect(facts.itemClass).toBe('Sceptres')
    const m = matchItem(doc, facts)
    expect(m.visibility).toBe('Hide')
    expect(m.final?.block.type).toBe(LV_GEAR_TYPE)
    expect(m.final?.block.comment).toMatch(/other builds/)
    // A minion build keeps it: the hide follows Your build, as designed.
    const minion = poe2Filter('1-REGULAR', p => { p.weapons = { on: false, archetype: 'minion', classes: [] } })
    expect(matchItem(minion, facts).visibility).toBe('Show')
  })
})
