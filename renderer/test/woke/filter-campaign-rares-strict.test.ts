// Woke tuned's Strict hid every campaign rare (Guy 2026-12-16: "i dont see
// most rares in the campaign now"): its levelling steps 1 and 2 stop at
// Regular and Semi-strict. Your own build's rares now show through Strict
// (tuning lvMyRaresUntil); other builds' rares still hide. Standard is unchanged.
import { afterAll, afterEach, beforeAll, describe, expect, it } from 'vitest'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { matchItem } from '@/web/woke/loot-filter/match'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { applyCurrency } from '@/web/woke/loot-filter/currency-weights'
import { defaultCurrency } from '@/web/woke/loot-filter/currency-settings'
import { insertBuildBlocks } from '@/web/woke/loot-filter/build-rules'
import { LV_GEAR_TYPE, levellingGearBlocks } from '@/web/woke/loot-filter/levelling-gear'
import { setTuning } from '@/web/woke/loot-filter/tuning'
import type { Presets } from '@/web/woke/loot-filter/presets'
import { neverSink } from '../helpers/neversink'
import { loadGameData } from '../helpers/game-data'
import { poe2Filter, setupPoe2Filter, teardownPoe2Filter, verdict } from '../helpers/poe2/poe2-filter'

const STRICT = 3

// Guy's drop at character level 35 (PoE 2 1.0, Act 2).
const MACE = `Item Class: One Hand Maces
Rarity: Rare
Horror Wreck
Brigand Mace
--------
Physical Damage: 26-35
Elemental Damage: 2-3 (cold), 1-46 (lightning)
Critical Hit Chance: 5.00%
Attacks per Second: 1.47 (augmented)
--------
Requires: Level 33, 51 (augmented) Str
--------
Item Level: 39
--------
{ Implicit Modifier }
Breaks 15(15-25) Armour on Hit
--------
{ Prefix Modifier "Frosted" (Tier: 10) — Damage, Elemental, Cold, Attack }
Adds 2(1-2) to 3(3-4) Cold Damage
{ Prefix Modifier "Crackling" (Tier: 7) — Damage, Elemental, Lightning, Attack }
Adds 1(1-2) to 46(36-52) Lightning Damage
{ Suffix Modifier "of the Parched" (Tier: 4) — Mana, Physical, Attack }
Leeches 5.71(5-5.9)% of Physical Damage as Mana
{ Suffix Modifier "of the Worthy" (Tier: 5) }
15% reduced Attribute Requirements
{ Suffix Modifier "of Skill" (Tier: 8) — Attack, Speed }
5(5-7)% increased Attack Speed`.split('\n')
const DAGGER = ['Item Class: Daggers', 'Rarity: Rare', 'Grim Fang', 'Glass Shank', '--------', 'Item Level: 39']
const maces: Presets['weapons'] = { on: true, archetype: 'custom', classes: ['One Hand Maces'] }

describe('poe2: campaign rares on Strict', () => {
  beforeAll(setupPoe2Filter, 60000)
  afterAll(teardownPoe2Filter)
  afterEach(() => setTuning('std'))
  const strict = (tuning: 'std' | 'woke') => poe2Filter('3-STRICT', p => { p.weapons = maces; if (tuning === 'woke') p.currency.tuning = 'woke' })

  it('Woke tuned: a big rare of your weapon type shows at area 39', () => {
    const v = verdict(strict('woke'), MACE, 39)
    expect(v.visibility, v.note).toBe('Show')
  })
  it('Woke tuned: another build\'s rare still hides', () => {
    const v = verdict(strict('woke'), DAGGER, 39)
    expect(v.visibility, v.note).toBe('Hide')
    expect(v.note).toContain('rares for other builds')
  })
  it('Standard: unchanged, the mace shows', () => {
    expect(verdict(strict('std'), MACE, 39).visibility).toBe('Show')
  })
})

describe('poe1: campaign rares on Strict', () => {
  beforeAll(() => loadGameData(), 60_000)
  afterEach(() => setTuning('std'))
  const doc = (tuning: 'std' | 'woke') => {
    setTuning(tuning)
    const d = parseFilter(neverSink('3-STRICT'))
    const cfg = defaultCurrency()
    cfg.on = true
    cfg.keep = -1
    cfg.line = 1
    applyCurrency(d, cfg, () => null)
    insertBuildBlocks(d, levellingGearBlocks(cfg, { on: false, archetype: 'caster', classes: [] }, null, STRICT))
    return d
  }
  const gear = (itemClass: string, baseType: string, areaLevel: number, dropLevel: number, width: number, height: number): ItemFacts => ({
    name: baseType, baseType, itemClass, rarity: 'Rare', areaLevel, itemLevel: areaLevel, dropLevel, width, height, influences: [], explicitModNames: [], identified: false, fractured: false, synthesised: false, mirrored: false
  } as ItemFacts)
  const lv = (d: ReturnType<typeof parseFilter>, f: ItemFacts) => {
    const m = matchItem(d, f)
    return m.final?.block.type === LV_GEAR_TYPE ? m.visibility : null
  }

  it('Woke tuned: your rares show (a wand, a big robe, an old helmet, a ring); other builds\' hide', () => {
    const d = doc('woke')
    expect(lv(d, gear('Wands', 'Driftwood Wand', 20, 1, 1, 3))).toBe('Show')
    expect(lv(d, gear('Body Armours', 'Simple Robe', 20, 1, 2, 3))).toBe('Show')
    expect(lv(d, gear('Helmets', 'Vine Circlet', 50, 5, 2, 2))).toBe('Show')
    expect(lv(d, gear('Rings', 'Iron Ring', 50, 1, 1, 1))).toBe('Show')
    expect(lv(d, gear('Two Hand Axes', 'Stone Axe', 20, 1, 2, 4))).toBe('Hide')
  })
  it('Standard: unchanged', () => {
    const d = doc('std')
    expect(lv(d, gear('Wands', 'Driftwood Wand', 20, 1, 1, 3))).toBe('Show')
    expect(lv(d, gear('Body Armours', 'Simple Robe', 20, 1, 2, 3))).toBe('Show')
  })
})
