// Loot › Levelling, "Highlight boots with movement speed while levelling": in
// PoE 2 the switch wrote nothing, as PoE 1's presets are all left out there.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import { poe2ConditionOk } from '@/web/woke/loot-filter/game-conditions'
import { serializeFilter } from '@/web/woke/loot-filter/parse'
import { PRESET_TYPE, speedBootsBlock } from '@/web/woke/loot-filter/preset-rules'
import type { Presets } from '@/web/woke/loot-filter/presets'
import { poe2Filter, setupPoe2Filter, teardownPoe2Filter, verdict } from '../../helpers/poe2/poe2-filter'

beforeAll(setupPoe2Filter, 60_000)
afterAll(teardownPoe2Filter)

const on = (p: Presets) => { p.msBoots.on = true }
const boots = (mod: string, line: string) => ['Item Class: Boots', 'Rarity: Magic', 'Iron Greaves', '--------', 'Item Level: 30', '--------', `{ Prefix Modifier "${mod}" (Tier: 5) }`, line]
const fast = boots("Sprinter's", '15% increased Movement Speed')

describe('PoE 2 movement speed boots switch', () => {
  it('on: magic boots with movement speed get its look, until waystones', () => {
    const doc = poe2Filter('3-STRICT', on)
    const v = verdict(doc, fast, 20)
    expect(v).toMatchObject({ visibility: 'Show', type: PRESET_TYPE, tier: 'msboots' })
    expect(v.block?.conditions.every(poe2ConditionOk)).toBe(true)
    expect(verdict(doc, fast, 64).tier).toBe('msboots')
    expect(verdict(doc, fast, 65).tier).not.toBe('msboots')
    expect(verdict(doc, boots("Beetle's", '20% increased Armour'), 20).tier).not.toBe('msboots')
  })

  it('off: the filter has no such rule, and on adds only that one', () => {
    const plain = poe2Filter('3-STRICT')
    expect(plain.blocks.some(b => b.type === PRESET_TYPE)).toBe(false)
    const doc = poe2Filter('3-STRICT', on)
    expect(doc.blocks.filter(b => b.type === PRESET_TYPE).map(b => [b.tier, b.disabled])).toEqual([['msboots', false]])
    const rest = (d: typeof doc) => d.blocks.filter(b => b.type !== PRESET_TYPE).map(b => [b.comment, b.disabled, b.conditions, b.actions])
    expect(rest(doc)).toEqual(rest(plain))
    expect(serializeFilter(doc)).toContain('\tHasExplicitMod "Runner\'s" "Sprinter\'s" "Stallion\'s" "Gazelle\'s" "Cheetah\'s" "Hellion\'s"\n')
  })

  it('PoE 1 keeps its rule: the same boots, under area level 68', () => {
    const two = speedBootsBlock()
    lootGame.value = 'poe1'
    const one = speedBootsBlock()
    lootGame.value = 'poe2'
    expect(one.conditions[0]).toEqual({ key: 'AreaLevel', op: '<', count: null, values: ['68'] })
    expect(two.conditions[0]).toEqual({ key: 'AreaLevel', op: '<', count: null, values: ['65'] })
    expect(one.conditions.slice(1)).toEqual(two.conditions.slice(1))
    expect(one.actions).toEqual(two.actions)
  })
})
