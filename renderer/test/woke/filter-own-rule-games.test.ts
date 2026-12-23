// PoE 1's saved filter keeps PoE 1's own rule conditions and refuses the ones
// only PoE 2 has, and the list on the page says the same (PoE 2's side:
// poe2/loot-filter-own-rule-file.test.ts).
import { describe, expect, it } from 'vitest'
import { composeFilter } from '@/web/woke/loot-filter/compose'
import { DEFAULT_BUILD_RULES } from '@/web/woke/loot-filter/build-rules'
import { defaultPresets } from '@/web/woke/loot-filter/presets'
import { serializeFilter } from '@/web/woke/loot-filter/parse'
import { CONDITION_KINDS, POE2_CONDITION_KINDS, RULE_TYPE, gameKinds, newCondition, ruleProblem } from '@/web/woke/loot-filter/rules'
import type { OwnRule } from '@/web/woke/loot-filter/rules'
import { DEFAULT_SAFETY_NET } from '@/web/woke/loot-filter/safety'
import { neverSink } from '../helpers/neversink'

const rule = (...conditions: OwnRule['conditions']): OwnRule => ({ id: 1, name: 'Mine', on: true, conditions, visibility: 'Show', patch: { fontSize: 45 } })
const written = (rules: OwnRule[]) => composeFilter(neverSink('1-REGULAR'), {
  presets: defaultPresets(),
  rules,
  edits: [],
  buildRules: { ...DEFAULT_BUILD_RULES },
  build: null,
  moves: [],
  safetyNet: { ...DEFAULT_SAFETY_NET, on: false },
  prices: { lookup: null, safety: null, breakdown: null },
  dustList: null,
  heldBack: () => false,
  stackHeld: () => false,
  renameBase: () => undefined
}).doc

describe('PoE 1 own rules in the written filter', () => {
  it('conditions only PoE 2 has are refused by the page and the file', () => {
    const plain = serializeFilter(written([]))
    const poe2Only = POE2_CONDITION_KINDS.filter(k => !CONDITION_KINDS.some(x => x.key === k.key))
    expect(poe2Only.map(k => k.key).sort()).toEqual(['AnyEnchantment', 'HasExplicitMod', 'TwiceCorrupted', 'WaystoneTier'])
    for (const kind of poe2Only) {
      const c = newCondition(kind.key, POE2_CONDITION_KINDS)
      const r = rule(c.values.length ? c : { ...c, values: ['Merciless'] })
      expect(ruleProblem(r, undefined, gameKinds()), kind.key).toMatch(/can't read/)
      expect(serializeFilter(written([r])), kind.key).toBe(plain)
    }
  })

  it('map tier and influence are written as before', () => {
    const doc = written([rule({ key: 'MapTier', op: '>=', count: null, values: ['16'] }, { key: 'HasInfluence', op: '', count: null, values: ['Elder'] })])
    const mine = doc.blocks.filter(b => b.type === RULE_TYPE)
    expect(mine.map(b => b.disabled)).toEqual([false])
    expect(mine[0].conditions.map(c => [c.key, c.op, c.values])).toEqual([['MapTier', '>=', ['16']], ['HasInfluence', '', ['Elder']]])
  })
})
